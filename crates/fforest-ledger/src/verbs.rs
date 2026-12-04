//! `BD-070` library backing functions for the M0 `ledger` CLI verb cluster (§12.6,
//! B3D-WP-02a-15, B3D-WP-02b-27, B3D-LEAD-15c-2/-7).
//!
//! Every function returns canonical P-8 `Value` (or `VerbError` carrying the registered
//! `FFOREST-REF-nnn` code, spine exit, and locator). No `std::process::Command` or
//! ambient wall-clock call lives here (`xtask check-caps`).

use crate::cas::{self as cas_store, CasStore};
use crate::humanact::{self, HumanKeys, UnsignedHumanActBody};
use crate::ledger::store::{CellJournal, StoreError, StoreOptions};
use crate::ledger::{CommittedHead, ExpectedHead, LedgerRecord, RecordKind};
use crate::replay::{self, Certificate};
use crate::witness::{
    self, GitReceiveToken, LedgerHeadSource, WitnessKeys, WitnessKind, WitnessReceipt,
};
use fforest_core::canonical::{self, Canonical, Value};
use fforest_core::cas;
use fforest_core::ids::{
    Anchor, CELL_CLAIM, CELL_EFFECT, CELL_EVID, CELL_FCST, CELL_GYM, CELL_OBL, CELL_PLAN,
    CELL_QUAR, Digest32, HumanActId, LedgerCell, RoleId, VerbId, WorldKind,
};
use fforest_core::refusal::{Refusal, RefusalCode, RefusalError, row};
use fforest_core::time::{ForestTime, TimeBounds, TimeEvidence, TimeSource};
use std::collections::BTreeSet;
use std::fmt;
use std::fs;
use std::path::Path;

#[cfg(test)]
mod tests;

/// Role id gating `fforest ledger anchor` (B3D-WP-02a-15, B3D-WP-09-26).
pub const OPERATOR_ROLE: &str = "ledger:operator";
/// Owner-provisioned M0 OS group backing `ledger:operator`.
pub const OPERATOR_GROUP: &str = "fforest-ledger-operator";
/// Default per-root CAS verification budget (64 MiB).
pub const DEFAULT_MAX_BYTES: u64 = 64 * 1024 * 1024;
/// Maximum hex-rendered byte window per `cas get` call (64 MiB).
pub const MAX_RENDER_BYTES: u64 = 64 * 1024 * 1024;

/// All eight registered `LedgerCell`s in ascending canonical order.
pub const ALL_CELLS: [LedgerCell; 8] = [
    CELL_EVID,
    CELL_CLAIM,
    CELL_FCST,
    CELL_PLAN,
    CELL_EFFECT,
    CELL_QUAR,
    CELL_GYM,
    CELL_OBL,
];

/// Typed error returned by the `ledger` verb library functions.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct VerbError {
    pub code: Option<RefusalCode>,
    pub exit: u8,
    pub locator: String,
    pub message: String,
    pub role_required: Option<(String, String)>,
}

impl VerbError {
    pub fn refused(
        code: u16,
        exit: u8,
        locator: impl Into<String>,
        message: impl Into<String>,
    ) -> Self {
        let rc = RefusalCode(code);
        Self {
            code: Some(rc),
            exit: row(rc).map_or(exit, |r| r.exit.0),
            locator: locator.into(),
            message: message.into(),
            role_required: None,
        }
    }

    pub fn usage(locator: impl Into<String>, message: impl Into<String>) -> Self {
        Self::refused(110, 2, locator, message)
    }

    pub fn role_denied(
        role: impl Into<String>,
        verb: impl Into<String>,
        message: impl Into<String>,
    ) -> Self {
        let mut e = Self::refused(330, 7, "ledger.anchor.role", message);
        e.role_required = Some((role.into(), verb.into()));
        e
    }

    pub fn resource(message: impl Into<String>) -> Self {
        Self {
            code: None,
            exit: 4,
            locator: "ledger.budget".to_owned(),
            message: message.into(),
            role_required: None,
        }
    }

    pub fn io(message: impl Into<String>) -> Self {
        Self {
            code: None,
            exit: 5,
            locator: "ledger.io".to_owned(),
            message: message.into(),
            role_required: None,
        }
    }

    pub fn as_refusal(&self) -> Option<Result<Refusal, RefusalError>> {
        self.code.map(|c| {
            if c.0 == 330
                && let Some((role, verb)) = &self.role_required
            {
                Refusal::builder_at(c, &self.locator)?
                    .role_required(RoleId(role.clone()), VerbId(verb.clone()))?
                    .build()
            } else {
                Refusal::at(c, &self.locator)
            }
        })
    }
}

impl fmt::Display for VerbError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.code {
            Some(c) => write!(f, "{c} ({}): {}", self.locator, self.message),
            None => write!(f, "exit {}: {}", self.exit, self.message),
        }
    }
}

impl std::error::Error for VerbError {}

impl From<StoreError> for VerbError {
    fn from(e: StoreError) -> Self {
        Self {
            code: e.code(),
            exit: e.exit_code(),
            locator: "ledger.store".to_owned(),
            message: e.to_string(),
            role_required: None,
        }
    }
}

impl From<cas_store::StoreError> for VerbError {
    fn from(e: cas_store::StoreError) -> Self {
        Self {
            code: e.code().map(RefusalCode),
            exit: e.exit_code(),
            locator: "ledger.cas".to_owned(),
            message: e.to_string(),
            role_required: None,
        }
    }
}

impl From<replay::ReplayError> for VerbError {
    fn from(e: replay::ReplayError) -> Self {
        Self {
            code: Some(e.code),
            exit: e.exit,
            locator: e.locator,
            message: e.message,
            role_required: None,
        }
    }
}

impl From<witness::WitnessError> for VerbError {
    fn from(e: witness::WitnessError) -> Self {
        Self {
            code: Some(e.code),
            exit: e.exit,
            locator: e.locator,
            message: e.message,
            role_required: None,
        }
    }
}

impl From<humanact::HumanActError> for VerbError {
    fn from(e: humanact::HumanActError) -> Self {
        Self {
            code: Some(e.code),
            exit: e.exit,
            locator: e.locator,
            message: e.message,
            role_required: None,
        }
    }
}

// ------------------------------------------------------------------------------------------------ OS Group Role Gate

/// Group-membership oracle for M0 `runs_as = ["ledger:operator"]` (B3D-WP-02a-15).
pub trait GroupChecker {
    fn in_group(&self, group_name: &str) -> bool;
}

/// Real M0 OS group checker using pure std filesystem reads of `/etc/group` and
/// `/proc/self/status` (zero `unsafe`, zero `std::process::Command`). Fails closed (`false`)
/// if the group does not exist or OS group status is unavailable.
#[derive(Clone, Copy, Debug, Default)]
pub struct OsGroupChecker;

impl OsGroupChecker {
    /// Parse group GID from `/etc/group` text.
    pub fn find_group_gid(etc_group: &str, group_name: &str) -> Option<u32> {
        for line in etc_group.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let mut parts = line.split(':');
            let name = parts.next()?;
            let _passwd = parts.next()?;
            let gid_str = parts.next()?;
            if name == group_name {
                return gid_str.parse::<u32>().ok();
            }
        }
        None
    }

    /// Parse process effective/real GID and supplementary `Groups:` from `/proc/self/status`.
    pub fn parse_proc_gids(proc_status: &str) -> BTreeSet<u32> {
        let mut gids = BTreeSet::new();
        for line in proc_status.lines() {
            if let Some(rest) = line.strip_prefix("Gid:") {
                for tok in rest.split_whitespace() {
                    if let Ok(g) = tok.parse::<u32>() {
                        gids.insert(g);
                    }
                }
            } else if let Some(rest) = line.strip_prefix("Groups:") {
                for tok in rest.split_whitespace() {
                    if let Ok(g) = tok.parse::<u32>() {
                        gids.insert(g);
                    }
                }
            }
        }
        gids
    }
}

impl GroupChecker for OsGroupChecker {
    fn in_group(&self, group_name: &str) -> bool {
        let Ok(etc_group) = fs::read_to_string("/etc/group") else {
            return false;
        };
        let Some(gid) = Self::find_group_gid(&etc_group, group_name) else {
            return false;
        };
        let Ok(proc_status) = fs::read_to_string("/proc/self/status") else {
            return false;
        };
        Self::parse_proc_gids(&proc_status).contains(&gid)
    }
}

/// Deterministic injected group checker for unit tests and harness probes.
#[derive(Clone, Debug, Default)]
pub struct FixedGroupChecker {
    pub groups: BTreeSet<String>,
}

impl FixedGroupChecker {
    pub fn none() -> Self {
        Self::default()
    }

    pub fn with_operator() -> Self {
        let mut groups = BTreeSet::new();
        groups.insert(OPERATOR_GROUP.to_owned());
        Self { groups }
    }
}

impl GroupChecker for FixedGroupChecker {
    fn in_group(&self, group_name: &str) -> bool {
        self.groups.contains(group_name)
    }
}

/// Enforce `runs_as = ["ledger:operator"]` (refuses `FFOREST-REF-330` / exit 7 if absent).
pub fn check_operator_role(groups: &dyn GroupChecker) -> Result<(), VerbError> {
    if !groups.in_group(OPERATOR_GROUP) {
        return Err(VerbError::role_denied(
            OPERATOR_ROLE,
            "ledger anchor",
            format!("caller lacks role `{OPERATOR_ROLE}` (OS group `{OPERATOR_GROUP}`)"),
        ));
    }
    Ok(())
}

/// Check any `runs_as` role list at M0 (empty list allows any principal).
pub fn check_runs_as(
    roles: &[&str],
    verb: &str,
    groups: &dyn GroupChecker,
) -> Result<(), VerbError> {
    if roles.is_empty() {
        return Ok(());
    }
    for role in roles {
        if *role == OPERATOR_ROLE && groups.in_group(OPERATOR_GROUP) {
            return Ok(());
        }
    }
    let first_role = roles[0];
    Err(VerbError::role_denied(
        first_role,
        verb,
        format!("caller holds none of the required roles {roles:?}"),
    ))
}

// ------------------------------------------------------------------------------------------------ Cell Parsing

/// Parse a canonical `CELL-*` name or `1..=8` cell index.
pub fn parse_cell(value: &str) -> Result<LedgerCell, VerbError> {
    let cell = match value {
        "CELL-EVID" => CELL_EVID,
        "CELL-CLAIM" => CELL_CLAIM,
        "CELL-FCST" => CELL_FCST,
        "CELL-PLAN" => CELL_PLAN,
        "CELL-EFFECT" => CELL_EFFECT,
        "CELL-QUAR" => CELL_QUAR,
        "CELL-GYM" => CELL_GYM,
        "CELL-OBL" => CELL_OBL,
        _ => {
            let number = value
                .parse::<u16>()
                .ok()
                .filter(|n| (1..=8).contains(n))
                .ok_or_else(|| {
                    VerbError::usage(
                        "arg.--cell",
                        "--cell requires 1..8 or a canonical CELL-* name",
                    )
                })?;
            LedgerCell::new(number).map_err(|e| VerbError::usage("arg.--cell", e.to_string()))?
        }
    };
    Ok(cell)
}

/// Parse required `--cell` for `ledger act commit` (B3D-LEAD-15c-7): refuses `110` with
/// `where_ = "arg.--cell"` if absent, unregistered, or `CELL-GYM` (sealer-only).
pub fn parse_act_commit_cell(cell: Option<&str>) -> Result<LedgerCell, VerbError> {
    let raw = cell.ok_or_else(|| {
        VerbError::usage(
            "arg.--cell",
            "--cell is required and must name a registered LedgerCell other than CELL-GYM",
        )
    })?;
    let parsed = parse_cell(raw)?;
    if parsed == CELL_GYM {
        return Err(VerbError::usage(
            "arg.--cell",
            "CELL-GYM is sealer-only and cannot receive ledger act commit",
        ));
    }
    Ok(parsed)
}

fn head_obj(head: CommittedHead) -> Value {
    Value::object([
        ("digest", head.digest().to_value()),
        ("epoch", head.epoch().to_value()),
        ("seq", head.seq().to_value()),
    ])
}

fn head_entry(cell: LedgerCell, head: Option<CommittedHead>) -> Value {
    Value::object([
        ("cell", cell.to_value()),
        ("head", head.map_or(Value::Null, head_obj)),
    ])
}

// ------------------------------------------------------------------------------------------------ 1. ledger head

/// Backing library function for `fforest ledger head [--cell C]` (`ledger.head.v1`).
pub fn head_json(base: &Path, world: &WorldKind, cells: &[LedgerCell]) -> Result<Value, VerbError> {
    let mut rows = Vec::new();
    let mut heads = Vec::new();
    for &cell in cells {
        let journal = CellJournal::open(base, cell, world.clone(), StoreOptions::default())?;
        let head = journal.head()?;
        if let Some(head) = head {
            rows.push((cell, head.seq(), head.digest()));
        }
        heads.push(head_entry(cell, head));
    }
    let anchor = Anchor::new(rows)
        .map_err(|e| VerbError::refused(218, 8, "ledger.head.anchor", e.to_string()))?;
    Ok(Value::object([
        ("anchor", anchor.to_value()),
        ("anchor_digest", anchor.digest().to_value()),
        ("heads", Value::Array(heads)),
        ("world", world.to_value()),
    ]))
}

// ------------------------------------------------------------------------------------------------ 2. ledger verify

/// Backing library function for `fforest ledger verify [--cell C]` (`ledger.verify.v1`).
/// Verifies every committed record chain and CAS dependency closure read-only, and lists
/// verified body digests and `FMT-CERT-1` certificate digests for `id_discovery`.
pub fn verify_json(
    base: &Path,
    world: &WorldKind,
    cells: &[LedgerCell],
    max_bytes: u64,
) -> Result<Value, VerbError> {
    let cas = CasStore::open(base)?;
    let mut reports = Vec::new();
    let mut any = false;
    for &cell in cells {
        let options = StoreOptions {
            max_cas_payload_len: max_bytes,
            ..StoreOptions::default()
        };
        let journal = CellJournal::open(base, cell, world.clone(), options)?;
        let report = journal.verify()?;
        any |= report.head.is_some();

        let mut body_digests = BTreeSet::new();
        let mut cert_digests = BTreeSet::new();
        if report.head.is_some() {
            for rec in journal.records()? {
                body_digests.insert(rec.body);
                if let Ok(bytes) = cas.get(rec.body, max_bytes)
                    && Certificate::decode(&bytes).is_ok()
                {
                    cert_digests.insert(rec.body);
                }
            }
        }

        reports.push(Value::object([
            ("cas_object_count", report.cas_object_count.to_value()),
            ("cas_root_count", report.cas_root_count.to_value()),
            ("cell", cell.to_value()),
            (
                "cert_digests",
                Value::Array(cert_digests.into_iter().map(|d| d.to_value()).collect()),
            ),
            (
                "dependency_record_count",
                report.dependency_record_count.to_value(),
            ),
            (
                "digests",
                Value::Array(body_digests.into_iter().map(|d| d.to_value()).collect()),
            ),
            ("head", report.head.map_or(Value::Null, head_obj)),
            ("payload_bytes", report.payload_bytes.to_value()),
            ("record_count", report.record_count.to_value()),
        ]));
    }
    Ok(Value::object([
        ("cells", Value::Array(reports)),
        (
            "verdict",
            Value::str(if any { "verified" } else { "empty" }),
        ),
        ("world", world.to_value()),
    ]))
}

// ------------------------------------------------------------------------------------------------ 3-4. ledger cas get / verify

fn require_present_root(store: &CasStore, root: Digest32) -> Result<Digest32, VerbError> {
    if !store.contains(root)? {
        return Err(VerbError::refused(
            217,
            6,
            "ledger.cas.root",
            format!("requested CAS root {root} is absent"),
        ));
    }
    Ok(root)
}

/// Backing library function for `fforest ledger cas verify <digest>` (`ledger.cas.v1`).
pub fn cas_verify_json(
    base: &Path,
    world: &WorldKind,
    root: Digest32,
    max_bytes: u64,
) -> Result<Value, VerbError> {
    let store = CasStore::open(base)?;
    let root = require_present_root(&store, root)?;
    let tree = store.verify_tree(root, max_bytes)?;
    Ok(Value::object([
        ("chunks", tree.object.chunks.to_value()),
        ("len", tree.object.len.to_value()),
        ("object_count", Value::Int(tree.objects.len() as i128)),
        ("root", tree.object.root.to_value()),
        ("verdict", Value::str("verified")),
        ("world", world.to_value()),
    ]))
}

/// Backing library function for `fforest ledger cas get <digest>` (`ledger.cas.v1`).
pub fn cas_get_json(
    base: &Path,
    world: &WorldKind,
    root: Digest32,
    max_bytes: u64,
    window: Option<(u64, usize)>,
) -> Result<Value, VerbError> {
    if let Some((_, length)) = window
        && (length as u64) > MAX_RENDER_BYTES
    {
        return Err(VerbError::resource(format!(
            "requested byte window exceeds the {MAX_RENDER_BYTES}-byte render limit"
        )));
    }
    let store = CasStore::open(base)?;
    let root = require_present_root(&store, root)?;
    let (offset, length) = window.unwrap_or((0, MAX_RENDER_BYTES as usize));
    let verify_limit = if window.is_some() {
        max_bytes
    } else {
        max_bytes.min(MAX_RENDER_BYTES)
    };
    let (object, bytes) = store.get_range(root, verify_limit, offset, length)?;
    if offset > object.len {
        return Err(VerbError::usage(
            "arg.--offset",
            "--offset exceeds the verified object length",
        ));
    }
    let mut fields = vec![
        ("encoding", Value::str("hex")),
        ("len", object.len.to_value()),
        ("payload", canonical::hex_bytes(&bytes)),
        ("root", root.to_value()),
        ("verdict", Value::str("verified")),
        ("world", world.to_value()),
    ];
    if window.is_some() {
        fields.push(("chunk_count", Value::Int(object.chunks.len() as i128)));
        fields.push(("offset", offset.to_value()));
        fields.push(("returned_len", Value::Int(bytes.len() as i128)));
    } else {
        fields.push(("chunks", object.chunks.to_value()));
    }
    Ok(Value::object(fields))
}

// ------------------------------------------------------------------------------------------------ 5. ledger cert show

/// Backing library function for `fforest ledger cert show <digest>` (`ledger.cert.v1`).
/// Loads `<digest>` from CAS (absent -> `217/6`; corrupt or malformed `FMT-CERT-1` -> `218/8`)
/// and returns its canonical P-8 `Certificate` JSON.
pub fn cert_show_json(
    base: &Path,
    world: &WorldKind,
    root: Digest32,
    max_bytes: u64,
) -> Result<Value, VerbError> {
    let store = CasStore::open(base)?;
    let root = require_present_root(&store, root)?;
    let bytes = store.get(root, max_bytes)?;
    let cert = Certificate::decode(&bytes)?;
    let cert_ref = cert.cert_ref()?;
    Ok(Value::object([
        ("build", cert.build().0.to_value()),
        ("cas_root", root.to_value()),
        ("cert_ref", cert_ref.0.to_value()),
        ("class", Value::str(cert.class().name())),
        (
            "inputs",
            Value::Array(cert.inputs().iter().map(|d| d.to_value()).collect()),
        ),
        (
            "kernels",
            Value::Array(
                cert.kernels()
                    .iter()
                    .map(|k| Value::str(k.as_str()))
                    .collect(),
            ),
        ),
        ("output", cert.output().to_value()),
        ("seed_plan", cert.seed_plan().0.to_value()),
        ("semantics", cert.semantics().0.to_value()),
        ("trace", cert.trace().to_value()),
        ("world", world.to_value()),
    ]))
}

// ------------------------------------------------------------------------------------------------ 6. ledger anchor

/// Inputs supplied to `anchor_json` describing the witness remote and signed `GitReceive` token
/// (or synthetic seed for harness drills).
#[derive(Clone, Debug)]
pub struct AnchorRequest<'a> {
    pub cell: LedgerCell,
    pub batch_label: Option<&'a str>,
    pub remote: &'a str,
    pub commit_id: &'a str,
    pub refname: &'a str,
    pub received: ForestTime,
    pub signer_seed: [u8; 32],
    pub keys: &'a WitnessKeys,
    pub expected_head: Option<ExpectedHead>,
    pub options: StoreOptions,
}

fn witness_kind_name(k: WitnessKind) -> &'static str {
    match k {
        WitnessKind::GitReceive => "GitReceive",
        WitnessKind::Rfc3161Tsa => "Rfc3161Tsa",
        WitnessKind::HarnessVirtual => "HarnessVirtual",
    }
}

/// Backing library function for `fforest ledger anchor [--batch B]` (`ledger.anchor.v1`).
///
/// Order of checks:
/// 1. Role gate `ledger:operator` (`FFOREST-REF-330` / exit 7) BEFORE any disk open or mutation.
/// 2. Open target cell and check write admission (`245` / exit 5 on read-only cell, head unchanged).
/// 3. Capture committed head, build `Anchor`, sign & verify `FMT-WITNESS-1` `WitnessReceipt`,
///    stage receipt bytes in CAS, and append `RecordKind::Witness` under writer lock (`238` on fence).
pub fn anchor_json(
    base: &Path,
    world: &WorldKind,
    req: &AnchorRequest<'_>,
    groups: &dyn GroupChecker,
) -> Result<Value, VerbError> {
    check_operator_role(groups)?;
    if req.cell == CELL_GYM {
        return Err(VerbError::usage(
            "arg.--cell",
            "CELL-GYM is sealer-only and cannot be anchored by ledger anchor",
        ));
    }

    let mut journal = CellJournal::open(base, req.cell, world.clone(), req.options.clone())?;
    journal.check_write_admission()?;

    let current_head = journal.head()?.ok_or_else(|| {
        VerbError::refused(
            238,
            6,
            "ledger.anchor.head",
            "target cell has no genesis committed head",
        )
    })?;
    let expected = req.expected_head.unwrap_or_else(|| current_head.expected());
    if current_head.expected() != expected {
        return Err(VerbError::refused(
            238,
            6,
            "ledger.anchor.fence",
            "committed head differs from expected head",
        ));
    }

    let anchor = Anchor::new(vec![(req.cell, current_head.seq(), current_head.digest())])
        .map_err(|e| VerbError::refused(218, 8, "ledger.anchor", e.to_string()))?;
    let manifest = witness::head_manifest(&anchor);

    let token = GitReceiveToken::sign_with_seed(
        &req.signer_seed,
        manifest,
        req.commit_id,
        req.refname,
        req.received,
    )?;
    let token_bytes = token.encode()?;
    let at = TimeBounds::new(
        req.received,
        req.received,
        TimeEvidence {
            source: TimeSource::Witness,
            receipt: None,
        },
    )
    .map_err(|e| VerbError::refused(218, 8, "ledger.anchor.time", e.to_string()))?;

    let receipt = WitnessReceipt {
        head: anchor.clone(),
        manifest,
        witness: WitnessKind::GitReceive,
        token: token_bytes.clone(),
        at,
    };

    // Verify receipt against the committed cell head and witness key registry before committing.
    let head_source = LedgerHeadSource::new(base, world.clone());
    let witness_digest = witness::verify(&receipt, req.remote, &head_source, req.keys)?;

    let mut cas = CasStore::open(base)?;
    let next_seq = current_head
        .seq()
        .checked_add(1)
        .ok_or_else(|| VerbError::refused(245, 5, "ledger.anchor.seq", "sequence overflow"))?;
    let (body_root, record) = witness::prepare_witness_record(
        &mut cas,
        &receipt,
        req.cell,
        current_head.epoch(),
        next_seq,
        current_head.digest(),
    )?;

    let commit = journal.append(expected, &anchor, &[record], |_| Ok(()))?;

    let mut fields = vec![
        ("at", receipt.at.to_value()),
        ("body_root", body_root.to_value()),
        ("committed_head", head_obj(commit.head)),
        ("head", receipt.head.to_value()),
        ("manifest", receipt.manifest.to_value()),
        ("token", canonical::hex_bytes(&token_bytes)),
        ("witness", Value::str(witness_kind_name(receipt.witness))),
        ("witness_digest", witness_digest.0.to_value()),
        ("world", world.to_value()),
    ];
    if let Some(batch) = req.batch_label {
        fields.push(("batch", Value::str(batch)));
    }
    Ok(Value::object(fields))
}

// ------------------------------------------------------------------------------------------------ 7. ledger act digest

/// Backing library function for `fforest ledger act digest --body <file>` (`ledger.act.digest.v1`).
/// Runs unbound (`worlds = []`), verifies canonical P-8 `UnsignedHumanActBody` (else `110/2`),
/// and prints the exact signing bytes `FMT-LEDGER-1/humanact || 0x00 || P-8({act, effective, scope, subject})`.
pub fn act_digest_json(body_bytes: &[u8]) -> Result<Value, VerbError> {
    let body = UnsignedHumanActBody::decode_p8(body_bytes)?;
    let signing = body.signing_bytes()?;
    Ok(Value::object([(
        "signing_bytes",
        canonical::hex_bytes(&signing),
    )]))
}

// ------------------------------------------------------------------------------------------------ 8. ledger act commit

fn parse_sig_hex(sig_hex: &str) -> Result<[u8; 64], VerbError> {
    if sig_hex.len() != 128
        || !sig_hex
            .bytes()
            .all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
    {
        return Err(VerbError::usage(
            "arg.--sig",
            "--sig must be 128 lowercase hex characters (64-byte Ed25519 signature)",
        ));
    }
    let mut out = [0u8; 64];
    for (i, slot) in out.iter_mut().enumerate() {
        *slot = u8::from_str_radix(&sig_hex[i * 2..i * 2 + 2], 16)
            .map_err(|_| VerbError::usage("arg.--sig", "invalid hex in --sig"))?;
    }
    Ok(out)
}

/// Request bundle for `act_commit_json`.
#[derive(Clone, Debug)]
pub struct ActCommitRequest<'a> {
    pub cell: Option<&'a str>,
    pub body_bytes: &'a [u8],
    pub sig_hex: &'a str,
    pub keys: &'a HumanKeys,
    pub expected_head: Option<ExpectedHead>,
    pub options: StoreOptions,
    pub dry_run: bool,
}

/// Backing library function for `fforest ledger act commit --cell C --body <file> --sig <hex>`
/// (`ledger.act.commit.v1`; B3D-WP-02b-27, B3D-LEAD-15c-7).
///
/// Order of checks:
/// 1. Required `--cell` (registered `LedgerCell`, never `CELL-GYM`; else `110/2` at `arg.--cell`).
/// 2. Canonical P-8 `UnsignedHumanActBody` (`110/2`) and 64-byte hex `--sig` (`110/2`).
/// 3. Real-world check (`325/7` before key lookup / any disk write!).
/// 4. Read current committed head of `cell` (check expected-head fence `238/6` if supplied).
/// 5. Build the `HumanAct` `LedgerRecord` (`kind = HumanAct`, `author = Some(body.actor)`) and
///    verify through `fforest_ledger::humanact::verify` (sole mint of `VerifiedHumanAct`, refusing
///    `247/7` on any failure and appending nothing).
/// 6. If `dry_run`: return `{act, cell, dry_run: true, head}` without writing CAS or ledger.
/// 7. Otherwise: check write admission (`245/5`), stage signed body in CAS, commit via
///    `CellJournal::append_verified_human_act`, and return `{act, head}`.
pub fn act_commit_json(
    base: &Path,
    world: &WorldKind,
    req: &ActCommitRequest<'_>,
) -> Result<Value, VerbError> {
    let cell = parse_act_commit_cell(req.cell)?;
    let unsigned = UnsignedHumanActBody::decode_p8(req.body_bytes)?;
    let sig = parse_sig_hex(req.sig_hex)?;

    // Real-world gate BEFORE key lookup or disk write (OPEN-AUTH-1).
    if matches!(world, WorldKind::Real { .. }) {
        return Err(VerbError::refused(
            325,
            7,
            "ledger.humanact.real",
            "Real-world HumanAct is refused with 325 until OPEN-AUTH-1 closes",
        ));
    }

    let signed_body = unsigned.with_signature(sig);
    let signed_bytes = signed_body.encode_p8()?;
    let body_root = cas::root(&signed_bytes)
        .map_err(|e| VerbError::refused(218, 8, "ledger.act.body", e.to_string()))?;

    let mut journal = CellJournal::open(base, cell, world.clone(), req.options.clone())?;
    let current_head = journal.head()?.ok_or_else(|| {
        VerbError::refused(
            238,
            6,
            "ledger.act.head",
            "target cell has no genesis committed head",
        )
    })?;
    let expected = req.expected_head.unwrap_or_else(|| current_head.expected());
    if current_head.expected() != expected {
        return Err(VerbError::refused(
            238,
            6,
            "ledger.act.fence",
            "committed head differs from expected head",
        ));
    }

    let next_seq = current_head
        .seq()
        .checked_add(1)
        .ok_or_else(|| VerbError::refused(245, 5, "ledger.act.seq", "sequence overflow"))?;
    let recorded = TimeBounds::new(
        unsigned.effective,
        unsigned.effective,
        TimeEvidence {
            source: TimeSource::HostClock,
            receipt: None,
        },
    )
    .map_err(|e| VerbError::refused(218, 8, "ledger.act.time", e.to_string()))?;

    let record = LedgerRecord {
        cell,
        epoch: current_head.epoch(),
        seq: next_seq,
        prev: current_head.digest(),
        body: body_root,
        cites: Vec::new(),
        kind: RecordKind::HumanAct,
        author: Some(unsigned.actor.clone()),
        recorded,
    };

    // Sole capability-gated verification site (BD-063).
    let verified = humanact::verify(&record, &signed_bytes, req.keys, world)?;
    let act_id: HumanActId = verified.act();

    if req.dry_run {
        return Ok(Value::object([
            ("act", act_id.to_value()),
            ("cell", cell.to_value()),
            ("dry_run", Value::Bool(true)),
            ("head", head_obj(current_head)),
        ]));
    }

    journal.check_write_admission()?;
    let mut cas = CasStore::open(base)?;
    let obj = cas.put_bytes(&signed_bytes)?;
    debug_assert_eq!(obj.root, body_root);

    let anchor = Anchor::new(vec![(cell, current_head.seq(), current_head.digest())])
        .map_err(|e| VerbError::refused(218, 8, "ledger.act.anchor", e.to_string()))?;
    let receipt =
        journal.append_verified_human_act(expected, &anchor, &record, &verified, |_| Ok(()))?;

    Ok(Value::object([
        ("act", act_id.to_value()),
        ("head", head_obj(receipt.head)),
    ]))
}
