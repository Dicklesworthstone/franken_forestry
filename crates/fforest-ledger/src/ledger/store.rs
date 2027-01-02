//! Durable single-cell journals (BD-060/062 and the retained-anchor portion of BD-064).
//!
//! A committed head is the visibility boundary. Readers validate its entire
//! hash-chained prefix and ignore bytes after it. Writers hold one permanent
//! `writer.lock` inode from the expected-head check through directory fsync.
//! Recovery archives uncommitted bytes before truncating or removing them.
//!
//! Storage admission is explicit input from the caller's recorded storage
//! model. This module also checks the observed mount, but does not manufacture
//! a gate receipt or runtime capability. Linux x86_64 ext4 and Apple silicon
//! macOS APFS are implemented; every other platform remains read-only. Each
//! sync is `File::sync_all`, which on macOS is `fcntl(F_FULLFSYNC)`.
//! No function reads a clock, obtains entropy, spawns a thread or a process.
//!
//! Append requires an additional semantic guard under the writer lock. The
//! store checks structural integrity, CAS availability, anchored references
//! and required authors. The guard owns application-specific supersession,
//! authority and custom-kind policy. HumanAct and CELL_GYM writes remain
//! unavailable until their dedicated signature and sealer admission exist.

use super::{
    CodecError, CommittedHead, ExpectedHead, FORMAT_VERSION, HEAD_BYTES, LedgerRecord, RecordKind,
    batch_id, decode_frame_prefix, decode_head, decode_segment_header_prefix, encode_frame,
    encode_head, encode_segment_header, record_digest,
};
use crate::cas::CasStore;
use fforest_claim::claim::assess::VerifiedHumanAct;
use fforest_core::ids::{
    Anchor, CELL_CLAIM, CELL_EFFECT, CELL_EVID, CELL_FCST, CELL_GYM, CELL_OBL, CELL_PLAN,
    CELL_QUAR, Digest32, LedgerCell, WorldKind,
};
use fforest_core::lift::hash::DomainHasher;
use fforest_core::refusal::{Refusal, RefusalCode, RefusalError, row};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

#[cfg(unix)]
use std::os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt, PermissionsExt};

pub const SEGMENT_ROLLOVER_BYTES: u64 = 64 * 1024 * 1024;
/// Operational budget for world discovery; not a change to the wire grammar.
pub const MAX_STORED_WORLD_HEADER_BYTES: usize = 1024 * 1024;
const REGISTERED_CELLS: [LedgerCell; 8] = [
    CELL_EVID,
    CELL_CLAIM,
    CELL_FCST,
    CELL_PLAN,
    CELL_EFFECT,
    CELL_QUAR,
    CELL_GYM,
    CELL_OBL,
];
static TEMP_NONCE: AtomicU64 = AtomicU64::new(0);

/// The caller must obtain this evidence from its real storage-admission flow.
/// A digest supplied here is a reference, not a newly issued certificate.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum StorageModel {
    #[default]
    ReadOnly,
    RecordedExt4LinuxX86_64 {
        evidence: Digest32,
    },
    RecordedApfsDarwinAarch64 {
        evidence: Digest32,
    },
}

impl StorageModel {
    /// The implemented model for the platform this program was built for, with the caller's recorded evidence.
    /// Naming a model admits nothing by itself: the observed mounts must match it at every write.
    pub fn for_host(evidence: Digest32) -> Self {
        if cfg!(target_os = "macos") {
            Self::RecordedApfsDarwinAarch64 { evidence }
        } else {
            Self::RecordedExt4LinuxX86_64 { evidence }
        }
    }

    /// The filesystem type this model admits, when this build implements it and evidence is named.
    fn admitted_filesystem(self) -> Option<&'static str> {
        let (kind, implemented, evidence) = match self {
            Self::ReadOnly => return None,
            Self::RecordedExt4LinuxX86_64 { evidence } => (
                "ext4",
                cfg!(all(target_os = "linux", target_arch = "x86_64")),
                evidence,
            ),
            Self::RecordedApfsDarwinAarch64 { evidence } => (
                "apfs",
                cfg!(all(target_os = "macos", target_arch = "aarch64")),
                evidence,
            ),
        };
        (implemented && evidence != Digest32([0; 32])).then_some(kind)
    }
}

#[derive(Clone, Debug)]
pub struct StoreOptions {
    pub storage_model: StorageModel,
    /// Operational allocation limit; not part of FMT-LEDGER-1's wire grammar.
    pub max_record_bytes: usize,
    pub max_cas_payload_len: u64,
    /// `Custom(u16)` record kinds declared `author_required` in their owner crate's `CONTRACT.md`
    /// (BD-065, B3D-WP-02a-07).
    pub author_required_custom_kinds: BTreeSet<u16>,
}

impl Default for StoreOptions {
    fn default() -> Self {
        Self {
            storage_model: StorageModel::ReadOnly,
            max_record_bytes: 16 * 1024 * 1024,
            max_cas_payload_len: 1024 * 1024 * 1024,
            author_required_custom_kinds: BTreeSet::new(),
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StoreError {
    pub message: String,
    refusal: Option<RefusalCode>,
    exit: u8,
    locator: Option<String>,
}

impl StoreError {
    pub fn refused(code: u16, exit: u8, message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            refusal: Some(RefusalCode(code)),
            exit: row(RefusalCode(code)).map_or(exit, |row| row.exit.0),
            locator: None,
        }
    }

    pub fn refused_at(
        code: u16,
        exit: u8,
        locator: impl Into<String>,
        message: impl Into<String>,
    ) -> Self {
        Self {
            message: message.into(),
            refusal: Some(RefusalCode(code)),
            exit: row(RefusalCode(code)).map_or(exit, |row| row.exit.0),
            locator: Some(locator.into()),
        }
    }

    pub fn code(&self) -> Option<RefusalCode> {
        self.refusal
    }
    pub fn exit_code(&self) -> u8 {
        self.exit
    }
    pub fn retryable(&self) -> bool {
        self.refusal.and_then(row).is_some_and(|row| row.retryable)
    }

    /// Construct the registered teaching envelope only when its catalogue row
    /// is complete. Resource budgets have no refusal code; an incomplete row
    /// is an explicit conversion error, never a fabricated envelope.
    pub fn as_refusal(&self) -> Result<Option<Refusal>, RefusalError> {
        let loc = self
            .locator
            .as_deref()
            .unwrap_or("fforest-ledger::ledger::store");
        self.refusal.map(|code| Refusal::at(code, loc)).transpose()
    }

    fn integrity(message: impl Into<String>) -> Self {
        Self::refused(218, 8, message)
    }
    fn dangling(message: impl Into<String>) -> Self {
        Self::refused(217, 6, message)
    }
    fn unwritable(message: impl Into<String>) -> Self {
        Self::refused(245, 5, message)
    }
    fn fenced() -> Self {
        Self::refused(238, 6, "expected head differs from the committed head")
    }
    fn resource(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            refusal: None,
            exit: 4,
            locator: None,
        }
    }
    pub(super) fn io(context: &str, error: io::Error) -> Self {
        Self::unwritable(format!("{context}: {error}"))
    }
}

/// G-LEDGER's `FFOREST-REF-235` leg (BD-065, ADR-LEDGER-05, B3D-WP-02a-07): refuses
/// `FFOREST-REF-235 MissingPrincipal` (exit 3), naming the record kind, whenever an
/// author-required kind (`ClaimCommit`, `Registration`, `HumanAct`, or a `Custom(u16)` listed
/// with `author_required` in its owner crate's `CONTRACT.md`) has `author: None`.
pub fn check_author_required(
    record: &LedgerRecord,
    custom_required: &BTreeSet<u16>,
) -> Result<(), StoreError> {
    if record.kind.requires_author_with(custom_required) && record.author.is_none() {
        let kind_name = record.kind.kind_name();
        let locator = format!("ledger.author.{}", record.kind.locator_token());
        return Err(StoreError::refused_at(
            235,
            3,
            locator,
            format!("missing author principal for record kind {kind_name}"),
        ));
    }
    Ok(())
}

impl From<CodecError> for StoreError {
    fn from(value: CodecError) -> Self {
        Self::integrity(value.to_string())
    }
}
impl fmt::Display for StoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(code) = self.refusal {
            write!(f, "{code}: ")?;
        }
        f.write_str(&self.message)
    }
}
impl std::error::Error for StoreError {}

/// Named commit boundaries for a caller's process interruption harness.
/// Returning an error after mutation quarantines this handle until recovery.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CommitPoint {
    CasDurable,
    FrameAppended,
    SegmentDirectorySynced,
    TemporaryHeadSynced,
    HeadRenamed,
    HeadDirectorySynced,
    Acknowledged,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CommitReceipt {
    pub head: CommittedHead,
    pub batch: Digest32,
    /// True means immutable record identities located an already committed batch.
    pub replayed: bool,
}

/// Read-only integrity summary of one committed cell and its explicit
/// transitive dependencies. This is not a witness, recovery receipt, semantic
/// validation, or authorization to write or execute an effect.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CellVerification {
    pub head: Option<CommittedHead>,
    /// Committed records in the requested cell, including its entire prefix.
    pub record_count: u64,
    /// Additional records reached through citations into other cells.
    pub dependency_record_count: u64,
    /// Distinct CAS roots used as bodies or explicit citations.
    pub cas_root_count: u64,
    /// Distinct node and leaf addresses across all verified CAS roots.
    pub cas_object_count: u64,
    /// Sum of the payload lengths of distinct roots. Shared data can occur in
    /// more than one payload, so this is not physical disk usage.
    pub payload_bytes: u64,
}

pub struct GuardContext<'a> {
    pub world: &'a WorldKind,
    pub anchor: &'a Anchor,
    pub head: CommittedHead,
    pub records: &'a [LedgerRecord],
    /// All records at or below the validated anchor, keyed by record digest.
    /// A domain guard may inspect known record kinds without parsing arbitrary bodies.
    pub anchored_records: &'a BTreeMap<Digest32, LedgerRecord>,
}

pub struct CellJournal {
    base: PathBuf,
    cell: LedgerCell,
    world: WorldKind,
    options: StoreOptions,
    sealer_owned: bool,
    quarantined: bool,
    #[cfg(test)]
    rollover_bytes: u64,
    #[cfg(test)]
    cas_mountinfo: Option<String>,
}

struct SegmentState {
    path: PathBuf,
    len: u64,
    committed_len: u64,
    epoch: Option<u64>,
}

struct Snapshot {
    head: Option<CommittedHead>,
    records: Vec<(LedgerRecord, Digest32)>,
    segments: Vec<SegmentState>,
}

struct RecordDependencies {
    records: BTreeSet<Digest32>,
    roots: BTreeSet<Digest32>,
}

impl CellJournal {
    /// Discover the exact world metadata retained in the first committed
    /// segment. A validated genesis (sequence zero) or an unprovisioned cell
    /// has no stored world and returns `None`; orphan headers are never used.
    /// Reads only the bounded header fields, not any record payload. The caller
    /// must still open the returned world and verify the complete record chain.
    pub fn stored_world(
        base: impl AsRef<Path>,
        cell: LedgerCell,
    ) -> Result<Option<WorldKind>, StoreError> {
        let base = fs::canonicalize(base)
            .map_err(|e| StoreError::io("open journal base for world discovery", e))?;
        check_directory_if_present(&base)?;
        let head = read_head_at(&base, cell)?;
        let segments = base
            .join("ledger")
            .join(cell.get().to_string())
            .join("segments");
        check_directory_if_present(&segments)?;
        let Some(head) = head else {
            match fs::read_dir(&segments) {
                Ok(mut entries) => {
                    if entries.next().is_some() {
                        return Err(StoreError::integrity(
                            "segments exist without a committed head",
                        ));
                    }
                }
                Err(error) if error.kind() == io::ErrorKind::NotFound => {}
                Err(error) => {
                    return Err(StoreError::io("inspect undiscovered cell segments", error));
                }
            }
            return Ok(None);
        };
        if head.seq() == 0 {
            return Ok(None);
        }
        let path = segments.join("00000000000000000001.seg");
        if !check_regular_if_present(&path)? {
            return Err(StoreError::integrity(
                "committed cell is missing its first segment",
            ));
        }
        let mut file =
            File::open(path).map_err(|e| StoreError::io("open first committed segment", e))?;
        read_stored_world_header(&mut file).map(Some)
    }

    /// Open an existing base directory without creating files or claiming a writer epoch.
    pub fn open(
        base: impl AsRef<Path>,
        cell: LedgerCell,
        world: WorldKind,
        options: StoreOptions,
    ) -> Result<Self, StoreError> {
        let base = fs::canonicalize(base).map_err(|e| StoreError::io("open journal base", e))?;
        if !base.is_dir() {
            return Err(StoreError::unwritable("journal base is not a directory"));
        }
        encode_segment_header(&world)?;
        Ok(Self {
            base,
            cell,
            world,
            options,
            sealer_owned: false,
            quarantined: false,
            #[cfg(test)]
            rollover_bytes: SEGMENT_ROLLOVER_BYTES,
            #[cfg(test)]
            cas_mountinfo: None,
        })
    }

    /// Open the sealer-owned `CELL_GYM` (`LedgerCell 7`) inside a private `0700` sealer store
    /// (BD-082; ADR-LEDGER-04, INV-LEDGER-4, INV-LEDGER-5).
    ///
    /// Refuses `Real` worlds (`245`), non-directory/symlink store roots (`245`), and on Unix
    /// any store directory whose mode is not strictly `0700` (`245`). Every subdirectory created
    /// under this journal uses creation-time mode `0700`, and every file (`writer.lock`, segments,
    /// temporary heads, committed head) uses creation-time mode `0600`.
    pub fn open_sealer(
        base: impl AsRef<Path>,
        world: WorldKind,
        options: StoreOptions,
    ) -> Result<Self, StoreError> {
        if matches!(world, WorldKind::Real { .. }) {
            return Err(StoreError::unwritable(
                "CELL_GYM cannot store Real worlds (INV-LEDGER-5)",
            ));
        }
        let raw = base.as_ref();
        let meta = fs::symlink_metadata(raw)
            .map_err(|e| StoreError::io("inspect sealer journal base", e))?;
        if !meta.is_dir() || meta.file_type().is_symlink() {
            return Err(StoreError::unwritable(
                "sealer journal base must be a non-symlink directory",
            ));
        }
        #[cfg(unix)]
        if meta.mode() & 0o777 != 0o700 {
            return Err(StoreError::unwritable(
                "sealer journal base must have mode 0700 (ADR-LEDGER-04)",
            ));
        }
        let base =
            fs::canonicalize(raw).map_err(|e| StoreError::io("canonicalize sealer base", e))?;
        encode_segment_header(&world)?;
        Ok(Self {
            base,
            cell: CELL_GYM,
            world,
            options,
            sealer_owned: true,
            quarantined: false,
            #[cfg(test)]
            rollover_bytes: SEGMENT_ROLLOVER_BYTES,
            #[cfg(test)]
            cas_mountinfo: None,
        })
    }

    pub fn base(&self) -> &Path {
        &self.base
    }
    pub fn cell(&self) -> LedgerCell {
        self.cell
    }
    pub fn world(&self) -> &WorldKind {
        &self.world
    }
    pub fn is_quarantined(&self) -> bool {
        self.quarantined
    }

    /// Read-only preflight for callers that stage CAS before appending. Every
    /// mounted subtree beneath CAS must fit the recorded model; an append
    /// still checks the exact verified object closure immediately before use.
    pub fn check_write_admission(&self) -> Result<(), StoreError> {
        self.require_storage(false)?;
        let cas = self.base.join("cas");
        check_directory_if_present(&cas)?;
        if let Some(kind) = self.options.storage_model.admitted_filesystem()
            && self.cas_tree_admitted(&cas, kind)?
        {
            return Ok(());
        }
        Err(StoreError::unwritable(
            "CAS contains a mount outside the recorded storage model",
        ))
    }

    fn cas_tree_admitted(&self, cas: &Path, kind: &str) -> Result<bool, StoreError> {
        #[cfg(test)]
        if let Some(mountinfo) = &self.cas_mountinfo {
            return Ok(cas_mounts_admitted(cas, mountinfo, kind));
        }
        observed_tree_admitted(cas, kind)
    }

    fn cell_dir(&self) -> PathBuf {
        self.base.join("ledger").join(self.cell.get().to_string())
    }
    fn segments_dir(&self) -> PathBuf {
        self.cell_dir().join("segments")
    }
    fn head_path(&self) -> PathBuf {
        self.cell_dir().join("head")
    }

    fn require_storage(&self, allow_quarantined: bool) -> Result<(), StoreError> {
        if self.cell == CELL_GYM && !self.sealer_owned {
            return Err(StoreError::unwritable(
                "CELL_GYM requires the dedicated sealer-owned writer",
            ));
        }
        if self.quarantined && !allow_quarantined {
            return Err(StoreError::unwritable(
                "cell requires recovery after an interrupted or failed write",
            ));
        }
        if let Some(kind) = self.options.storage_model.admitted_filesystem() {
            let paths = [
                self.base.clone(),
                self.base.join("ledger"),
                self.cell_dir(),
                self.segments_dir(),
                self.cell_dir().join("orphans"),
                self.cell_dir().join("writer.lock"),
                self.head_path(),
            ];
            let mut admitted = true;
            for path in paths {
                if observed_filesystem(&path)?.as_deref() != Some(kind) {
                    admitted = false;
                    break;
                }
            }
            if admitted {
                return Ok(());
            }
        }
        Err(StoreError::unwritable(
            "filesystem is outside the implemented recorded storage model",
        ))
    }

    fn lock_writer(&self) -> Result<File, StoreError> {
        let ledger = self.base.join("ledger");
        private_dir(&ledger, &self.base)?;
        let cell = self.cell_dir();
        private_dir(&cell, &ledger)?;
        private_dir(&self.segments_dir(), &cell)?;
        private_dir(&cell.join("orphans"), &cell)?;
        let path = cell.join("writer.lock");
        check_regular_if_present(&path)?;
        let mut options = OpenOptions::new();
        options.read(true).write(true).create(true);
        #[cfg(unix)]
        options.mode(0o600);
        let lock = options
            .open(&path)
            .map_err(|e| StoreError::io("open stable writer lock", e))?;
        let metadata = lock
            .metadata()
            .map_err(|e| StoreError::io("inspect writer lock", e))?;
        #[cfg(unix)]
        {
            let named = fs::symlink_metadata(&path)
                .map_err(|e| StoreError::io("inspect named writer lock", e))?;
            let owner = fs::metadata(&cell)
                .map_err(|e| StoreError::io("inspect writer lock owner", e))?
                .uid();
            if metadata.nlink() != 1
                || metadata.ino() != named.ino()
                || metadata.dev() != named.dev()
                || metadata.mode() & 0o777 != 0o600
                || metadata.uid() != owner
            {
                return Err(StoreError::unwritable(
                    "writer.lock must be one permanent private regular inode",
                ));
            }
        }
        if !metadata.is_file() {
            return Err(StoreError::unwritable("writer lock is not a regular file"));
        }
        lock.lock()
            .map_err(|e| StoreError::io("lock writer inode", e))?;
        // Provisioning is durable even when this process was not the creator.
        lock.sync_all()
            .map_err(|e| StoreError::io("sync writer lock", e))?;
        sync_dir(&cell)?;
        Ok(lock)
    }

    fn acquire_writer(&mut self) -> Result<File, StoreError> {
        let result = self.lock_writer();
        if result.is_err() {
            self.quarantined = true;
        }
        result
    }

    /// Allocate epoch 1 exactly once. Existing malformed heads are never genesis.
    pub fn genesis(&mut self) -> Result<CommittedHead, StoreError> {
        self.require_storage(false)?;
        let _lock = self.acquire_writer()?;
        if self.read_head()?.is_some() {
            return Err(StoreError::fenced());
        }
        if !self.segment_paths()?.is_empty() {
            return Err(StoreError::integrity(
                "segments without a committed head cannot become genesis",
            ));
        }
        let head = CommittedHead::genesis(self.cell);
        if let Err(error) = self.publish_head(head, &mut |_| Ok(())) {
            self.quarantined = true;
            return Err(error);
        }
        Ok(head)
    }

    /// The head is returned only after validating its retained record chain.
    pub fn head(&self) -> Result<Option<CommittedHead>, StoreError> {
        Ok(self.snapshot()?.head)
    }

    pub fn records(&self) -> Result<Vec<LedgerRecord>, StoreError> {
        Ok(self
            .snapshot()?
            .records
            .into_iter()
            .map(|(record, _)| record)
            .collect())
    }

    /// Verify the captured committed prefix and all of its explicit record and
    /// CAS dependencies. Reads only: no lock provisioning, filesystem admission,
    /// sync, repair, or truncation, even on an unadmitted or read-only mount.
    /// Orphan bytes above the captured head remain uncommitted and untouched.
    /// Application-specific body schemas, supersession and signatures still
    /// require their owning semantic verifiers.
    pub fn verify(&self) -> Result<CellVerification, StoreError> {
        let snapshot = self.snapshot()?;
        let record_count = snapshot.records.len() as u64;
        let dependencies = self.record_dependencies(
            snapshot
                .records
                .into_iter()
                .map(|(record, digest)| (digest, record))
                .collect(),
        )?;
        let cas = self.cas()?;
        let mut objects = BTreeSet::new();
        let mut payload_bytes = 0u64;
        for root in &dependencies.roots {
            let tree = cas
                .verify_tree(*root, self.options.max_cas_payload_len)
                .map_err(|e| cas_error(&format!("verify CAS dependency {}", root.to_hex()), e))?;
            payload_bytes = payload_bytes
                .checked_add(tree.object.len)
                .ok_or_else(|| StoreError::resource("verified payload byte count exceeds u64"))?;
            objects.extend(tree.objects);
        }
        Ok(CellVerification {
            head: snapshot.head,
            record_count,
            dependency_record_count: dependencies.records.len() as u64 - record_count,
            cas_root_count: dependencies.roots.len() as u64,
            cas_object_count: objects.len() as u64,
            payload_bytes,
        })
    }

    /// Read a validated historical prefix. A future sequence is not silently clipped.
    pub fn records_through(
        &self,
        seq: u64,
        digest: Digest32,
    ) -> Result<Vec<LedgerRecord>, StoreError> {
        let snapshot = self.snapshot()?;
        validate_row(&snapshot, seq, digest)?;
        Ok(snapshot
            .records
            .into_iter()
            .take_while(|(record, _)| record.seq <= seq)
            .map(|(record, _)| record)
            .collect())
    }

    /// Validate registered cells only; planted ledger/0 and ledger/9 are never opened.
    pub fn anchor(&self) -> Result<Anchor, StoreError> {
        let mut rows = Vec::new();
        for cell in REGISTERED_CELLS {
            let journal = self.reader_for(cell)?;
            if let Some(head) = journal.head()? {
                rows.push((cell, head.seq(), head.digest()));
            }
        }
        Anchor::new(rows).map_err(|e| StoreError::integrity(e.to_string()))
    }

    pub fn validate_anchor(&self, anchor: &Anchor) -> Result<(), StoreError> {
        self.anchored_records(anchor).map(|_| ())
    }

    fn reader_for(&self, cell: LedgerCell) -> Result<Self, StoreError> {
        let mut options = self.options.clone();
        options.storage_model = StorageModel::ReadOnly;
        Self::open(&self.base, cell, self.world.clone(), options)
    }

    fn anchored_records(
        &self,
        anchor: &Anchor,
    ) -> Result<BTreeMap<Digest32, LedgerRecord>, StoreError> {
        let mut records = BTreeMap::new();
        for &(cell, seq, digest) in anchor.rows() {
            let snapshot = self.reader_for(cell)?.snapshot()?;
            validate_row(&snapshot, seq, digest)?;
            records.extend(
                snapshot
                    .records
                    .into_iter()
                    .take_while(|(record, _)| record.seq <= seq)
                    .map(|(record, digest)| (digest, record)),
            );
        }
        Ok(records)
    }

    /// Verify the committed prefix and its CAS bodies, preserve tails, and make
    /// the current head durable again before clearing this handle's quarantine.
    pub fn recover(&mut self) -> Result<Option<CommittedHead>, StoreError> {
        self.require_storage(true)?;
        let _lock = self.acquire_writer()?;
        let result = (|| {
            let snapshot = self.scan(true)?;
            self.verify_committed_cas(&snapshot)?;
            self.preserve_orphans(&snapshot)?;
            for segment in &snapshot.segments {
                if segment.committed_len > 0 {
                    File::open(&segment.path)
                        .and_then(|f| f.sync_all())
                        .map_err(|e| StoreError::io("sync recovered segment", e))?;
                }
            }
            sync_dir(&self.segments_dir())?;
            if snapshot.head.is_some() {
                File::open(self.head_path())
                    .and_then(|f| f.sync_all())
                    .map_err(|e| StoreError::io("sync recovered head", e))?;
            }
            sync_dir(&self.cell_dir())?;
            Ok(snapshot.head)
        })();
        self.quarantined = result.is_err();
        result
    }

    /// Fence an old writer by durably advancing the epoch without rewriting records.
    pub fn takeover(&mut self, expected: ExpectedHead) -> Result<CommittedHead, StoreError> {
        self.require_storage(false)?;
        let _lock = self.acquire_writer()?;
        let snapshot = self.scan(true)?;
        let head = snapshot.head.ok_or_else(StoreError::fenced)?;
        if head.expected() != expected {
            return Err(StoreError::fenced());
        }
        if let Err(error) = self.verify_committed_cas(&snapshot) {
            if error.code() == Some(RefusalCode(245)) {
                self.quarantined = true;
            }
            return Err(error);
        }
        let epoch = head
            .epoch()
            .checked_add(1)
            .ok_or_else(|| StoreError::unwritable("writer epoch exhausted"))?;
        let next = CommittedHead::new(self.cell, epoch, head.seq(), head.digest())?;
        let result = (|| {
            self.preserve_orphans(&snapshot)?;
            self.publish_head(next, &mut |_| Ok(()))?;
            Ok(next)
        })();
        if result.is_err() {
            self.quarantined = true;
        }
        result
    }

    pub fn append(
        &mut self,
        expected: ExpectedHead,
        anchor: &Anchor,
        records: &[LedgerRecord],
        guard: impl FnOnce(&GuardContext<'_>) -> Result<(), StoreError>,
    ) -> Result<CommitReceipt, StoreError> {
        self.append_observed(expected, anchor, records, guard, |_| Ok(()))
    }

    pub fn append_observed(
        &mut self,
        expected: ExpectedHead,
        anchor: &Anchor,
        records: &[LedgerRecord],
        guard: impl FnOnce(&GuardContext<'_>) -> Result<(), StoreError>,
        observe: impl FnMut(CommitPoint) -> io::Result<()>,
    ) -> Result<CommitReceipt, StoreError> {
        self.append_observed_inner(expected, anchor, records, None, guard, observe)
    }

    /// Append a single `RecordKind::HumanAct` record authenticated by a `VerifiedHumanAct`
    /// proof minted solely by `fforest_ledger::humanact::verify` (BD-063 / BD-070).
    /// Real-world acts still refuse `325` until OPEN-AUTH-1 closes; any proof/record mismatch
    /// refuses `247`.
    pub fn append_verified_human_act(
        &mut self,
        expected: ExpectedHead,
        anchor: &Anchor,
        record: &LedgerRecord,
        verified: &VerifiedHumanAct,
        guard: impl FnOnce(&GuardContext<'_>) -> Result<(), StoreError>,
    ) -> Result<CommitReceipt, StoreError> {
        if matches!(self.world, WorldKind::Real { .. }) {
            return Err(StoreError::refused(
                325,
                7,
                "Real HumanAct requires the authority admission path",
            ));
        }
        if record.kind != RecordKind::HumanAct {
            return Err(StoreError::refused(
                247,
                7,
                "append_verified_human_act requires RecordKind::HumanAct",
            ));
        }
        let rec_digest = record_digest(record)?;
        if rec_digest != verified.act().0 || record.author.as_ref() != Some(verified.signer()) {
            return Err(StoreError::refused(
                247,
                7,
                "VerifiedHumanAct proof does not match the HumanAct record digest or author",
            ));
        }
        self.append_observed_inner(
            expected,
            anchor,
            std::slice::from_ref(record),
            Some(verified),
            guard,
            |_| Ok(()),
        )
    }

    /// Append an atomic batch containing one `RecordKind::HumanAct` record authenticated by a
    /// `VerifiedHumanAct` proof alongside its co-committed transition record(s) (BD-276
    /// `[HumanAct, Investigation(Closed)]`), exposing `observe` on commit points.
    pub fn append_batch_with_verified_human_act_observed(
        &mut self,
        expected: ExpectedHead,
        anchor: &Anchor,
        records: &[LedgerRecord],
        verified: &VerifiedHumanAct,
        guard: impl FnOnce(&GuardContext<'_>) -> Result<(), StoreError>,
        observe: impl FnMut(CommitPoint) -> io::Result<()>,
    ) -> Result<CommitReceipt, StoreError> {
        if matches!(self.world, WorldKind::Real { .. }) {
            return Err(StoreError::refused(
                325,
                7,
                "Real HumanAct requires the authority admission path",
            ));
        }
        let human_acts: Vec<&LedgerRecord> = records
            .iter()
            .filter(|r| r.kind == RecordKind::HumanAct)
            .collect();
        if human_acts.len() != 1 {
            return Err(StoreError::refused(
                247,
                7,
                "append_batch_with_verified_human_act_observed requires exactly one HumanAct record",
            ));
        }
        let rec_digest = record_digest(human_acts[0])?;
        if rec_digest != verified.act().0
            || human_acts[0].author.as_ref() != Some(verified.signer())
        {
            return Err(StoreError::refused(
                247,
                7,
                "VerifiedHumanAct proof does not match the HumanAct record digest or author",
            ));
        }
        self.append_observed_inner(expected, anchor, records, Some(verified), guard, observe)
    }

    fn append_observed_inner(
        &mut self,
        expected: ExpectedHead,
        anchor: &Anchor,
        records: &[LedgerRecord],
        verified_human_act: Option<&VerifiedHumanAct>,
        guard: impl FnOnce(&GuardContext<'_>) -> Result<(), StoreError>,
        mut observe: impl FnMut(CommitPoint) -> io::Result<()>,
    ) -> Result<CommitReceipt, StoreError> {
        self.require_storage(false)?;
        if records.is_empty() {
            return Err(StoreError::integrity(
                "an append batch must contain a record",
            ));
        }
        let identity = batch_id(records)?;
        let _lock = self.acquire_writer()?;
        let snapshot = self.scan(true)?;
        let head = snapshot.head.ok_or_else(StoreError::fenced)?;
        // An immutable retry is identified before an expected-head mismatch.
        if let Some(committed) = find_batch(&snapshot, expected, records)? {
            // A new process may observe a renamed head whose directory sync
            // was interrupted. Establish durability before acknowledging it.
            let durable = (|| {
                self.verify_committed_cas(&snapshot)?;
                for segment in &snapshot.segments {
                    if segment.committed_len > 0 {
                        File::open(&segment.path)
                            .and_then(|file| file.sync_all())
                            .map_err(|e| StoreError::io("sync replayed batch segment", e))?;
                    }
                }
                sync_dir(&self.segments_dir())?;
                File::open(self.head_path())
                    .and_then(|file| file.sync_all())
                    .map_err(|e| StoreError::io("sync replayed batch head", e))?;
                sync_dir(&self.cell_dir())
            })();
            if let Err(error) = durable {
                self.quarantined = true;
                return Err(error);
            }
            return Ok(CommitReceipt {
                head: committed,
                batch: identity,
                replayed: true,
            });
        }
        if head.expected() != expected {
            return Err(StoreError::fenced());
        }
        let frames = self.validate_batch(head, records, verified_human_act)?;
        let anchored = self.anchored_records(anchor)?;
        if let Err(error) = self
            .verify_committed_cas(&snapshot)
            .and_then(|()| self.check_dependencies(records, &anchored))
        {
            if error.code() == Some(RefusalCode(245)) {
                self.quarantined = true;
            }
            return Err(error);
        }
        guard(&GuardContext {
            world: &self.world,
            anchor,
            head,
            records,
            anchored_records: &anchored,
        })?;
        observe(CommitPoint::CasDurable).map_err(|e| StoreError::io("CAS durable observer", e))?;
        let last = records.last().expect("nonempty batch");
        let next = CommittedHead::new(self.cell, head.epoch(), last.seq, record_digest(last)?)?;
        let result = (|| {
            self.preserve_orphans(&snapshot)?;
            let last_segment = snapshot
                .segments
                .iter()
                .rev()
                .find(|segment| segment.committed_len > 0);
            #[cfg(test)]
            let rollover = self.rollover_bytes;
            #[cfg(not(test))]
            let rollover = SEGMENT_ROLLOVER_BYTES;
            let reuse = last_segment.filter(|segment| {
                segment.epoch == Some(head.epoch()) && segment.committed_len < rollover
            });
            let (path, mut segment) = if let Some(existing) = reuse {
                let file = OpenOptions::new()
                    .append(true)
                    .open(&existing.path)
                    .map_err(|e| StoreError::io("open append segment", e))?;
                (existing.path.clone(), file)
            } else {
                let path = self
                    .segments_dir()
                    .join(format!("{:020}.seg", records[0].seq));
                let mut file = create_private(&path)?;
                file.write_all(&encode_segment_header(&self.world)?)
                    .map_err(|e| StoreError::io("write segment header", e))?;
                (path, file)
            };
            for frame in frames {
                segment
                    .write_all(&frame)
                    .map_err(|e| StoreError::io("append record frame", e))?;
                observe(CommitPoint::FrameAppended)
                    .map_err(|e| StoreError::io("frame appended observer", e))?;
            }
            segment
                .sync_all()
                .map_err(|e| StoreError::io("sync segment data", e))?;
            sync_dir(path.parent().expect("segment has parent"))?;
            sync_dir(&self.cell_dir())?;
            observe(CommitPoint::SegmentDirectorySynced)
                .map_err(|e| StoreError::io("segment directory observer", e))?;
            self.publish_head(next, &mut observe)?;
            observe(CommitPoint::Acknowledged)
                .map_err(|e| StoreError::io("acknowledgement observer", e))?;
            Ok(CommitReceipt {
                head: next,
                batch: identity,
                replayed: false,
            })
        })();
        if result.is_err() {
            self.quarantined = true;
        }
        result
    }

    fn validate_batch(
        &self,
        head: CommittedHead,
        records: &[LedgerRecord],
        verified_human_act: Option<&VerifiedHumanAct>,
    ) -> Result<Vec<Vec<u8>>, StoreError> {
        let mut seq = head.seq();
        let mut prev = head.digest();
        let mut frames = Vec::with_capacity(records.len());
        for record in records {
            seq = seq
                .checked_add(1)
                .ok_or_else(|| StoreError::unwritable("record sequence exhausted"))?;
            if record.cell != self.cell
                || record.epoch != head.epoch()
                || record.seq != seq
                || record.prev != prev
            {
                return Err(StoreError::integrity(
                    "batch cell, epoch, sequence or previous digest differs from its expected head",
                ));
            }
            check_author_required(record, &self.options.author_required_custom_kinds)?;
            if record.kind == RecordKind::HumanAct {
                if matches!(self.world, WorldKind::Real { .. }) {
                    return Err(StoreError::refused(
                        325,
                        7,
                        "Real HumanAct requires the authority admission path",
                    ));
                }
                let authorized = verified_human_act.is_some_and(|v| {
                    record_digest(record).ok() == Some(v.act().0)
                        && record.author.as_ref() == Some(v.signer())
                });
                if !authorized {
                    return Err(StoreError::refused(
                        247,
                        7,
                        "HumanAct requires the dedicated signature verifier",
                    ));
                }
            }
            let frame = encode_frame(record)?;
            if frame.len() - 8 > self.options.max_record_bytes {
                return Err(StoreError::resource(
                    "record exceeds the caller's allocation limit",
                ));
            }
            prev = record_digest(record)?;
            frames.push(frame);
        }
        Ok(frames)
    }

    fn cas(&self) -> Result<CasStore, StoreError> {
        CasStore::open(&self.base).map_err(|e| cas_error("open CAS", e))
    }

    fn verify_committed_cas(&self, snapshot: &Snapshot) -> Result<(), StoreError> {
        self.ensure_record_dependencies(
            snapshot
                .records
                .iter()
                .map(|(record, digest)| (*digest, record.clone()))
                .collect(),
        )
    }

    /// Follow the explicit record references, never application body formats.
    /// Retained records may cite another cell; resolve those immutable record
    /// bytes before deciding that an absent CAS pathname is a missing object.
    fn ensure_record_dependencies(
        &self,
        initial: BTreeMap<Digest32, LedgerRecord>,
    ) -> Result<(), StoreError> {
        let dependencies = self.record_dependencies(initial)?;
        let cas = self.cas()?;
        self.ensure_cas_durable(&cas, &dependencies.roots)
    }

    fn record_dependencies(
        &self,
        initial: BTreeMap<Digest32, LedgerRecord>,
    ) -> Result<RecordDependencies, StoreError> {
        let cas = self.cas()?;
        let mut pending: BTreeSet<_> = initial.keys().copied().collect();
        let mut known = initial;
        let mut visited = BTreeSet::new();
        let mut roots = BTreeSet::new();
        let mut loaded_cells = false;
        while let Some(id) = pending.pop_first() {
            if !visited.insert(id) {
                continue;
            }
            let record = known
                .get(&id)
                .expect("pending records were resolved")
                .clone();
            roots.insert(record.body);
            for cite in record.cites {
                if known.contains_key(&cite) {
                    pending.insert(cite);
                    continue;
                }
                if cas
                    .contains(cite)
                    .map_err(|e| cas_error("inspect committed dependency", e))?
                {
                    roots.insert(cite);
                    continue;
                }
                if !loaded_cells {
                    for cell in REGISTERED_CELLS {
                        let snapshot = self.reader_for(cell)?.snapshot()?;
                        known.extend(
                            snapshot
                                .records
                                .into_iter()
                                .map(|(record, digest)| (digest, record)),
                        );
                    }
                    loaded_cells = true;
                }
                if known.contains_key(&cite) {
                    pending.insert(cite);
                } else {
                    return Err(StoreError::integrity(format!(
                        "committed dependency {} is missing",
                        cite.to_hex()
                    )));
                }
            }
        }
        Ok(RecordDependencies {
            records: visited,
            roots,
        })
    }

    /// Verify the closures of `roots` and re-establish their durability with one flush for all of them.
    fn ensure_cas_durable(
        &self,
        cas: &CasStore,
        roots: &BTreeSet<Digest32>,
    ) -> Result<(), StoreError> {
        if roots.is_empty() {
            return Ok(());
        }
        for &root in roots {
            self.push_cas_closure(cas, root)?;
        }
        cas.flush()
            .map_err(|e| cas_error("flush CAS dependencies", e))
    }

    fn push_cas_closure(&self, cas: &CasStore, root: Digest32) -> Result<(), StoreError> {
        // Admission of the ledger directory cannot admit a child mount used
        // by CAS. Verify the entire tree and check every containing directory
        // and object mount before treating any fsync as durable storage.
        let objects = cas
            .reachable(root, self.options.max_cas_payload_len)
            .map_err(|e| {
                cas_error(
                    &format!("resolve CAS durability closure {}", root.to_hex()),
                    e,
                )
            })?;
        let mut paths = BTreeSet::from([self.base.join("cas")]);
        for object in objects {
            let path = cas.object_path(object);
            paths.insert(
                path.parent()
                    .expect("CAS object has shard parent")
                    .to_owned(),
            );
            paths.insert(path);
        }
        let admitted = self.options.storage_model.admitted_filesystem();
        for path in paths {
            #[cfg(test)]
            let filesystem = if let Some(mountinfo) = &self.cas_mountinfo {
                filesystem_from_mountinfo(&path, mountinfo)
            } else {
                observed_filesystem(&path)?
            };
            #[cfg(not(test))]
            let filesystem = observed_filesystem(&path)?;
            if admitted.is_none() || filesystem.as_deref() != admitted {
                return Err(StoreError::unwritable(format!(
                    "CAS dependency path {} is outside the recorded storage model",
                    path.display()
                )));
            }
        }
        cas.push_tree(root, self.options.max_cas_payload_len)
            .map(|_| ())
            .map_err(|e| cas_error(&format!("CAS dependency {}", root.to_hex()), e))
    }

    fn check_dependencies(
        &self,
        records: &[LedgerRecord],
        anchored: &BTreeMap<Digest32, LedgerRecord>,
    ) -> Result<(), StoreError> {
        let cas = self.cas()?;
        let visible_roots: BTreeSet<_> = anchored
            .values()
            .flat_map(|record| std::iter::once(record.body).chain(record.cites.iter().copied()))
            .collect();
        let superseded = crate::ledger::guard::superseded_map(anchored);
        let mut verified = BTreeSet::new();
        let mut cited_records = BTreeMap::new();
        for record in records {
            if !cas
                .contains(record.body)
                .map_err(|e| cas_error("inspect new record body", e))?
            {
                return Err(StoreError::dangling(format!(
                    "record body {} is absent from CAS",
                    record.body.to_hex()
                )));
            }
            if verified.insert(record.body) {
                self.push_cas_closure(&cas, record.body)?;
            }
            for &cite in &record.cites {
                if let Some(target_record) = anchored.get(&cite) {
                    cited_records.insert(cite, target_record.clone());
                    continue;
                }
                if !visible_roots.contains(&cite) {
                    return Err(StoreError::dangling(format!(
                        "dependency {} is absent at the supplied anchor",
                        cite.to_hex()
                    )));
                }
                if !cas
                    .contains(cite)
                    .map_err(|e| cas_error("inspect cited CAS dependency", e))?
                {
                    return Err(StoreError::dangling(format!(
                        "CAS dependency {} is absent",
                        cite.to_hex()
                    )));
                }
                if verified.insert(cite) {
                    self.push_cas_closure(&cas, cite)?;
                }
            }
        }
        if !verified.is_empty() {
            cas.flush()
                .map_err(|e| cas_error("flush CAS dependencies", e))?;
        }
        self.ensure_record_dependencies(cited_records)?;
        for record in records {
            for &cite in &record.cites {
                if let Some(&superseding) = superseded.get(&cite) {
                    return Err(StoreError::refused_at(
                        214,
                        6,
                        format!("ledger.cites.{}", cite.to_hex()),
                        format!(
                            "dependency {} was superseded at the supplied anchor by {}",
                            cite.to_hex(),
                            superseding.to_hex()
                        ),
                    ));
                }
            }
        }
        Ok(())
    }

    fn read_head(&self) -> Result<Option<CommittedHead>, StoreError> {
        read_head_at(&self.base, self.cell)
    }

    fn segment_paths(&self) -> Result<Vec<(u64, PathBuf)>, StoreError> {
        let dir = self.segments_dir();
        check_directory_if_present(&self.base.join("ledger"))?;
        check_directory_if_present(&self.cell_dir())?;
        check_directory_if_present(&dir)?;
        let entries = match fs::read_dir(&dir) {
            Ok(entries) => entries,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(error) => return Err(StoreError::io("list retained segments", error)),
        };
        let mut paths = Vec::new();
        for entry in entries {
            let entry = entry.map_err(|e| StoreError::io("read segment entry", e))?;
            let name = entry.file_name();
            let name = name
                .to_str()
                .ok_or_else(|| StoreError::integrity("non-UTF-8 segment name"))?;
            let first = name
                .strip_suffix(".seg")
                .filter(|n| n.len() == 20 && n.bytes().all(|b| b.is_ascii_digit()))
                .and_then(|n| n.parse::<u64>().ok())
                .filter(|n| *n > 0)
                .ok_or_else(|| {
                    StoreError::integrity("segment name must be its 20-digit first sequence")
                })?;
            paths.push((first, entry.path()));
        }
        paths.sort_by_key(|(seq, _)| *seq);
        Ok(paths)
    }

    fn snapshot(&self) -> Result<Snapshot, StoreError> {
        self.scan(false)
    }

    fn scan(&self, include_orphans: bool) -> Result<Snapshot, StoreError> {
        let head = self.read_head()?;
        let target = head.map_or(0, |h| h.seq());
        let header = encode_segment_header(&self.world)?;
        let mut records = Vec::new();
        let mut segments = Vec::new();
        let mut seq = 0u64;
        let mut previous = Digest32([0; 32]);
        let mut epoch = 0u64;
        let paths = self.segment_paths()?;
        if head.is_none() && !paths.is_empty() {
            return Err(StoreError::integrity(
                "segments exist without a committed head",
            ));
        }
        for (first_seq, path) in paths {
            // Readers must not open uncommitted files: recovery may remove
            // one immediately after this directory listing. Writers inspect
            // them only while holding the permanent writer lock.
            if first_seq > target && !include_orphans {
                continue;
            }
            check_regular_if_present(&path)?;
            let mut file =
                File::open(&path).map_err(|e| StoreError::io("open retained segment", e))?;
            let len = file
                .metadata()
                .map_err(|e| StoreError::io("inspect retained segment", e))?
                .len();
            let mut state = SegmentState {
                path,
                len,
                committed_len: 0,
                epoch: None,
            };
            if first_seq > target {
                segments.push(state);
                continue;
            }
            if first_seq
                != seq
                    .checked_add(1)
                    .ok_or_else(|| StoreError::integrity("sequence overflow"))?
            {
                return Err(StoreError::integrity(
                    "retained segments overlap or have a sequence gap",
                ));
            }
            let mut actual_header = vec![0; header.len()];
            read_committed_exact(&mut file, &mut actual_header, "committed segment header")?;
            if actual_header != header {
                return Err(StoreError::integrity(
                    "segment world or format differs from this journal",
                ));
            }
            let mut offset = header.len() as u64;
            while seq < target && offset < len {
                let mut length = [0; 4];
                read_committed_exact(&mut file, &mut length, "committed frame length")?;
                let payload_len = u32::from_le_bytes(length) as usize;
                let frame_len = payload_len
                    .checked_add(8)
                    .ok_or_else(|| StoreError::integrity("frame length overflow"))?;
                if frame_len as u64 > len - offset {
                    return Err(StoreError::integrity("short committed frame"));
                }
                if payload_len > self.options.max_record_bytes {
                    return Err(StoreError::resource(
                        "retained record exceeds the caller's allocation limit",
                    ));
                }
                let mut frame = vec![0; frame_len];
                frame[..4].copy_from_slice(&length);
                read_committed_exact(&mut file, &mut frame[4..], "committed frame")?;
                let (record, used) = decode_frame_prefix(&frame)?;
                if used != frame_len
                    || record.cell != self.cell
                    || record.seq != seq + 1
                    || record.prev != previous
                    || record.epoch < epoch
                    || record.epoch > head.expect("positive target has head").epoch()
                    || state
                        .epoch
                        .is_some_and(|segment_epoch| segment_epoch != record.epoch)
                {
                    return Err(StoreError::integrity(
                        "committed record chain, cell or epoch is inconsistent",
                    ));
                }
                seq = record.seq;
                epoch = record.epoch;
                previous = record_digest(&record)?;
                state.epoch = Some(epoch);
                offset += frame_len as u64;
                state.committed_len = offset;
                records.push((record, previous));
            }
            segments.push(state);
        }
        if (head.is_none() && !segments.is_empty())
            || seq != target
            || head.is_some_and(|h| h.digest() != previous)
        {
            return Err(StoreError::integrity(
                "head does not match the retained committed prefix",
            ));
        }
        Ok(Snapshot {
            head,
            records,
            segments,
        })
    }

    fn preserve_orphans(&self, snapshot: &Snapshot) -> Result<(), StoreError> {
        if snapshot.head.is_none() && !snapshot.segments.is_empty() {
            return Err(StoreError::integrity(
                "cannot recover segments without a committed head",
            ));
        }
        for segment in &snapshot.segments {
            if segment.committed_len > 0 && segment.len <= segment.committed_len {
                continue;
            }
            self.archive_tail(
                &segment.path,
                segment.committed_len,
                segment.len - segment.committed_len,
            )?;
            if segment.committed_len == 0 {
                fs::remove_file(&segment.path)
                    .map_err(|e| StoreError::io("remove archived uncommitted segment", e))?;
            } else {
                let file = OpenOptions::new()
                    .write(true)
                    .open(&segment.path)
                    .map_err(|e| StoreError::io("open archived tail", e))?;
                file.set_len(segment.committed_len)
                    .map_err(|e| StoreError::io("truncate archived tail", e))?;
                file.sync_all()
                    .map_err(|e| StoreError::io("sync recovered prefix", e))?;
            }
        }
        sync_dir(&self.segments_dir())?;
        // Archive and remove any uncommitted `head.tmp.*` staging files left by a crash
        // before atomic head rename (INV-CX-5: 0 uncommitted heads after recovery).
        let cell_dir = self.cell_dir();
        if cell_dir.is_dir() {
            let mut removed_temp_head = false;
            let entries = fs::read_dir(&cell_dir)
                .map_err(|e| StoreError::io("scan cell dir for uncommitted head temps", e))?;
            for entry in entries {
                let entry = entry.map_err(|e| StoreError::io("read cell dir entry", e))?;
                let name = entry.file_name();
                if !name.to_string_lossy().starts_with("head.tmp.") {
                    continue;
                }
                let path = entry.path();
                let meta = fs::symlink_metadata(&path)
                    .map_err(|e| StoreError::io("inspect uncommitted head temp", e))?;
                if !meta.file_type().is_file() {
                    continue;
                }
                if meta.len() > 0 {
                    self.archive_tail(&path, 0, meta.len())?;
                }
                fs::remove_file(&path)
                    .map_err(|e| StoreError::io("remove archived uncommitted head temp", e))?;
                removed_temp_head = true;
            }
            if removed_temp_head {
                sync_dir(&cell_dir)?;
            }
        }
        Ok(())
    }

    fn archive_tail(&self, path: &Path, offset: u64, len: u64) -> Result<(), StoreError> {
        let dir = self.cell_dir().join("orphans");
        let (temp, mut output) = unique_file(&dir, "orphan.tmp")?;
        let mut input = File::open(path).map_err(|e| StoreError::io("open orphan evidence", e))?;
        input
            .seek(SeekFrom::Start(offset))
            .map_err(|e| StoreError::io("seek orphan evidence", e))?;
        // This is an archival filename identity, not a new persisted record format.
        let mut hasher = DomainHasher::new("FMT-LEDGER-1/orphan");
        let mut remaining = len;
        let mut buffer = [0; 64 * 1024];
        while remaining > 0 {
            let n = remaining.min(buffer.len() as u64) as usize;
            input
                .read_exact(&mut buffer[..n])
                .map_err(|e| StoreError::io("read orphan evidence", e))?;
            output
                .write_all(&buffer[..n])
                .map_err(|e| StoreError::io("preserve orphan evidence", e))?;
            hasher.update(&buffer[..n]);
            remaining -= n as u64;
        }
        #[cfg(unix)]
        output
            .set_permissions(fs::Permissions::from_mode(0o400))
            .map_err(|e| StoreError::io("make orphan evidence read-only", e))?;
        output
            .sync_all()
            .map_err(|e| StoreError::io("sync orphan evidence", e))?;
        let digest = Digest32(hasher.finalize().0);
        let dest = dir.join(format!("{}.tail", digest.to_hex()));
        if check_regular_if_present(&dest)? {
            let existing = hash_file(&dest)?;
            if existing != digest {
                return Err(StoreError::integrity(
                    "existing orphan evidence has changed",
                ));
            }
            let evidence = File::open(&dest)
                .map_err(|e| StoreError::io("open existing orphan evidence", e))?;
            #[cfg(unix)]
            {
                if evidence
                    .metadata()
                    .map_err(|e| StoreError::io("inspect existing orphan evidence", e))?
                    .nlink()
                    != 1
                {
                    return Err(StoreError::integrity(
                        "orphan evidence must not alias another file inode",
                    ));
                }
                evidence
                    .set_permissions(fs::Permissions::from_mode(0o400))
                    .map_err(|e| StoreError::io("restore read-only orphan evidence", e))?;
            }
            evidence
                .sync_all()
                .map_err(|e| StoreError::io("sync existing orphan evidence", e))?;
            fs::remove_file(&temp)
                .map_err(|e| StoreError::io("discard identical evidence staging file", e))?;
        } else {
            fs::rename(&temp, &dest).map_err(|e| StoreError::io("publish orphan evidence", e))?;
        }
        sync_dir(&dir)
    }

    fn publish_head(
        &self,
        head: CommittedHead,
        observe: &mut impl FnMut(CommitPoint) -> io::Result<()>,
    ) -> Result<(), StoreError> {
        let dir = self.cell_dir();
        let (temp, mut file) = unique_file(&dir, &format!("head.tmp.{}", head.epoch()))?;
        file.write_all(&encode_head(&head))
            .map_err(|e| StoreError::io("write temporary head", e))?;
        file.sync_all()
            .map_err(|e| StoreError::io("sync temporary head", e))?;
        observe(CommitPoint::TemporaryHeadSynced)
            .map_err(|e| StoreError::io("temporary head observer", e))?;
        fs::rename(&temp, self.head_path())
            .map_err(|e| StoreError::io("atomically replace committed head", e))?;
        observe(CommitPoint::HeadRenamed).map_err(|e| StoreError::io("head rename observer", e))?;
        sync_dir(&dir)?;
        observe(CommitPoint::HeadDirectorySynced)
            .map_err(|e| StoreError::io("head directory observer", e))
    }
}

fn read_head_at(base: &Path, cell: LedgerCell) -> Result<Option<CommittedHead>, StoreError> {
    let cell_dir = base.join("ledger").join(cell.get().to_string());
    check_directory_if_present(&base.join("ledger"))?;
    check_directory_if_present(&cell_dir)?;
    let path = cell_dir.join("head");
    if !check_regular_if_present(&path)? {
        return Ok(None);
    }
    let file = File::open(&path).map_err(|e| StoreError::io("read committed head", e))?;
    let mut bytes = Vec::new();
    file.take(HEAD_BYTES as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| StoreError::io("read committed head", e))?;
    let head = decode_head(&bytes)?;
    if head.cell() != cell {
        return Err(StoreError::integrity(
            "committed head names a different cell",
        ));
    }
    Ok(Some(head))
}

/// Read the world framing without reading any following record bytes. All
/// length prefixes are bounded before allocation; the canonical decoder below
/// remains the sole semantic validator for the resulting complete header.
fn read_stored_world_header(file: &mut File) -> Result<WorldKind, StoreError> {
    fn append(file: &mut File, bytes: &mut Vec<u8>, count: usize) -> Result<(), StoreError> {
        let length = bytes
            .len()
            .checked_add(count)
            .filter(|length| *length <= MAX_STORED_WORLD_HEADER_BYTES)
            .ok_or_else(|| {
                StoreError::resource("stored world header exceeds the discovery byte budget")
            })?;
        let start = bytes.len();
        bytes.resize(length, 0);
        read_committed_exact(file, &mut bytes[start..], "stored world header")
    }
    fn count(file: &mut File, bytes: &mut Vec<u8>) -> Result<usize, StoreError> {
        let start = bytes.len();
        append(file, bytes, 4)?;
        Ok(u32::from_le_bytes(bytes[start..].try_into().expect("four length bytes")) as usize)
    }
    fn string(file: &mut File, bytes: &mut Vec<u8>) -> Result<(), StoreError> {
        let n = count(file, bytes)?;
        append(file, bytes, n)
    }

    let mut bytes = Vec::new();
    append(file, &mut bytes, 3)?;
    if u16::from_le_bytes([bytes[0], bytes[1]]) != FORMAT_VERSION {
        return Err(StoreError::integrity("unknown stored world format version"));
    }
    match bytes[2] {
        0 => {
            append(file, &mut bytes, 96)?;
            let classes = count(file, &mut bytes)?;
            if classes > (MAX_STORED_WORLD_HEADER_BYTES - bytes.len()) / 36 {
                return Err(StoreError::resource(
                    "sealed class count exceeds the discovery byte budget",
                ));
            }
            for _ in 0..classes {
                string(file, &mut bytes)?;
                append(file, &mut bytes, 32)?;
            }
            string(file, &mut bytes)?;
        }
        1 => {
            append(file, &mut bytes, 8)?;
            let rows = count(file, &mut bytes)?;
            let length = rows.checked_mul(42).ok_or_else(|| {
                StoreError::resource("anchor length exceeds the discovery byte budget")
            })?;
            append(file, &mut bytes, length)?;
            append(file, &mut bytes, 1)?;
            match bytes.last().copied().expect("witness option tag") {
                0 => {}
                1 => append(file, &mut bytes, 32)?,
                _ => return Err(StoreError::integrity("unknown stored witness option tag")),
            }
        }
        2 | 3 => string(file, &mut bytes)?,
        _ => return Err(StoreError::integrity("unknown stored world tag")),
    }
    let (header, consumed) = decode_segment_header_prefix(&bytes)?;
    if consumed != bytes.len() {
        return Err(StoreError::integrity(
            "stored world header has trailing bytes",
        ));
    }
    Ok(header.world)
}

fn cas_error(context: &str, error: crate::cas::StoreError) -> StoreError {
    let message = format!("{context}: {error}");
    match error.code() {
        Some(code) => StoreError::refused(code, error.exit_code(), message),
        None if error.exit_code() == 4 => StoreError::resource(message),
        None => StoreError::unwritable(message),
    }
}

fn validate_row(snapshot: &Snapshot, seq: u64, digest: Digest32) -> Result<(), StoreError> {
    let head = snapshot
        .head
        .ok_or_else(|| StoreError::dangling("anchor names an unprovisioned cell"))?;
    if seq > head.seq() {
        return Err(StoreError::dangling(
            "anchor sequence is above the committed head",
        ));
    }
    let actual = if seq == 0 {
        Digest32([0; 32])
    } else {
        snapshot
            .records
            .iter()
            .find(|(record, _)| record.seq == seq)
            .map(|(_, digest)| *digest)
            .ok_or_else(|| StoreError::dangling("anchor names a missing retained record"))?
    };
    if actual != digest {
        return Err(StoreError::integrity(
            "anchor digest differs from the retained record",
        ));
    }
    Ok(())
}

fn find_batch(
    snapshot: &Snapshot,
    expected: ExpectedHead,
    batch: &[LedgerRecord],
) -> Result<Option<CommittedHead>, StoreError> {
    let Some(head) = snapshot.head else {
        return Ok(None);
    };
    // Bind the retry's acknowledged prefix as well as the immutable batch.
    if expected.epoch == 0 || expected.epoch > head.epoch() || expected.seq >= head.seq() {
        return Ok(None);
    }
    let prefix = if expected.seq == 0 {
        Some(Digest32([0; 32]))
    } else {
        snapshot
            .records
            .iter()
            .find(|(record, _)| record.seq == expected.seq)
            .map(|(_, digest)| *digest)
    };
    if prefix != Some(expected.digest) {
        return Ok(None);
    }
    let digests: Vec<_> = batch.iter().map(record_digest).collect::<Result<_, _>>()?;
    for window in snapshot.records.windows(batch.len()) {
        if window[0].0.seq <= expected.seq {
            continue;
        }
        if window.iter().map(|(_, digest)| digest).eq(digests.iter()) {
            let (last, digest) = window.last().expect("nonempty batch");
            return Ok(Some(CommittedHead::new(
                last.cell, last.epoch, last.seq, *digest,
            )?));
        }
    }
    Ok(None)
}

fn check_regular_if_present(path: &Path) -> Result<bool, StoreError> {
    match fs::symlink_metadata(path) {
        Ok(meta) if meta.is_file() && !meta.file_type().is_symlink() => Ok(true),
        Ok(_) => Err(StoreError::integrity(format!(
            "{} must be a regular file",
            path.display()
        ))),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(StoreError::io("inspect journal file", error)),
    }
}

fn check_directory_if_present(path: &Path) -> Result<(), StoreError> {
    match fs::symlink_metadata(path) {
        Ok(meta) if meta.is_dir() && !meta.file_type().is_symlink() => Ok(()),
        Ok(_) => Err(StoreError::integrity(format!(
            "{} must be a directory, never a symlink",
            path.display()
        ))),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(StoreError::io("inspect journal directory", error)),
    }
}

fn read_committed_exact(
    file: &mut File,
    bytes: &mut [u8],
    context: &str,
) -> Result<(), StoreError> {
    file.read_exact(bytes).map_err(|error| {
        if error.kind() == io::ErrorKind::UnexpectedEof {
            StoreError::integrity(format!("short {context}"))
        } else {
            StoreError::io(context, error)
        }
    })
}

fn private_dir(path: &Path, parent: &Path) -> Result<(), StoreError> {
    let mut builder = fs::DirBuilder::new();
    #[cfg(unix)]
    builder.mode(0o700);
    match builder.create(path) {
        Ok(()) => {
            sync_dir(path)?;
            sync_dir(parent)?;
        }
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
        Err(error) => return Err(StoreError::io("provision private ledger directory", error)),
    }
    let meta =
        fs::symlink_metadata(path).map_err(|e| StoreError::io("inspect ledger directory", e))?;
    if !meta.is_dir() || meta.file_type().is_symlink() {
        return Err(StoreError::unwritable(
            "ledger directories must not be symlinks",
        ));
    }
    #[cfg(unix)]
    {
        let owner = fs::metadata(parent)
            .map_err(|e| StoreError::io("inspect ledger parent", e))?
            .uid();
        if meta.mode() & 0o777 != 0o700 || meta.uid() != owner {
            return Err(StoreError::unwritable(
                "ledger directory must be mode 0700 and owned by its ledger parent owner",
            ));
        }
    }
    Ok(())
}

fn create_private(path: &Path) -> Result<File, StoreError> {
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    options.mode(0o600);
    options
        .open(path)
        .map_err(|e| StoreError::io("create journal file", e))
}

fn unique_file(dir: &Path, prefix: &str) -> Result<(PathBuf, File), StoreError> {
    loop {
        let nonce = TEMP_NONCE.fetch_add(1, Ordering::Relaxed);
        let path = dir.join(format!("{prefix}.{nonce}"));
        let mut options = OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        options.mode(0o600);
        match options.open(&path) {
            Ok(file) => return Ok((path, file)),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(StoreError::io("create unique staging file", error)),
        }
    }
}

fn sync_dir(path: &Path) -> Result<(), StoreError> {
    File::open(path)
        .and_then(|file| file.sync_all())
        .map_err(|e| StoreError::io("sync journal directory", e))
}

fn hash_file(path: &Path) -> Result<Digest32, StoreError> {
    let mut file =
        File::open(path).map_err(|e| StoreError::io("read retained orphan evidence", e))?;
    let mut hasher = DomainHasher::new("FMT-LEDGER-1/orphan");
    let mut buffer = [0; 64 * 1024];
    loop {
        let n = file
            .read(&mut buffer)
            .map_err(|e| StoreError::io("hash retained orphan evidence", e))?;
        if n == 0 {
            return Ok(Digest32(hasher.finalize().0));
        }
        hasher.update(&buffer[..n]);
    }
}

/// The type of the filesystem that holds `path`, or `read-only`, without shell commands or environment variables:
/// Linux's mount table, or what macOS answers for the path. Other platforms observe nothing.
fn observed_filesystem(path: &Path) -> Result<Option<String>, StoreError> {
    #[cfg(target_os = "linux")]
    {
        let mountinfo = fs::read_to_string("/proc/self/mountinfo")
            .map_err(|e| StoreError::io("inspect filesystem admission", e))?;
        Ok(filesystem_from_mountinfo(path, &mountinfo))
    }
    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    {
        super::apfs::filesystem(path)
    }
    #[cfg(not(any(target_os = "linux", all(target_os = "macos", target_arch = "aarch64"))))]
    {
        let _ = path;
        Ok(None)
    }
}

/// Whether `cas` and every mount below it are writable filesystems of type `kind`.
fn observed_tree_admitted(cas: &Path, kind: &str) -> Result<bool, StoreError> {
    #[cfg(target_os = "linux")]
    {
        let mountinfo = fs::read_to_string("/proc/self/mountinfo")
            .map_err(|e| StoreError::io("inspect CAS staging admission", e))?;
        Ok(cas_mounts_admitted(cas, &mountinfo, kind))
    }
    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    {
        Ok(kind == super::apfs::APFS && super::apfs::mounts_admitted(cas)?)
    }
    #[cfg(not(any(target_os = "linux", all(target_os = "macos", target_arch = "aarch64"))))]
    {
        let _ = (cas, kind);
        Ok(false)
    }
}

#[cfg(any(target_os = "linux", test))]
fn filesystem_from_mountinfo(path: &Path, mountinfo: &str) -> Option<String> {
    let mut best: Option<(usize, String)> = None;
    for line in mountinfo.lines() {
        let Some((left, right)) = line.split_once(" - ") else {
            continue;
        };
        let fields: Vec<_> = left.split_ascii_whitespace().collect();
        if fields.len() < 6 {
            continue;
        }
        let Some(mount) = unescape_mount_path(fields[4]) else {
            continue;
        };
        let mut after = right.split_ascii_whitespace();
        let Some(kind) = after.next() else {
            continue;
        };
        // A read-only child mount must shadow an admitted writable parent.
        let kind = if fields[5].split(',').any(|option| option == "rw") {
            kind
        } else {
            "read-only"
        };
        let mount = PathBuf::from(mount);
        if path.starts_with(&mount) {
            let length = mount.as_os_str().len();
            if best.as_ref().is_none_or(|(seen, _)| length >= *seen) {
                best = Some((length, kind.to_owned()));
            }
        }
    }
    best.map(|(_, kind)| kind)
}

#[cfg(any(target_os = "linux", test))]
fn cas_mounts_admitted(cas: &Path, mountinfo: &str, kind: &str) -> bool {
    if filesystem_from_mountinfo(cas, mountinfo).as_deref() != Some(kind) {
        return false;
    }
    for line in mountinfo.lines() {
        let Some((left, _)) = line.split_once(" - ") else {
            continue;
        };
        let Some(encoded) = left.split_ascii_whitespace().nth(4) else {
            continue;
        };
        let Some(mount) = unescape_mount_path(encoded).map(PathBuf::from) else {
            continue;
        };
        if mount.starts_with(cas)
            && filesystem_from_mountinfo(&mount, mountinfo).as_deref() != Some(kind)
        {
            return false;
        }
    }
    true
}

#[cfg(any(target_os = "linux", test))]
fn unescape_mount_path(text: &str) -> Option<String> {
    let bytes = text.as_bytes();
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'\\' {
            let code = bytes.get(i + 1..i + 4)?;
            let byte = match code {
                b"040" => b' ',
                b"011" => b'\t',
                b"012" => b'\n',
                b"134" => b'\\',
                _ => return None,
            };
            decoded.push(byte);
            i += 4;
        } else {
            decoded.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8(decoded).ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use fforest_core::ids::TenantId;
    use fforest_core::time::{ForestTime, TimeBounds, TimeEvidence, TimeSource};

    struct TestDir(PathBuf);
    impl TestDir {
        fn new() -> Self {
            // The build disk, not /tmp (which may be tmpfs). This is an
            // integration fixture's model reference, not a production gate.
            let parent =
                Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/ledger-store-tests");
            fs::create_dir_all(&parent).unwrap();
            loop {
                let path = parent.join(TEMP_NONCE.fetch_add(1, Ordering::Relaxed).to_string());
                match fs::create_dir(&path) {
                    Ok(()) => return Self(path),
                    Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
                    Err(error) => panic!("create fixture: {error}"),
                }
            }
        }
    }
    impl Drop for TestDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn world() -> WorldKind {
        WorldKind::Shadow {
            tenant: TenantId::new("syn-store-test").unwrap(),
        }
    }

    /// The type a mount must have to be admitted here.
    const HOST_FS: &str = if cfg!(target_os = "macos") {
        "apfs"
    } else {
        "ext4"
    };

    fn options() -> StoreOptions {
        StoreOptions {
            storage_model: StorageModel::for_host(Digest32([0x6d; 32])),
            ..StoreOptions::default()
        }
    }

    fn journal(base: &TestDir) -> CellJournal {
        CellJournal::open(&base.0, CELL_EVID, world(), options()).unwrap()
    }

    fn writable_fixture() -> Option<TestDir> {
        let dir = TestDir::new();
        let mut store = journal(&dir);
        match store.require_storage(false) {
            Ok(()) => Some(dir),
            Err(error) => {
                assert_eq!(error.code(), Some(RefusalCode(245)));
                assert_eq!(error.exit_code(), 5);
                assert!(!error.retryable());
                assert_eq!(code(store.genesis().unwrap_err()), Some(245));
                assert_eq!(store.head().unwrap(), None);
                assert!(store.records().unwrap().is_empty());
                assert!(!dir.0.join("ledger").exists());
                eprintln!(
                    "read-only storage behavior verified; positive journal write cases require an admitted {HOST_FS} fixture and were not exercised on this host"
                );
                None
            }
        }
    }

    fn body(base: &TestDir, bytes: &[u8]) -> Digest32 {
        CasStore::open(&base.0)
            .unwrap()
            .put_bytes(bytes)
            .unwrap()
            .root
    }

    fn next(head: CommittedHead, body: Digest32) -> LedgerRecord {
        LedgerRecord {
            cell: head.cell(),
            epoch: head.epoch(),
            seq: head.seq() + 1,
            prev: head.digest(),
            body,
            cites: vec![],
            kind: RecordKind::SnapshotImport,
            author: None,
            recorded: TimeBounds::new(
                ForestTime::EPOCH,
                ForestTime::from_micros(1),
                TimeEvidence {
                    source: TimeSource::HostClock,
                    receipt: None,
                },
            )
            .unwrap(),
        }
    }

    fn after(record: &LedgerRecord) -> CommittedHead {
        CommittedHead::new(
            record.cell,
            record.epoch,
            record.seq,
            record_digest(record).unwrap(),
        )
        .unwrap()
    }

    fn append_one(
        store: &mut CellJournal,
        head: CommittedHead,
        record: &LedgerRecord,
    ) -> CommittedHead {
        store
            .append(
                head.expected(),
                &Anchor::default(),
                std::slice::from_ref(record),
                |_| Ok(()),
            )
            .unwrap()
            .head
    }

    fn code(error: StoreError) -> Option<u16> {
        error.code().map(|code| code.0)
    }

    fn segment_bytes(store: &CellJournal) -> Vec<(u64, Vec<u8>)> {
        store
            .segment_paths()
            .unwrap()
            .into_iter()
            .map(|(seq, path)| (seq, fs::read(path).unwrap()))
            .collect()
    }

    /// An offline export has canonical frames and a head but no writer lock or
    /// admitted storage model. Verification must not try to provision either.
    fn backup_cell(base: &TestDir, cell: LedgerCell, records: &[LedgerRecord]) {
        let dir = base.0.join("ledger").join(cell.get().to_string());
        let segments = dir.join("segments");
        fs::create_dir_all(&segments).unwrap();
        let head = records
            .last()
            .map(after)
            .unwrap_or_else(|| CommittedHead::genesis(cell));
        if !records.is_empty() {
            let mut bytes = encode_segment_header(&world()).unwrap();
            for record in records {
                bytes.extend(encode_frame(record).unwrap());
            }
            fs::write(segments.join("00000000000000000001.seg"), bytes).unwrap();
        }
        fs::write(dir.join("head"), encode_head(&head)).unwrap();
    }

    fn backup_bytes(path: &Path) -> BTreeMap<PathBuf, Option<Vec<u8>>> {
        let mut state = BTreeMap::new();
        for entry in fs::read_dir(path).unwrap() {
            let entry = entry.unwrap();
            let path = entry.path();
            if entry.file_type().unwrap().is_dir() {
                state.insert(path.clone(), None);
                state.extend(backup_bytes(&path));
            } else {
                state.insert(path.clone(), Some(fs::read(path).unwrap()));
            }
        }
        state
    }

    #[test]
    fn read_only_verification_of_empty_and_genesis_cells_never_provisions() {
        let dir = TestDir::new();
        let store = CellJournal::open(&dir.0, CELL_EVID, world(), StoreOptions::default()).unwrap();
        let empty = store.verify().unwrap();
        assert_eq!(empty.head, None);
        assert_eq!(empty.record_count, 0);
        assert_eq!(empty.dependency_record_count, 0);
        assert_eq!(empty.cas_root_count, 0);
        assert_eq!(empty.cas_object_count, 0);
        assert_eq!(empty.payload_bytes, 0);
        assert!(!dir.0.join("ledger").exists());
        assert!(!dir.0.join("cas").exists());

        backup_cell(&dir, CELL_EVID, &[]);
        let before = backup_bytes(&dir.0);
        assert_eq!(
            store.verify().unwrap().head,
            Some(CommittedHead::genesis(CELL_EVID))
        );
        assert_eq!(backup_bytes(&dir.0), before);
        assert!(!store.cell_dir().join("writer.lock").exists());
    }

    #[test]
    fn read_only_verification_checks_cross_cell_closure_and_preserves_orphans() {
        let dir = TestDir::new();
        let source_root = body(&dir, b"source");
        let target_root = body(&dir, b"derived");
        let source = next(CommittedHead::genesis(CELL_EVID), source_root);
        let mut first = next(CommittedHead::genesis(CELL_CLAIM), target_root);
        first.cites = vec![source.digest().unwrap()];
        let mut second = next(after(&first), source_root);
        second.cites = vec![target_root];
        backup_cell(&dir, CELL_EVID, std::slice::from_ref(&source));
        backup_cell(&dir, CELL_CLAIM, &[first, second.clone()]);
        let store =
            CellJournal::open(&dir.0, CELL_CLAIM, world(), StoreOptions::default()).unwrap();
        let segment = store.segments_dir().join("00000000000000000001.seg");
        OpenOptions::new()
            .append(true)
            .open(&segment)
            .unwrap()
            .write_all(b"torn tail")
            .unwrap();
        fs::write(
            store.segments_dir().join("00000000000000000003.seg"),
            b"uncommitted segment",
        )
        .unwrap();
        let before = backup_bytes(&dir.0);
        let report = store.verify().unwrap();
        assert_eq!(report.head, Some(after(&second)));
        assert_eq!(report.record_count, 2);
        assert_eq!(report.dependency_record_count, 1);
        assert_eq!(report.cas_root_count, 2);
        assert_eq!(report.cas_object_count, 4);
        assert_eq!(report.payload_bytes, 13);
        assert_eq!(store.verify().unwrap(), report);
        assert_eq!(backup_bytes(&dir.0), before);
        assert!(!store.cell_dir().join("writer.lock").exists());
        assert!(!store.cell_dir().join("orphans").exists());
    }

    #[test]
    fn read_only_verification_refuses_missing_transitive_or_corrupt_evidence() {
        let dir = TestDir::new();
        let source_root = body(&dir, b"source");
        let middle_root = body(&dir, b"middle");
        let target_root = body(&dir, b"target");
        let source = next(CommittedHead::genesis(CELL_EVID), source_root);
        let mut middle = next(CommittedHead::genesis(CELL_CLAIM), middle_root);
        middle.cites = vec![source.digest().unwrap()];
        let mut target = next(CommittedHead::genesis(CELL_FCST), target_root);
        target.cites = vec![middle.digest().unwrap()];
        backup_cell(&dir, CELL_EVID, std::slice::from_ref(&source));
        backup_cell(&dir, CELL_CLAIM, std::slice::from_ref(&middle));
        backup_cell(&dir, CELL_FCST, std::slice::from_ref(&target));
        let store = CellJournal::open(&dir.0, CELL_FCST, world(), StoreOptions::default()).unwrap();
        let report = store.verify().unwrap();
        assert_eq!(report.record_count, 1);
        assert_eq!(report.dependency_record_count, 2);
        assert_eq!(report.cas_root_count, 3);
        let cas = CasStore::open(&dir.0).unwrap();
        let leaf = cas.verify(source_root, 1024).unwrap().chunks[0];
        fs::write(cas.object_path(leaf), b"tamper").unwrap();
        let before = backup_bytes(&dir.0);
        assert_eq!(code(store.verify().unwrap_err()), Some(218));
        assert_eq!(backup_bytes(&dir.0), before);
        fs::remove_file(cas.object_path(source_root)).unwrap();
        let before = backup_bytes(&dir.0);
        assert_eq!(code(store.verify().unwrap_err()), Some(218));
        assert_eq!(backup_bytes(&dir.0), before);

        // A valid hash chain is not enough when a transitive record is missing.
        fs::remove_dir_all(dir.0.join("ledger/1")).unwrap();
        let before = backup_bytes(&dir.0);
        assert_eq!(code(store.verify().unwrap_err()), Some(218));
        assert_eq!(backup_bytes(&dir.0), before);
    }

    #[test]
    fn read_only_verification_preserves_caller_budget_failure() {
        let dir = TestDir::new();
        let root = body(&dir, b"more than four bytes");
        let record = next(CommittedHead::genesis(CELL_EVID), root);
        backup_cell(&dir, CELL_EVID, &[record]);
        let store = CellJournal::open(
            &dir.0,
            CELL_EVID,
            world(),
            StoreOptions {
                max_cas_payload_len: 4,
                ..StoreOptions::default()
            },
        )
        .unwrap();
        let before = backup_bytes(&dir.0);
        let error = store.verify().unwrap_err();
        assert_eq!(error.code(), None);
        assert_eq!(error.exit_code(), 4);
        assert_eq!(backup_bytes(&dir.0), before);
        let wrong_world = CellJournal::open(
            &dir.0,
            CELL_EVID,
            WorldKind::Shadow {
                tenant: TenantId::new("other-tenant").unwrap(),
            },
            StoreOptions::default(),
        )
        .unwrap();
        assert_eq!(code(wrong_world.verify().unwrap_err()), Some(218));
        assert_eq!(backup_bytes(&dir.0), before);
    }

    fn header_golden(name: &str) -> Vec<u8> {
        let (_, hex) = include_str!("../../tests/golden/ledger-v1.txt")
            .lines()
            .filter_map(|line| line.split_once(' '))
            .find(|(key, _)| *key == name)
            .unwrap();
        hex.as_bytes()
            .as_chunks::<2>()
            .0
            .iter()
            .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap())
            .collect()
    }

    #[test]
    fn stored_world_discovers_golden_metadata_without_reading_the_large_tail() {
        let dir = TestDir::new();
        let root = body(&dir, b"world-bound evidence");
        let record = next(CommittedHead::genesis(CELL_EVID), root);
        backup_cell(&dir, CELL_EVID, std::slice::from_ref(&record));
        let path = dir.0.join("ledger/1/segments/00000000000000000001.seg");
        for name in ["world_sim", "world_replay", "world_shadow", "world_real"] {
            let header = header_golden(name);
            let expected = decode_segment_header_prefix(&header).unwrap().0.world;
            let mut file = File::create(&path).unwrap();
            file.write_all(&header).unwrap();
            file.write_all(&encode_frame(&record).unwrap()).unwrap();
            // A large sparse orphan tail must not be allocated or parsed to
            // discover a few hundred bytes of stored world metadata.
            file.set_len(16 * 1024 * 1024).unwrap();
            assert_eq!(
                CellJournal::stored_world(&dir.0, CELL_EVID).unwrap(),
                Some(expected.clone())
            );
            let reader =
                CellJournal::open(&dir.0, CELL_EVID, expected, StoreOptions::default()).unwrap();
            assert_eq!(reader.verify().unwrap().record_count, 1);
            let mut input = File::open(&path).unwrap();
            read_stored_world_header(&mut input).unwrap();
            assert_eq!(input.stream_position().unwrap(), header.len() as u64);
            assert_eq!(fs::metadata(&path).unwrap().len(), 16 * 1024 * 1024);
            assert!(!dir.0.join("ledger/1/writer.lock").exists());
        }
    }

    #[test]
    fn stored_world_ignores_uncommitted_headers_and_rejects_missing_history() {
        let dir = TestDir::new();
        assert_eq!(CellJournal::stored_world(&dir.0, CELL_EVID).unwrap(), None);
        assert!(!dir.0.join("ledger").exists());
        backup_cell(&dir, CELL_EVID, &[]);
        let path = dir.0.join("ledger/1/segments/00000000000000000001.seg");
        fs::write(&path, header_golden("world_sim")).unwrap();
        let before = backup_bytes(&dir.0);
        assert_eq!(CellJournal::stored_world(&dir.0, CELL_EVID).unwrap(), None);
        assert_eq!(backup_bytes(&dir.0), before);
        fs::remove_file(dir.0.join("ledger/1/head")).unwrap();
        assert_eq!(
            code(CellJournal::stored_world(&dir.0, CELL_EVID).unwrap_err()),
            Some(218)
        );
        fs::write(
            dir.0.join("ledger/1/head"),
            encode_head(&CommittedHead::new(CELL_EVID, 1, 1, Digest32([8; 32])).unwrap()),
        )
        .unwrap();
        fs::remove_file(&path).unwrap();
        assert_eq!(
            code(CellJournal::stored_world(&dir.0, CELL_EVID).unwrap_err()),
            Some(218)
        );
        fs::write(dir.0.join("ledger/1/head"), b"bad head").unwrap();
        assert_eq!(
            code(CellJournal::stored_world(&dir.0, CELL_EVID).unwrap_err()),
            Some(218)
        );
    }

    #[test]
    fn stored_world_refuses_malformed_or_oversized_lengths_before_allocation() {
        let dir = TestDir::new();
        let record = next(CommittedHead::genesis(CELL_EVID), Digest32([5; 32]));
        backup_cell(&dir, CELL_EVID, &[record]);
        let path = dir.0.join("ledger/1/segments/00000000000000000001.seg");
        for invalid in [
            vec![2, 0, 2],
            vec![1, 0, 9],
            vec![1, 0, 2, 2, 0, 0, 0, b'a'],
        ] {
            fs::write(&path, invalid).unwrap();
            assert_eq!(
                code(CellJournal::stored_world(&dir.0, CELL_EVID).unwrap_err()),
                Some(218)
            );
        }
        let mut oversized_sim = vec![1, 0, 0];
        oversized_sim.extend([0; 96]);
        oversized_sim.extend(u32::MAX.to_le_bytes());
        let mut oversized_replay = vec![1, 0, 1];
        oversized_replay.extend([0; 8]);
        oversized_replay.extend(u32::MAX.to_le_bytes());
        for invalid in [
            vec![1, 0, 2, 255, 255, 255, 255],
            oversized_sim,
            oversized_replay,
        ] {
            fs::write(&path, invalid).unwrap();
            let error = CellJournal::stored_world(&dir.0, CELL_EVID).unwrap_err();
            assert_eq!(error.code(), None);
            assert_eq!(error.exit_code(), 4);
        }
    }

    #[test]
    fn default_read_only_and_unsupported_models_never_provision() {
        let dir = TestDir::new();
        let other_platform = if cfg!(target_os = "macos") {
            StorageModel::RecordedExt4LinuxX86_64 {
                evidence: Digest32([1; 32]),
            }
        } else {
            StorageModel::RecordedApfsDarwinAarch64 {
                evidence: Digest32([1; 32]),
            }
        };
        for model in [
            StorageModel::ReadOnly,
            other_platform,
            StorageModel::for_host(Digest32([0; 32])),
        ] {
            let mut store = CellJournal::open(
                &dir.0,
                CELL_EVID,
                world(),
                StoreOptions {
                    storage_model: model,
                    ..StoreOptions::default()
                },
            )
            .unwrap();
            assert_eq!(store.head().unwrap(), None);
            assert_eq!(code(store.genesis().unwrap_err()), Some(245));
            assert!(!dir.0.join("ledger").exists());
        }
        let mut sealed = CellJournal::open(&dir.0, CELL_GYM, world(), options()).unwrap();
        assert_eq!(code(sealed.genesis().unwrap_err()), Some(245));
        assert!(!dir.0.join("ledger").exists());
    }

    #[test]
    fn sealer_owned_cell_gym_creates_0700_dirs_and_0600_files() {
        let dir = TestDir::new();
        // Real world is always refused (INV-LEDGER-5).
        let real_world = WorldKind::Real {
            tenant: TenantId::new("real-co").unwrap(),
        };
        assert_eq!(
            code(
                CellJournal::open_sealer(&dir.0, real_world, options())
                    .err()
                    .expect("real world refused")
            ),
            Some(245)
        );
        // Non-0700 base directory is refused on Unix.
        #[cfg(unix)]
        {
            fs::set_permissions(&dir.0, fs::Permissions::from_mode(0o755)).unwrap();
            assert_eq!(
                code(
                    CellJournal::open_sealer(&dir.0, world(), options())
                        .err()
                        .expect("non-0700 refused")
                ),
                Some(245)
            );
            fs::set_permissions(&dir.0, fs::Permissions::from_mode(0o700)).unwrap();
        }
        let mut gym = CellJournal::open_sealer(&dir.0, world(), options()).unwrap();
        assert_eq!(gym.cell(), CELL_GYM);
        if gym.require_storage(false).is_err() {
            return;
        }
        let head = gym.genesis().unwrap();
        assert_eq!(head.seq(), 0);
        let mut cas = CasStore::open(&dir.0).unwrap();
        let body = cas.put_bytes(b"sealed-gym-payload").unwrap().root;
        let rec = next(head, body);
        let receipt = gym
            .append(head.expected(), &Anchor::new(vec![]).unwrap(), &[rec], |_| Ok(()))
            .unwrap();
        assert_eq!(receipt.head.seq(), 1);
        #[cfg(unix)]
        {
            for d in [
                dir.0.join("ledger"),
                dir.0.join("ledger/7"),
                dir.0.join("ledger/7/segments"),
                dir.0.join("ledger/7/orphans"),
            ] {
                assert_eq!(fs::metadata(&d).unwrap().mode() & 0o777, 0o700);
            }
            for f in [
                dir.0.join("ledger/7/writer.lock"),
                dir.0.join("ledger/7/head"),
                dir.0.join("ledger/7/segments/00000000000000000001.seg"),
            ] {
                assert_eq!(fs::metadata(&f).unwrap().mode() & 0o777, 0o600);
            }
        }
    }

    #[test]
    fn observed_mount_uses_longest_prefix_and_read_only_overrides_parent() {
        let mounts = "1 0 1:1 / / rw - ext4 disk rw\n2 1 1:2 / /data rw - nfs server rw\n3 1 1:3 / /local ro - ext4 disk rw\n4 1 1:4 / /space\\040dir rw - tmpfs tmpfs rw\n";
        assert_eq!(
            filesystem_from_mountinfo(Path::new("/ordinary/file"), mounts).as_deref(),
            Some("ext4")
        );
        assert_eq!(
            filesystem_from_mountinfo(Path::new("/data/file"), mounts).as_deref(),
            Some("nfs")
        );
        assert_eq!(
            filesystem_from_mountinfo(Path::new("/database/file"), mounts).as_deref(),
            Some("ext4")
        );
        assert_eq!(
            filesystem_from_mountinfo(Path::new("/local/file"), mounts).as_deref(),
            Some("read-only")
        );
        assert_eq!(
            filesystem_from_mountinfo(Path::new("/space dir/file"), mounts).as_deref(),
            Some("tmpfs")
        );
        assert_eq!(unescape_mount_path("/bad\\999"), None);
    }

    #[test]
    fn store_errors_derive_registered_exit_retry_and_teaching_metadata() {
        let stale = StoreError::refused(214, 8, "fixture stale dependency");
        assert_eq!(stale.exit_code(), 6);
        assert!(stale.retryable());
        let refusal = stale.as_refusal().unwrap().unwrap();
        assert_eq!(refusal.code(), RefusalCode(214));
        assert_eq!(refusal.exit().0, stale.exit_code());
        assert_eq!(refusal.retryable(), stale.retryable());
        let budget = StoreError::resource("caller byte budget");
        assert!(budget.as_refusal().unwrap().is_none());
        assert_eq!(budget.exit_code(), 4);
        assert!(
            StoreError::refused(999, 8, "unregistered code")
                .as_refusal()
                .is_err()
        );
    }

    #[test]
    fn genesis_round_trip_and_historical_anchor_are_real_file_reads() {
        let Some(dir) = writable_fixture() else {
            return;
        };
        let root = body(&dir, b"durable evidence");
        let mut store = journal(&dir);
        assert_eq!(store.head().unwrap(), None);
        let initial = store.genesis().unwrap();
        assert_eq!(initial, CommittedHead::genesis(CELL_EVID));
        let first = next(initial, root);
        let committed = append_one(&mut store, initial, &first);
        let reopened = journal(&dir);
        assert_eq!(reopened.head().unwrap(), Some(committed));
        assert_eq!(reopened.records().unwrap(), vec![first]);
        assert!(
            reopened
                .records_through(0, Digest32([0; 32]))
                .unwrap()
                .is_empty()
        );
        assert_eq!(
            code(reopened.records_through(2, committed.digest()).unwrap_err()),
            Some(217)
        );
        assert_eq!(
            code(reopened.records_through(1, Digest32([0; 32])).unwrap_err()),
            Some(218)
        );
        assert_eq!(
            fs::metadata(store.cell_dir().join("writer.lock"))
                .unwrap()
                .len(),
            0
        );
    }

    #[test]
    fn competing_genesis_stale_fences_and_immutable_retries() {
        let Some(dir) = writable_fixture() else {
            return;
        };
        let root = body(&dir, b"first payload");
        let other_root = body(&dir, b"another payload");
        let mut winner = journal(&dir);
        let mut loser = journal(&dir);
        let genesis = winner.genesis().unwrap();
        assert_eq!(code(loser.genesis().unwrap_err()), Some(238));
        let first = next(genesis, root);
        let head = append_one(&mut winner, genesis, &first);
        let before = segment_bytes(&winner);
        let stale = next(genesis, other_root);
        assert_eq!(
            code(
                loser
                    .append(genesis.expected(), &Anchor::default(), &[stale], |_| Ok(()))
                    .unwrap_err()
            ),
            Some(238)
        );
        let retry = loser
            .append(genesis.expected(), &Anchor::default(), &[first], |_| {
                panic!("committed retry must not repeat semantic work")
            })
            .unwrap();
        assert!(retry.replayed);
        assert_eq!(retry.head, head);
        assert_eq!(segment_bytes(&winner), before);
        assert_eq!(winner.records().unwrap().len(), 1);
    }

    #[test]
    fn takeover_preserves_lock_inode_and_record_bytes_and_rotates_segment() {
        let Some(dir) = writable_fixture() else {
            return;
        };
        let root = body(&dir, b"evidence");
        let mut old = journal(&dir);
        let genesis = old.genesis().unwrap();
        let first = next(genesis, root);
        let head = append_one(&mut old, genesis, &first);
        let original = segment_bytes(&old);
        #[cfg(unix)]
        let inode = fs::metadata(old.cell_dir().join("writer.lock"))
            .unwrap()
            .ino();
        let mut current = journal(&dir);
        let fenced = current.takeover(head.expected()).unwrap();
        assert_eq!(
            (fenced.epoch(), fenced.seq(), fenced.digest()),
            (2, head.seq(), head.digest())
        );
        assert_eq!(segment_bytes(&current), original);
        let stale = next(head, root);
        assert_eq!(
            code(
                old.append(head.expected(), &Anchor::default(), &[stale], |_| Ok(()))
                    .unwrap_err()
            ),
            Some(238)
        );
        let second = next(fenced, root);
        append_one(&mut current, fenced, &second);
        let segments = segment_bytes(&current);
        assert_eq!(
            segments.iter().map(|(seq, _)| *seq).collect::<Vec<_>>(),
            vec![1, 2]
        );
        assert_eq!(segments[0], original[0]);
        #[cfg(unix)]
        assert_eq!(
            fs::metadata(current.cell_dir().join("writer.lock"))
                .unwrap()
                .ino(),
            inode
        );
        assert_eq!(current.records().unwrap(), vec![first, second]);
    }

    #[test]
    fn every_commit_boundary_recovers_a_whole_batch_and_retry_never_duplicates() {
        for stop in [
            CommitPoint::CasDurable,
            CommitPoint::FrameAppended,
            CommitPoint::SegmentDirectorySynced,
            CommitPoint::TemporaryHeadSynced,
            CommitPoint::HeadRenamed,
            CommitPoint::HeadDirectorySynced,
            CommitPoint::Acknowledged,
        ] {
            let Some(dir) = writable_fixture() else {
                return;
            };
            let root = body(&dir, b"durable batch body");
            let mut store = journal(&dir);
            let genesis = store.genesis().unwrap();
            let first = next(genesis, root);
            let before = append_one(&mut store, genesis, &first);
            let second = next(before, root);
            let third = next(after(&second), root);
            let batch = [second.clone(), third.clone()];
            let result = store.append_observed(
                before.expected(),
                &Anchor::default(),
                &batch,
                |_| Ok(()),
                |at| {
                    if at == stop {
                        Err(io::Error::other("injected interruption"))
                    } else {
                        Ok(())
                    }
                },
            );
            assert_eq!(code(result.unwrap_err()), Some(245), "{stop:?}");
            let published = matches!(
                stop,
                CommitPoint::HeadRenamed
                    | CommitPoint::HeadDirectorySynced
                    | CommitPoint::Acknowledged
            );
            assert_eq!(
                store.records().unwrap().len(),
                if published { 3 } else { 1 },
                "{stop:?}"
            );
            if stop != CommitPoint::CasDurable {
                assert!(store.is_quarantined());
                assert_eq!(
                    code(
                        store
                            .append(before.expected(), &Anchor::default(), &batch, |_| Ok(()))
                            .unwrap_err()
                    ),
                    Some(245)
                );
            }
            store.recover().unwrap();
            assert!(!store.is_quarantined());
            let receipt = store
                .append(before.expected(), &Anchor::default(), &batch, |_| Ok(()))
                .unwrap();
            assert_eq!(receipt.replayed, published, "{stop:?}");
            assert_eq!(receipt.head, after(&third));
            assert_eq!(store.records().unwrap(), vec![first, second, third]);
        }
    }

    #[test]
    fn new_handle_resyncs_a_renamed_head_before_lost_ack_retry() {
        let Some(dir) = writable_fixture() else {
            return;
        };
        let root = body(&dir, b"payload");
        let mut original = journal(&dir);
        let initial = original.genesis().unwrap();
        let record = next(initial, root);
        original
            .append_observed(
                initial.expected(),
                &Anchor::default(),
                std::slice::from_ref(&record),
                |_| Ok(()),
                |point| {
                    if point == CommitPoint::HeadRenamed {
                        Err(io::Error::other("lost process before directory sync"))
                    } else {
                        Ok(())
                    }
                },
            )
            .unwrap_err();
        let mut reopened = journal(&dir);
        let receipt = reopened
            .append(
                initial.expected(),
                &Anchor::default(),
                std::slice::from_ref(&record),
                |_| panic!("retry guard"),
            )
            .unwrap();
        assert!(receipt.replayed);
        assert_eq!(reopened.records().unwrap(), vec![record]);
    }

    #[test]
    fn orphan_tail_is_ignored_then_preserved_byte_exact_and_read_only() {
        let Some(dir) = writable_fixture() else {
            return;
        };
        let root = body(&dir, b"payload");
        let mut store = journal(&dir);
        let genesis = store.genesis().unwrap();
        let first = next(genesis, root);
        let head = append_one(&mut store, genesis, &first);
        let path = store.segment_paths().unwrap()[0].1.clone();
        let committed_bytes = fs::read(&path).unwrap();
        let tail = b"\xff\xff\xff\xff torn frame with arbitrary bytes\0";
        OpenOptions::new()
            .append(true)
            .open(&path)
            .unwrap()
            .write_all(tail)
            .unwrap();
        assert_eq!(store.head().unwrap(), Some(head));
        assert_eq!(store.records().unwrap(), vec![first]);
        store.recover().unwrap();
        assert_eq!(fs::read(&path).unwrap(), committed_bytes);
        let retained: Vec<_> = fs::read_dir(store.cell_dir().join("orphans"))
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .collect();
        assert_eq!(retained.len(), 1);
        assert_eq!(fs::read(&retained[0]).unwrap(), tail);
        #[cfg(unix)]
        assert_eq!(fs::metadata(&retained[0]).unwrap().mode() & 0o222, 0);
        #[cfg(unix)]
        fs::set_permissions(&retained[0], fs::Permissions::from_mode(0o600)).unwrap();
        OpenOptions::new()
            .append(true)
            .open(&path)
            .unwrap()
            .write_all(tail)
            .unwrap();
        store.recover().unwrap();
        assert_eq!(fs::read(&path).unwrap(), committed_bytes);
        assert_eq!(fs::read(&retained[0]).unwrap(), tail);
        #[cfg(unix)]
        assert_eq!(fs::metadata(&retained[0]).unwrap().mode() & 0o222, 0);
        // A failed segment creation can leave an entirely empty file too.
        let empty = store.segments_dir().join("00000000000000000002.seg");
        File::create(&empty).unwrap();
        store.recover().unwrap();
        assert!(!empty.exists());
        assert_eq!(
            fs::read_dir(store.cell_dir().join("orphans"))
                .unwrap()
                .count(),
            2
        );
    }

    #[test]
    fn corruption_below_head_never_repairs_or_rewinds_committed_data() {
        let Some(dir) = writable_fixture() else {
            return;
        };
        let root = body(&dir, b"payload");
        let mut store = journal(&dir);
        let genesis = store.genesis().unwrap();
        let first = next(genesis, root);
        append_one(&mut store, genesis, &first);
        let head_bytes = fs::read(store.head_path()).unwrap();
        let path = store.segment_paths().unwrap()[0].1.clone();
        let mut bytes = fs::read(&path).unwrap();
        let index = encode_segment_header(&world()).unwrap().len() + 20;
        bytes[index] ^= 0x80;
        fs::write(&path, &bytes).unwrap();
        assert_eq!(code(store.records().unwrap_err()), Some(218));
        assert_eq!(code(store.recover().unwrap_err()), Some(218));
        assert_eq!(fs::read(store.head_path()).unwrap(), head_bytes);
        assert_eq!(fs::read(&path).unwrap(), bytes);
        assert!(store.is_quarantined());
        assert_eq!(
            fs::read_dir(store.cell_dir().join("orphans"))
                .unwrap()
                .count(),
            0
        );
    }

    #[test]
    fn committed_readers_never_open_entries_above_the_captured_head() {
        let Some(dir) = writable_fixture() else {
            return;
        };
        let root = body(&dir, b"payload");
        let mut store = journal(&dir);
        let genesis = store.genesis().unwrap();
        let first = next(genesis, root);
        let head = append_one(&mut store, genesis, &first);
        let future = store.segments_dir().join("00000000000000000002.seg");
        // Opening this as a segment would fail. It is outside the read prefix,
        // just as a future segment concurrently removed by recovery would be.
        fs::create_dir(&future).unwrap();
        assert_eq!(store.head().unwrap(), Some(head));
        assert_eq!(store.records().unwrap(), vec![first]);
        assert_eq!(code(store.recover().unwrap_err()), Some(218));
        assert_eq!(fs::read(store.head_path()).unwrap(), encode_head(&head));
        fs::remove_dir(&future).unwrap();
        store.recover().unwrap();
    }

    #[test]
    fn malformed_existing_head_cannot_be_genesis() {
        let Some(dir) = writable_fixture() else {
            return;
        };
        let mut store = journal(&dir);
        store.genesis().unwrap();
        fs::write(store.head_path(), b"damaged head").unwrap();
        assert_eq!(code(store.genesis().unwrap_err()), Some(218));
        assert_eq!(code(store.recover().unwrap_err()), Some(218));
        assert_eq!(fs::read(store.head_path()).unwrap(), b"damaged head");
    }

    #[test]
    fn guards_run_before_segment_mutation_and_cites_are_bounded_by_anchor() {
        let Some(dir) = writable_fixture() else {
            return;
        };
        let root = body(&dir, b"payload");
        let mut store = journal(&dir);
        let genesis = store.genesis().unwrap();
        let mut missing = next(genesis, Digest32([0x88; 32]));
        assert_eq!(
            code(
                store
                    .append(
                        genesis.expected(),
                        &Anchor::default(),
                        &[missing.clone()],
                        |_| Ok(())
                    )
                    .unwrap_err()
            ),
            Some(217)
        );
        missing.body = root;
        missing.kind = RecordKind::ClaimCommit;
        assert_eq!(
            code(
                store
                    .append(
                        genesis.expected(),
                        &Anchor::default(),
                        &[missing.clone()],
                        |_| Ok(())
                    )
                    .unwrap_err()
            ),
            Some(235)
        );
        missing.kind = RecordKind::HumanAct;
        assert_eq!(
            code(
                store
                    .append(genesis.expected(), &Anchor::default(), &[missing.clone()], |_| Ok(
                        ()
                    ))
                    .unwrap_err()
            ),
            Some(235)
        );
        let mut signed_human_act = next(genesis, root);
        signed_human_act.kind = RecordKind::HumanAct;
        signed_human_act.author = Some(fforest_core::ids::Principal::Human {
            person: fforest_core::ids::PersonId::new("syn-reviewer").unwrap(),
            role: fforest_core::ids::RoleId::new("forester").unwrap(),
        });
        assert_eq!(
            code(
                store
                    .append(
                        genesis.expected(),
                        &Anchor::default(),
                        &[signed_human_act],
                        |_| Ok(())
                    )
                    .unwrap_err()
            ),
            Some(247)
        );
        assert!(segment_bytes(&store).is_empty());
        let first = next(genesis, root);
        let head = append_one(&mut store, genesis, &first);
        let unchanged = segment_bytes(&store);
        let mut second = next(head, root);
        second.cites = vec![head.digest(), root];
        second.cites.sort();
        let historical = Anchor::new(vec![(CELL_EVID, 0, Digest32([0; 32]))]).unwrap();
        assert_eq!(
            code(
                store
                    .append(
                        head.expected(),
                        &historical,
                        std::slice::from_ref(&second),
                        |_| Ok(())
                    )
                    .unwrap_err()
            ),
            Some(217)
        );
        let current = Anchor::new(vec![(CELL_EVID, head.seq(), head.digest())]).unwrap();
        let guard_failure = store.append(
            head.expected(),
            &current,
            std::slice::from_ref(&second),
            |context| {
                assert_eq!(context.anchored_records.get(&head.digest()), Some(&first));
                Err(StoreError::refused(214, 6, "fixture superseded dependency"))
            },
        );
        assert_eq!(code(guard_failure.unwrap_err()), Some(214));
        assert_eq!(segment_bytes(&store), unchanged);
        store
            .append(head.expected(), &current, &[second], |_| Ok(()))
            .unwrap();
    }

    #[test]
    fn anchor_enumerates_registered_cells_and_checks_retained_history() {
        let Some(dir) = writable_fixture() else {
            return;
        };
        let root = body(&dir, b"payload");
        let mut evid = journal(&dir);
        let first = evid.genesis().unwrap();
        let record = next(first, root);
        let head = append_one(&mut evid, first, &record);
        let mut claims = CellJournal::open(&dir.0, CELL_CLAIM, world(), options()).unwrap();
        claims.genesis().unwrap();
        for cell in ["0", "9"] {
            let path = dir.0.join("ledger").join(cell);
            fs::create_dir(&path).unwrap();
            fs::write(path.join("head"), b"must not be opened").unwrap();
        }
        let anchor = evid.anchor().unwrap();
        assert_eq!(
            anchor.rows(),
            &[
                (CELL_EVID, 1, head.digest()),
                (CELL_CLAIM, 0, Digest32([0; 32]))
            ]
        );
        evid.validate_anchor(&anchor).unwrap();
        let ahead = Anchor::new(vec![(CELL_EVID, 2, head.digest())]).unwrap();
        assert_eq!(code(evid.validate_anchor(&ahead).unwrap_err()), Some(217));
        let wrong = Anchor::new(vec![(CELL_EVID, 1, Digest32([0; 32]))]).unwrap();
        assert_eq!(code(evid.validate_anchor(&wrong).unwrap_err()), Some(218));
    }

    #[test]
    fn rollover_occurs_at_the_next_batch_boundary_and_never_splits_a_batch() {
        assert_eq!(SEGMENT_ROLLOVER_BYTES, 67_108_864);
        let Some(dir) = writable_fixture() else {
            return;
        };
        let root = body(&dir, b"payload");
        let mut store = journal(&dir);
        let genesis = store.genesis().unwrap();
        let first = next(genesis, root);
        let second = next(after(&first), root);
        store.rollover_bytes = (encode_segment_header(&world()).unwrap().len()
            + encode_frame(&first).unwrap().len()
            + 1) as u64;
        let head = store
            .append(
                genesis.expected(),
                &Anchor::default(),
                &[first.clone(), second.clone()],
                |_| Ok(()),
            )
            .unwrap()
            .head;
        assert_eq!(segment_bytes(&store).len(), 1);
        let third = next(head, root);
        append_one(&mut store, head, &third);
        assert_eq!(
            segment_bytes(&store)
                .iter()
                .map(|(seq, _)| *seq)
                .collect::<Vec<_>>(),
            vec![1, 3]
        );
        assert_eq!(store.records().unwrap(), vec![first, second, third]);
    }

    #[test]
    fn cas_budget_and_corrupt_paths_keep_their_distinct_failures() {
        let Some(dir) = writable_fixture() else {
            return;
        };
        let root = body(&dir, b"payload longer than one byte");
        let mut store = journal(&dir);
        let genesis = store.genesis().unwrap();
        let record = next(genesis, root);
        store.options.max_cas_payload_len = 1;
        let error = store
            .append(
                genesis.expected(),
                &Anchor::default(),
                std::slice::from_ref(&record),
                |_| Ok(()),
            )
            .unwrap_err();
        assert_eq!(error.code(), None);
        assert_eq!(error.exit_code(), 4);
        assert!(!store.is_quarantined());
        store.options.max_cas_payload_len = StoreOptions::default().max_cas_payload_len;
        let hex = root.to_hex();
        let root_path = dir.0.join("cas").join(&hex[..2]).join(&hex);
        fs::remove_file(&root_path).unwrap();
        fs::create_dir(&root_path).unwrap();
        assert_eq!(
            code(
                store
                    .append(
                        genesis.expected(),
                        &Anchor::default(),
                        &[record],
                        |_| Ok(())
                    )
                    .unwrap_err()
            ),
            Some(218)
        );
        assert!(segment_bytes(&store).is_empty());
        assert_eq!(store.head().unwrap(), Some(genesis));
    }

    #[test]
    fn cross_cell_record_dependencies_are_durable_and_recovery_detects_lost_cas() {
        let Some(dir) = writable_fixture() else {
            return;
        };
        let root_a = body(&dir, b"parent evidence");
        let root_b = body(&dir, b"derived evidence");
        let mut source = journal(&dir);
        let genesis_a = source.genesis().unwrap();
        let record_a = next(genesis_a, root_a);
        let head_a = append_one(&mut source, genesis_a, &record_a);
        let anchor = Anchor::new(vec![(CELL_EVID, head_a.seq(), head_a.digest())]).unwrap();
        let mut target = CellJournal::open(&dir.0, CELL_CLAIM, world(), options()).unwrap();
        let genesis_b = target.genesis().unwrap();
        let mut record_b = next(genesis_b, root_b);
        record_b.cites = vec![head_a.digest()];
        target
            .append(genesis_b.expected(), &anchor, &[record_b], |_| Ok(()))
            .unwrap();
        target.recover().unwrap();
        let retained = segment_bytes(&target);
        let hex = root_a.to_hex();
        fs::remove_file(dir.0.join("cas").join(&hex[..2]).join(&hex)).unwrap();
        assert_eq!(code(target.recover().unwrap_err()), Some(218));
        assert_eq!(segment_bytes(&target), retained);
    }

    #[test]
    fn cas_child_mounts_cannot_bypass_recorded_storage_admission() {
        let Some(dir) = writable_fixture() else {
            return;
        };
        let root = body(&dir, b"body stored beneath a separately mounted CAS path");
        let cas = CasStore::open(&dir.0).unwrap();
        let leaf = cas
            .reachable(root, 1024)
            .unwrap()
            .into_iter()
            .find(|id| *id != root)
            .unwrap();
        let root_path = cas.object_path(root);
        let leaf_path = cas.object_path(leaf);
        let mut setup = journal(&dir);
        let initial = setup.genesis().unwrap();
        let record = next(initial, root);
        let cas_dir = setup.base().join("cas");
        let cases = [
            (cas_dir.clone(), "tmpfs", "rw"),
            (root_path.parent().unwrap().to_owned(), "nfs", "rw"),
            (root_path, "tmpfs", "rw"),
            (leaf_path.parent().unwrap().to_owned(), HOST_FS, "ro"),
            (leaf_path, "nfs", "rw"),
        ];
        for (path, kind, options) in cases {
            let mut store = journal(&dir);
            let mount = path
                .to_str()
                .unwrap()
                .replace('\\', "\\134")
                .replace(' ', "\\040");
            store.cas_mountinfo = Some(format!(
                "1 0 1:1 / / rw - {HOST_FS} disk rw\n2 1 1:2 / {mount} {options} - {kind} child {options}\n"
            ));
            assert_eq!(code(store.check_write_admission().unwrap_err()), Some(245));
            let error = store
                .append(
                    initial.expected(),
                    &Anchor::default(),
                    std::slice::from_ref(&record),
                    |_| Ok(()),
                )
                .unwrap_err();
            assert_eq!(code(error), Some(245), "{path:?} {kind} {options}");
            assert_eq!(store.head().unwrap(), Some(initial));
            assert!(segment_bytes(&store).is_empty());
        }
        let committed = append_one(&mut setup, initial, &record);
        let retained = segment_bytes(&setup);
        let mut staging = journal(&dir);
        let unused = cas_dir.join("unreferenced-shard");
        let mount = unused
            .to_str()
            .unwrap()
            .replace('\\', "\\134")
            .replace(' ', "\\040");
        staging.cas_mountinfo = Some(format!(
            "1 0 1:1 / / rw - {HOST_FS} disk rw\n2 1 1:2 / {mount} rw - tmpfs tmpfs rw\n"
        ));
        assert_eq!(
            code(staging.check_write_admission().unwrap_err()),
            Some(245)
        );
        assert!(!unused.exists());
        let mut changed_mount = journal(&dir);
        let mount = cas_dir
            .to_str()
            .unwrap()
            .replace('\\', "\\134")
            .replace(' ', "\\040");
        changed_mount.cas_mountinfo = Some(format!(
            "1 0 1:1 / / rw - {HOST_FS} disk rw\n2 1 1:2 / {mount} rw - tmpfs tmpfs rw\n"
        ));
        assert_eq!(
            code(
                changed_mount
                    .append(
                        initial.expected(),
                        &Anchor::default(),
                        &[record],
                        |_| Ok(())
                    )
                    .unwrap_err()
            ),
            Some(245)
        );
        assert_eq!(code(changed_mount.recover().unwrap_err()), Some(245));
        assert_eq!(changed_mount.head().unwrap(), Some(committed));
        assert_eq!(segment_bytes(&changed_mount), retained);
    }
}
