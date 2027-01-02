//! Durable local FMT-CAS-1 storage (BD-061).
//!
//! Framing lives in S0 fforest-core. This S1 store owns synchronous filesystem
//! work, but no runtime, clocks, RNG or background tasks. A successful put has
//! synchronized every object and directory entry, publishing the root last.
//! Opening and reading a store never create or repair files. Ledger admission
//! and retention policy remain the caller's responsibility.

use fforest_core::cas::{self, Builder, CasError, CasObject, VerifyError};
use fforest_core::ids::Digest32;
use std::collections::BTreeSet;
use std::fmt;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

#[derive(Debug)]
pub enum StoreError {
    Integrity(CasError),
    Missing(Digest32),
    ObjectTooLarge {
        digest: Digest32,
        len: u64,
        limit: usize,
    },
    UnsafePath(PathBuf),
    PayloadLimit {
        len: u64,
        limit: u64,
    },
    Input(io::Error),
    Io {
        operation: &'static str,
        path: PathBuf,
        source: io::Error,
    },
    Unwritable,
}
impl StoreError {
    /// Only catalogue refusals have a code. An input/I/O error or a caller's
    /// memory budget must not be mislabeled as persisted corruption.
    pub const fn code(&self) -> Option<u16> {
        match self {
            Self::Integrity(_)
            | Self::Missing(_)
            | Self::ObjectTooLarge { .. }
            | Self::UnsafePath(_) => Some(218),
            Self::Unwritable => Some(245),
            Self::PayloadLimit { .. } | Self::Input(_) | Self::Io { .. } => None,
        }
    }
    pub const fn exit_code(&self) -> u8 {
        match self {
            Self::Integrity(_)
            | Self::Missing(_)
            | Self::ObjectTooLarge { .. }
            | Self::UnsafePath(_) => 8,
            Self::PayloadLimit { .. } => 4,
            Self::Input(_) | Self::Io { .. } | Self::Unwritable => 5,
        }
    }
    pub const fn is_missing(&self) -> bool {
        matches!(self, Self::Missing(_))
    }
    pub fn to_refusal(
        &self,
        where_: impl Into<String>,
    ) -> Result<Option<fforest_core::refusal::Refusal>, fforest_core::refusal::RefusalError> {
        self.code()
            .map(|code| {
                fforest_core::refusal::Refusal::at(fforest_core::refusal::RefusalCode(code), where_)
            })
            .transpose()
    }
}
impl fmt::Display for StoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Integrity(e) => e.fmt(f),
            Self::Missing(id) => write!(f, "FFOREST-REF-218: missing CAS object {id}"),
            Self::ObjectTooLarge { digest, len, limit } => write!(f, "FFOREST-REF-218: CAS object {digest} has {len} bytes; maximum is {limit}"),
            Self::UnsafePath(path) => write!(f, "FFOREST-REF-218: CAS path is not a regular file or directory: {}", path.display()),
            Self::PayloadLimit { len, limit } => write!(f, "CAS payload {len} exceeds caller budget {limit}"),
            Self::Input(e) => write!(f, "cannot read CAS input: {e}"),
            Self::Io { operation, path, source } => write!(f, "CAS {operation} {}: {source}", path.display()),
            Self::Unwritable => f.write_str("FFOREST-REF-245: this CAS handle is unwritable after an uncertain filesystem operation"),
        }
    }
}
impl std::error::Error for StoreError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Integrity(e) => Some(e),
            Self::Input(e) | Self::Io { source: e, .. } => Some(e),
            _ => None,
        }
    }
}
impl From<CasError> for StoreError {
    fn from(value: CasError) -> Self {
        Self::Integrity(value)
    }
}
fn io_error(operation: &'static str, path: &Path, source: io::Error) -> StoreError {
    StoreError::Io {
        operation,
        path: path.to_owned(),
        source,
    }
}
fn map_verify(error: VerifyError<StoreError>) -> StoreError {
    match error {
        VerifyError::Integrity(e) => StoreError::Integrity(e),
        VerifyError::Load(e) => e,
        VerifyError::PayloadLimit { len, limit } => StoreError::PayloadLimit { len, limit },
    }
}

/// Local backend rooted at base/cas. Constructing it is read-only, including
/// for a nonexistent base. The append owner must supply its own admitted base.
#[derive(Debug)]
pub struct CasStore {
    base: PathBuf,
    directory: PathBuf,
    next_temp: u64,
    unwritable: AtomicBool,
    #[cfg(test)]
    fail_sync_after: std::cell::Cell<Option<usize>>,
}
impl CasStore {
    pub fn open(base: impl AsRef<Path>) -> Result<Self, StoreError> {
        let supplied = base.as_ref();
        let absolute = if supplied.is_absolute() {
            supplied.to_owned()
        } else {
            std::env::current_dir()
                .map_err(|e| io_error("resolve base", supplied, e))?
                .join(supplied)
        };
        let base = match fs::canonicalize(&absolute) {
            Ok(path) => {
                if !path.is_dir() {
                    return Err(StoreError::UnsafePath(path));
                }
                path
            }
            Err(e) if e.kind() == io::ErrorKind::NotFound => absolute,
            Err(e) => return Err(io_error("open base", supplied, e)),
        };
        Ok(Self {
            directory: base.join("cas"),
            base,
            next_temp: 0,
            unwritable: AtomicBool::new(false),
            #[cfg(test)]
            fail_sync_after: std::cell::Cell::new(None),
        })
    }
    pub fn base(&self) -> &Path {
        &self.base
    }
    pub fn directory(&self) -> &Path {
        &self.directory
    }
    pub fn object_path(&self, digest: Digest32) -> PathBuf {
        let hex = digest.to_string();
        self.directory.join(&hex[..2]).join(hex)
    }
    /// Whether this handle has avoided local I/O quarantine. This is not a
    /// storage-admission proof or a prediction of filesystem permissions.
    pub fn is_writable(&self) -> bool {
        !self.unwritable.load(Ordering::Relaxed)
    }

    /// Existence only: callers must verify before relying on an object.
    pub fn contains(&self, digest: Digest32) -> Result<bool, StoreError> {
        let path = self.object_path(digest);
        if !self.check_parent(&path)? {
            return Ok(false);
        }
        match fs::symlink_metadata(&path) {
            Ok(metadata) if metadata.file_type().is_file() => Ok(true),
            Ok(_) => Err(StoreError::UnsafePath(path)),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(false),
            Err(e) => Err(io_error("inspect object", &path, e)),
        }
    }

    pub fn verify(&self, root: Digest32, max_payload_len: u64) -> Result<CasObject, StoreError> {
        self.verify_tree(root, max_payload_len)
            .map(|tree| tree.object)
    }
    /// Inspect the complete verified closure without creating files, acquiring
    /// a writer lock, or syncing storage. This also works on read-only backups.
    /// A successful result establishes byte integrity, not durable publication
    /// or authority to use the object.
    pub fn verify_tree(
        &self,
        root: Digest32,
        max_payload_len: u64,
    ) -> Result<cas::VerifiedTree, StoreError> {
        cas::verify_tree(root, max_payload_len, |id, max| self.read_object(id, max))
            .map_err(map_verify)
    }
    /// Re-establish durability before a ledger commit or recovery acknowledgement.
    /// Surviving bytes alone do not prove that a previous writer synced their
    /// directory entries. This verifies first, then syncs descendants and root;
    /// it creates and repairs nothing. A failed filesystem operation quarantines
    /// this handle for subsequent writes and durability acknowledgements.
    pub fn ensure_durable(
        &self,
        root: Digest32,
        max_payload_len: u64,
    ) -> Result<CasObject, StoreError> {
        let object = self.push_tree(root, max_payload_len)?;
        self.flush()?;
        Ok(object)
    }
    /// The first half of [`Self::ensure_durable`], for a caller with many roots: verify one tree and push its objects.
    /// Nothing is durable, and nothing may be acknowledged, before [`Self::flush`] returns.
    pub(crate) fn push_tree(
        &self,
        root: Digest32,
        max_payload_len: u64,
    ) -> Result<CasObject, StoreError> {
        self.quarantining(|| {
            let tree = cas::verify_tree(root, max_payload_len, |id, max| self.read_object(id, max))
                .map_err(map_verify)?;
            self.push_objects(&tree.objects)?;
            Ok(tree.object)
        })
    }
    /// Make everything pushed so far durable.
    pub(crate) fn flush(&self) -> Result<(), StoreError> {
        self.quarantining(|| {
            sync_directory(&self.directory)?;
            sync_directory(&self.base)
        })
    }
    fn quarantining<T>(
        &self,
        operation: impl FnOnce() -> Result<T, StoreError>,
    ) -> Result<T, StoreError> {
        if !self.is_writable() {
            return Err(StoreError::Unwritable);
        }
        let result = operation();
        if matches!(result, Err(StoreError::Io { .. })) {
            self.unwritable.store(true, Ordering::Relaxed);
        }
        result
    }
    /// The bytes stay private until every referenced object has verified.
    pub fn get(&self, root: Digest32, max_payload_len: u64) -> Result<Vec<u8>, StoreError> {
        cas::read_tree(root, max_payload_len, |id, max| self.read_object(id, max))
            .map(|(_, bytes)| bytes)
            .map_err(map_verify)
    }
    /// Verify the whole tree and collect just the requested byte window.
    pub fn get_range(
        &self,
        root: Digest32,
        max_payload_len: u64,
        offset: u64,
        length: usize,
    ) -> Result<(CasObject, Vec<u8>), StoreError> {
        cas::read_tree_range(root, max_payload_len, offset, length, |id, max| {
            self.read_object(id, max)
        })
        .map(|(tree, bytes)| (tree.object, bytes))
        .map_err(map_verify)
    }
    /// Enumerate the complete verified retention closure, including the root.
    /// This does not delete unreferenced objects or decide ledger pin policy.
    pub fn reachable(
        &self,
        root: Digest32,
        max_payload_len: u64,
    ) -> Result<BTreeSet<Digest32>, StoreError> {
        self.verify_tree(root, max_payload_len)
            .map(|tree| tree.objects)
    }

    pub fn put_bytes(&mut self, bytes: &[u8]) -> Result<CasObject, StoreError> {
        self.put(bytes)
    }

    /// Stream input using one chunk buffer. The writer lock serializes store
    /// publishers; readers need no lock because a root appears only at commit.
    /// Staged leaves remain temporary until the final root is known, so an
    /// idempotent put cannot silently restore a damaged existing tree.
    pub fn put(&mut self, reader: impl Read) -> Result<CasObject, StoreError> {
        if !self.is_writable() {
            return Err(StoreError::Unwritable);
        }
        let result = self.put_inner(reader);
        if matches!(result, Err(StoreError::Io { .. })) {
            self.unwritable.store(true, Ordering::Relaxed);
        }
        result
    }

    fn put_inner(&mut self, mut reader: impl Read) -> Result<CasObject, StoreError> {
        ensure_directory(&self.directory)?;
        let lock_path = self.directory.join(".writer.lock");
        let lock = create_lock(&lock_path)?;
        lock.lock()
            .map_err(|e| io_error("lock writer", &lock_path, e))?;
        // Closing this independent file descriptor releases the lock on every
        // return path, including failed source reads and integrity refusals.
        let _writer_lock = lock;
        let mut buffer = vec![0u8; cas::CHUNK_SIZE];
        let mut builder = Builder::new();
        let mut seen = BTreeSet::new();
        let mut staged = Vec::new();
        loop {
            let mut used = 0;
            while used < buffer.len() {
                match reader.read(&mut buffer[used..]) {
                    Ok(0) => break,
                    Ok(count) => used += count,
                    Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
                    Err(e) => return Err(StoreError::Input(e)),
                }
            }
            if used == 0 {
                break;
            }
            let bytes = &buffer[..used];
            let id = builder.push_leaf(bytes)?;
            if seen.insert(id) {
                if self.contains(id)? {
                    let existing = self.read_object(id, bytes.len())?;
                    cas::verify_leaf(id, &existing)?;
                    if existing != bytes {
                        return Err(CasError::Node("address contains different leaf bytes").into());
                    }
                } else {
                    staged.push(self.stage(id, bytes, ObjectKind::Leaf)?);
                }
            }
            if used < buffer.len() {
                break;
            }
        }
        let plan = builder.finish()?;
        if self.contains(plan.object.root)? {
            let tree = cas::verify_tree(plan.object.root, plan.object.len, |id, max| {
                self.read_object(id, max)
            })
            .map_err(map_verify)?;
            let previous = tree.object;
            if previous != plan.object {
                return Err(CasError::Node("existing root has different content").into());
            }
            self.push_objects(&tree.objects)?;
            self.flush()?;
            return Ok(previous);
        }
        for object in &mut staged {
            self.publish(object)?;
        }
        // Builder's node order is children before parents, with root last.
        for (index, node) in plan.nodes.iter().enumerate() {
            if index + 1 == plan.nodes.len() {
                // Recheck all final descendants before exposing a new root.
                // The prospective root is still private at this point.
                let tree = cas::verify_tree(plan.object.root, plan.object.len, |id, max| {
                    if id == plan.object.root {
                        Ok(node.bytes.clone())
                    } else {
                        self.read_object(id, max)
                    }
                })
                .map_err(map_verify)?;
                // Reused content may have been left by an interrupted publisher. Make
                // its durability explicit before exposing a new referencing root.
                let mut descendants = tree.objects;
                descendants.remove(&plan.object.root);
                self.push_objects(&descendants)?;
                self.flush()?;
            }
            if self.contains(node.digest)? {
                let existing = self.read_object(node.digest, cas::MAX_NODE_SIZE)?;
                cas::verify_node(node.digest, &existing)?;
                if existing != node.bytes {
                    return Err(CasError::Node("address contains different node bytes").into());
                }
            } else {
                let mut object = self.stage(node.digest, &node.bytes, ObjectKind::Node)?;
                self.publish(&mut object)?;
            }
        }
        Ok(plan.object)
    }

    fn push_objects(&self, objects: &BTreeSet<Digest32>) -> Result<(), StoreError> {
        for id in objects {
            self.push_object(*id)?;
        }
        Ok(())
    }

    fn push_object(&self, id: Digest32) -> Result<(), StoreError> {
        let path = self.object_path(id);
        #[cfg(test)]
        if let Some(remaining) = self.fail_sync_after.get() {
            if remaining == 0 {
                return Err(io_error(
                    "injected durability sync",
                    &path,
                    io::Error::other("injected fsync failure"),
                ));
            }
            self.fail_sync_after.set(Some(remaining - 1));
        }
        push(&path, &self.directory).map_err(|e| io_error("sync existing object", &path, e))?;
        let shard = path.parent().expect("CAS shard");
        push(shard, &self.directory).map_err(|e| io_error("sync directory", shard, e))
    }

    fn stage(
        &mut self,
        id: Digest32,
        bytes: &[u8],
        kind: ObjectKind,
    ) -> Result<Staged, StoreError> {
        let final_path = self.object_path(id);
        let parent = final_path.parent().expect("CAS object has shard");
        ensure_directory(parent)?;
        loop {
            let sequence = self.next_temp;
            self.next_temp = sequence.checked_add(1).ok_or_else(|| {
                io_error(
                    "allocate temporary name",
                    parent,
                    io::Error::other("temporary name space exhausted"),
                )
            })?;
            let path = parent.join(format!(".tmp.{id}.{sequence}"));
            let mut options = OpenOptions::new();
            options.write(true).create_new(true);
            private_file(&mut options);
            let mut file = match options.open(&path) {
                Ok(file) => file,
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(e) => return Err(io_error("create temporary object", &path, e)),
            };
            let staged = Staged {
                path: Some(path.clone()),
                final_path,
                id,
                kind,
            };
            file.write_all(bytes)
                .map_err(|e| io_error("write temporary object", &path, e))?;
            file.sync_all()
                .map_err(|e| io_error("sync temporary object", &path, e))?;
            return Ok(staged);
        }
    }

    fn publish(&self, object: &mut Staged) -> Result<(), StoreError> {
        let temporary = object.path.as_ref().expect("unpublished object");
        let limit = match object.kind {
            ObjectKind::Leaf => cas::CHUNK_SIZE,
            ObjectKind::Node => cas::MAX_NODE_SIZE,
        };
        let bytes = read_regular(temporary, object.id, limit)?;
        match object.kind {
            ObjectKind::Leaf => cas::verify_leaf(object.id, &bytes)?,
            ObjectKind::Node => {
                cas::verify_node(object.id, &bytes)?;
            }
        }
        if self.contains(object.id)? {
            let existing = self.read_object(object.id, limit)?;
            if existing != bytes {
                return Err(CasError::Node("refusing to replace existing CAS content").into());
            }
            return Ok(());
        }
        fs::rename(temporary, &object.final_path)
            .map_err(|e| io_error("publish object", &object.final_path, e))?;
        object.path = None;
        sync_directory(object.final_path.parent().expect("CAS shard"))?;
        Ok(())
    }

    fn check_parent(&self, path: &Path) -> Result<bool, StoreError> {
        // Reject symlinks and non-directories instead of following a shard
        // outside the admitted base. Open descriptors are checked again below.
        for parent in [
            &self.base,
            &self.directory,
            path.parent().expect("CAS shard"),
        ] {
            match fs::symlink_metadata(parent) {
                Ok(metadata) if metadata.file_type().is_dir() => {}
                Ok(_) => return Err(StoreError::UnsafePath(parent.to_owned())),
                Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(false),
                Err(e) => return Err(io_error("inspect directory", parent, e)),
            }
        }
        Ok(true)
    }

    fn read_object(&self, id: Digest32, max: usize) -> Result<Vec<u8>, StoreError> {
        let path = self.object_path(id);
        if !self.check_parent(&path)? {
            return Err(StoreError::Missing(id));
        }
        read_regular(&path, id, max)
    }
}

#[derive(Clone, Copy)]
enum ObjectKind {
    Leaf,
    Node,
}

struct Staged {
    path: Option<PathBuf>,
    final_path: PathBuf,
    id: Digest32,
    kind: ObjectKind,
}
impl Drop for Staged {
    fn drop(&mut self) {
        if let Some(path) = &self.path {
            let _ = fs::remove_file(path);
        }
    }
}

fn read_regular(path: &Path, digest: Digest32, max: usize) -> Result<Vec<u8>, StoreError> {
    let metadata = match fs::symlink_metadata(path) {
        Ok(metadata) => metadata,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Err(StoreError::Missing(digest)),
        Err(e) => return Err(io_error("inspect object", path, e)),
    };
    if !metadata.file_type().is_file() {
        return Err(StoreError::UnsafePath(path.to_owned()));
    }
    if metadata.len() > max as u64 {
        return Err(StoreError::ObjectTooLarge {
            digest,
            len: metadata.len(),
            limit: max,
        });
    }
    let file = File::open(path).map_err(|e| io_error("read object", path, e))?;
    let opened = file
        .metadata()
        .map_err(|e| io_error("inspect opened object", path, e))?;
    if !opened.file_type().is_file() {
        return Err(StoreError::UnsafePath(path.to_owned()));
    }
    if opened.len() > max as u64 {
        return Err(StoreError::ObjectTooLarge {
            digest,
            len: opened.len(),
            limit: max,
        });
    }
    let mut bytes = Vec::new();
    file.take(max as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| io_error("read object", path, e))?;
    if bytes.len() > max {
        return Err(StoreError::ObjectTooLarge {
            digest,
            len: bytes.len() as u64,
            limit: max,
        });
    }
    Ok(bytes)
}

fn ensure_directory(path: &Path) -> Result<(), StoreError> {
    match fs::symlink_metadata(path) {
        Ok(metadata) if metadata.file_type().is_dir() => return Ok(()),
        Ok(_) => return Err(StoreError::UnsafePath(path.to_owned())),
        Err(e) if e.kind() == io::ErrorKind::NotFound => {}
        Err(e) => return Err(io_error("inspect directory", path, e)),
    }
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    ensure_directory(parent)?;
    let mut builder = fs::DirBuilder::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        builder.mode(0o700);
    }
    match builder.create(path) {
        Ok(()) => {
            sync_directory(path)?;
            sync_directory(parent)
        }
        Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {
            let metadata =
                fs::symlink_metadata(path).map_err(|e| io_error("inspect directory", path, e))?;
            if metadata.file_type().is_dir() {
                Ok(())
            } else {
                Err(StoreError::UnsafePath(path.to_owned()))
            }
        }
        Err(e) => Err(io_error("create directory", path, e)),
    }
}
/// Start making `path` durable; a sync of `flushed` must follow. Linux finishes here, where fsync also flushes the
/// drive and costs little when nothing changed. On macOS every full sync flushes the drive, in milliseconds, so the
/// one on `flushed` serves for all its volume; only a path on another volume gets its own.
fn push(path: &Path, flushed: &Path) -> io::Result<()> {
    let file = File::open(path)?;
    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    {
        use std::os::unix::fs::MetadataExt;
        if file.metadata()?.dev() == fs::metadata(flushed)?.dev() {
            return crate::ledger::apfs::push(&file);
        }
    }
    #[cfg(not(all(target_os = "macos", target_arch = "aarch64")))]
    let _ = flushed;
    file.sync_all()
}
fn sync_directory(path: &Path) -> Result<(), StoreError> {
    File::open(path)
        .and_then(|dir| dir.sync_all())
        .map_err(|e| io_error("sync directory", path, e))
}
fn private_file(options: &mut OpenOptions) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
}
fn create_lock(path: &Path) -> Result<File, StoreError> {
    let mut options = OpenOptions::new();
    options.read(true).write(true).create_new(true);
    private_file(&mut options);
    match options.open(path) {
        Ok(file) => {
            file.sync_all()
                .map_err(|e| io_error("sync writer lock", path, e))?;
            sync_directory(path.parent().expect("CAS lock parent"))?;
            Ok(file)
        }
        Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {
            let metadata =
                fs::symlink_metadata(path).map_err(|e| io_error("inspect writer lock", path, e))?;
            if !metadata.file_type().is_file() {
                return Err(StoreError::UnsafePath(path.to_owned()));
            }
            OpenOptions::new()
                .read(true)
                .write(true)
                .open(path)
                .map_err(|e| io_error("open writer lock", path, e))
        }
        Err(e) => Err(io_error("create writer lock", path, e)),
    }
}

#[cfg(test)]
#[path = "cas/tests.rs"]
mod tests;
