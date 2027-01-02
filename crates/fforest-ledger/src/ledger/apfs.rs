//! What macOS reports about the filesystem under a ledger path (BD-062; FF-NIX-00, feature `fs`).
//!
//! macOS has no `/proc/self/mountinfo`, and a mount table could not be matched by path prefix anyway: firmlinks place
//! `/Users` on the Data volume while the longest mount prefix is the sealed, read-only `/`. So each path is asked
//! directly with `statfs` and `statvfs`, which answer for the volume that really holds it.
//!
//! On Apple targets `File::sync_all` is `fcntl(F_FULLFSYNC)`, for files and directories alike: it hands the data to
//! the drive and then flushes the drive's whole cache. [`push`] is its first half alone.

use super::store::StoreError;
use nix::errno::Errno;
use nix::sys::statfs::statfs;
use nix::sys::statvfs::{FsFlags, statvfs};
use nix::unistd::fsync;
use std::fs::{self, File};
use std::io;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

pub(super) const APFS: &str = "apfs";

/// The type of the filesystem holding `path`, or `read-only` for a read-only mount of any type. A path that does not
/// exist yet answers for its nearest existing ancestor, where it would be created. A dangling symlink has no answer.
pub(super) fn filesystem(path: &Path) -> Result<Option<String>, StoreError> {
    let mut at = path;
    loop {
        match statfs(at) {
            Ok(stat) => {
                let flags = statvfs(at)
                    .map_err(|e| StoreError::io("inspect filesystem admission", e.into()))?
                    .flags();
                return Ok(Some(if flags.contains(FsFlags::ST_RDONLY) {
                    "read-only".to_owned()
                } else {
                    stat.filesystem_type_name().to_owned()
                }));
            }
            Err(Errno::ENOENT) => {
                let absent = fs::symlink_metadata(at)
                    .is_err_and(|error| error.kind() == io::ErrorKind::NotFound);
                match at.parent() {
                    Some(parent) if absent && !parent.as_os_str().is_empty() => at = parent,
                    _ => return Ok(None),
                }
            }
            Err(error) => {
                return Err(StoreError::io("inspect filesystem admission", error.into()));
            }
        }
    }
}

/// Hand everything the system holds for `file` to its drive (`fsync`). The drive may still lose it, until a later
/// `sync_all` of any file on the same volume flushes the drive.
pub(crate) fn push(file: &File) -> io::Result<()> {
    loop {
        match fsync(file) {
            Err(Errno::EINTR) => {}
            result => return result.map_err(io::Error::from),
        }
    }
}

/// Whether every volume mounted at or below `cas` is writable APFS. A mount point is a directory whose device differs
/// from its parent's, so the walk reads directories only and never opens an object.
pub(super) fn mounts_admitted(cas: &Path) -> Result<bool, StoreError> {
    let inspect = |error| StoreError::io("inspect CAS staging admission", error);
    if filesystem(cas)?.as_deref() != Some(APFS) {
        return Ok(false);
    }
    let device = match fs::symlink_metadata(cas) {
        Ok(meta) => meta.dev(),
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(true),
        Err(error) => return Err(inspect(error)),
    };
    let mut pending: Vec<(PathBuf, u64)> = vec![(cas.to_owned(), device)];
    while let Some((directory, device)) = pending.pop() {
        for entry in fs::read_dir(&directory).map_err(inspect)? {
            let entry = entry.map_err(inspect)?;
            if !entry.file_type().map_err(inspect)?.is_dir() {
                continue;
            }
            let path = entry.path();
            let own = fs::symlink_metadata(&path).map_err(inspect)?.dev();
            if own != device && filesystem(&path)?.as_deref() != Some(APFS) {
                return Ok(false);
            }
            pending.push((path, own));
        }
    }
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_path_answers_for_the_volume_that_holds_it() {
        let here = std::env::current_dir().unwrap();
        let kind = filesystem(&here).unwrap();
        assert!(kind.is_some());
        // Not created yet: the answer is its nearest existing ancestor's.
        assert_eq!(filesystem(&here.join("no/such/path")).unwrap(), kind);
        // The system volume is APFS too, but sealed read-only; devfs is another type.
        assert_eq!(
            filesystem(Path::new("/")).unwrap().as_deref(),
            Some("read-only")
        );
        assert_eq!(
            filesystem(Path::new("/dev")).unwrap().as_deref(),
            Some("devfs")
        );
    }

    #[test]
    fn a_dangling_symlink_has_no_filesystem() {
        let dir = std::env::temp_dir().join(format!("fforest-apfs-link-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let link = dir.join("link");
        std::os::unix::fs::symlink(dir.join("gone"), &link).unwrap();
        assert_eq!(filesystem(&link).unwrap(), None);
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_foreign_volume_below_the_tree_is_found() {
        // `/` holds the devfs mount `/dev` and is itself read-only, so both answers refuse; a plain tree is admitted
        // exactly when the volume under it is writable APFS.
        assert!(!mounts_admitted(Path::new("/dev")).unwrap());
        let dir = std::env::temp_dir().join(format!("fforest-apfs-tree-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let apfs = filesystem(&dir).unwrap().as_deref() == Some(APFS);
        assert_eq!(mounts_admitted(&dir).unwrap(), apfs, "not created yet");
        fs::create_dir_all(dir.join("ab")).unwrap();
        fs::write(dir.join("ab/object"), b"x").unwrap();
        assert_eq!(mounts_admitted(&dir).unwrap(), apfs);
        fs::remove_dir_all(&dir).unwrap();
    }
}
