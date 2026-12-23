//! Digest-bound question and FMT-BOOTCHAIN-1 information set preimages.
use super::bootchain::{encode_info_set_file, info_set_digest};
use super::snapshot_import::ImportedSnapshot;
use fforest_core::canonical::{self, Canonical};
use fforest_core::ids::{Digest32, InputManifestDigest, QuestionId, Sha256};
use fforest_core::refusal::{REF_218, Refusal};
use fforest_verify::forecast::{Question, question_id};
use std::fs::{self, File};
use std::io::{ErrorKind, Write};
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};

fn bad() -> Refusal {
    Refusal::at(REF_218, "forecast.input.preimage").expect("218")
}

pub(super) fn read(base: &Path, dir: &str, id: Digest32) -> Result<Option<Vec<u8>>, Refusal> {
    let parent = base.join(dir);
    let path = parent.join(format!("{}.json", id.to_hex()));
    for (p, directory) in [(&parent, true), (&path, false)] {
        match fs::symlink_metadata(p) {
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
            Ok(m) if directory && m.is_dir() => (),
            Ok(m) if !directory && m.is_file() && m.len() <= 16 * 1024 * 1024 => (),
            _ => return Err(bad()),
        }
    }
    fs::read(path).map(Some).map_err(|_| bad())
}

/// Callers must establish journal membership before using a file for ID lookup.
pub(super) fn retained_question(base: &Path, id: QuestionId) -> Result<Option<Question>, Refusal> {
    let Some(bytes) = read(base, "questions", id.0)? else {
        return Ok(None);
    };
    let q = Question::from_p8(&bytes)?;
    if question_id(&q) != id {
        return Err(Refusal::at(REF_218, "forecast.question.digest").expect("218"));
    }
    Ok(Some(q))
}

/// A preview must reject the same conflicting bytes as publication. Absence
/// is fine for new inputs. Only an exact match permits skipping the write.
pub(super) fn already_retained(
    base: &Path,
    dir: &str,
    id: Digest32,
    bytes: &[u8],
) -> Result<bool, Refusal> {
    if bytes.len() > 16 * 1024 * 1024 {
        return Err(bad());
    }
    match read(base, dir, id)? {
        None => Ok(false),
        Some(old) if old == bytes => Ok(true),
        Some(_) => Err(bad()),
    }
}

/// Publish before append. An interrupted writer can leave an unreferenced
/// preimage, never a committed record depending on an unfinished file.
pub(super) fn retain(base: &Path, dir: &str, id: Digest32, bytes: &[u8]) -> Result<(), Refusal> {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    if already_retained(base, dir, id, bytes)? {
        return Ok(());
    }
    let parent = base.join(dir);
    fs::create_dir_all(&parent).map_err(|_| bad())?;
    if !fs::symlink_metadata(&parent).map_err(|_| bad())?.is_dir() {
        return Err(bad());
    }
    let dest = parent.join(format!("{}.json", id.to_hex()));
    // An abandoned temp file from a previous process with the same PID
    // must not prevent a retry, and it must never be reopened for writing.
    let (tmp, mut f) = loop {
        let tmp = parent.join(format!(
            ".{}-{}-{}",
            id.to_hex(),
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        match File::create_new(&tmp) {
            Ok(file) => break (tmp, file),
            Err(e) if e.kind() == ErrorKind::AlreadyExists => continue,
            Err(_) => return Err(bad()),
        }
    };
    let result = (|| {
        f.write_all(bytes)
            .and_then(|_| f.sync_all())
            .map_err(|_| bad())?;
        match fs::hard_link(&tmp, &dest) {
            Ok(()) => (),
            Err(e)
                if e.kind() == ErrorKind::AlreadyExists
                    && read(base, dir, id)?.as_deref() == Some(bytes) => {}
            Err(_) => return Err(bad()),
        }
        #[cfg(unix)]
        for p in [parent.as_path(), base] {
            File::open(p)
                .and_then(|f| f.sync_all())
                .map_err(|_| bad())?;
        }
        Ok(())
    })();
    let cleanup = fs::remove_file(tmp).map_err(|_| bad());
    result.and(cleanup)
}

/// Save a sorted, unique SHA-256 roster for a subsequent registration.
pub fn retain_info_set(base: &Path, shas: &[Sha256]) -> Result<InputManifestDigest, Refusal> {
    let digest = info_set_digest(shas)?;
    retain(base, "info", digest, &encode_info_set_file(shas)?)?;
    Ok(InputManifestDigest(digest))
}

pub(super) fn members(
    base: &Path,
    id: InputManifestDigest,
) -> Result<Option<Vec<Sha256>>, Refusal> {
    let Some(bytes) = read(base, "info", id.0)? else {
        // Even an empty evidence set must be explicitly retained under info/<hex>.json
        // rather than implicitly trusted when absent from the store.
        return Ok(None);
    };
    let v = canonical::decode(&bytes).map_err(|_| bad())?;
    let ids = Vec::<Sha256>::from_value(&v).map_err(|_| bad())?;
    if encode_info_set_file(&ids)? != bytes || info_set_digest(&ids)? != id.0 {
        return Err(bad());
    }
    Ok(Some(ids))
}

/// A later import of identical bytes cannot change the original vintage.
pub(super) fn resolve<'a>(
    base: &Path,
    id: InputManifestDigest,
    imports: &'a [ImportedSnapshot],
    before: u64,
) -> Result<Option<Vec<&'a ImportedSnapshot>>, Refusal> {
    let Some(shas) = members(base, id)? else {
        return Ok(None);
    };
    let mut found = Vec::with_capacity(shas.len());
    for sha in shas {
        let mut hits = imports
            .iter()
            .filter(|imp| imp.record.seq < before && imp.snapshot.sha256() == sha);
        let Some(imp) = hits.next() else {
            return Ok(None);
        };
        if hits.next().is_some() {
            return Ok(None);
        }
        found.push(imp);
    }
    Ok(Some(found))
}
