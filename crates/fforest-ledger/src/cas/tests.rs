use super::*;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_DIR: AtomicU64 = AtomicU64::new(0);

struct TestDir(PathBuf);
impl TestDir {
    fn new() -> Self {
        let parent = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/cas-tests");
        fs::create_dir_all(&parent).unwrap();
        let parent = fs::canonicalize(parent).unwrap();
        loop {
            let path = parent.join(format!("case-{}", NEXT_DIR.fetch_add(1, Ordering::Relaxed)));
            match fs::create_dir(&path) {
                Ok(()) => return Self(path),
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {}
                Err(e) => panic!("create CAS test directory: {e}"),
            }
        }
    }
    fn store(&self) -> CasStore {
        CasStore::open(&self.0).unwrap()
    }
}
impl Drop for TestDir {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

struct ZeroReader {
    remaining: u64,
    maximum_read: usize,
}
impl Read for ZeroReader {
    fn read(&mut self, bytes: &mut [u8]) -> io::Result<usize> {
        let count = bytes
            .len()
            .min(self.maximum_read)
            .min(self.remaining as usize);
        bytes[..count].fill(0);
        self.remaining -= count as u64;
        Ok(count)
    }
}

fn entries(path: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    if let Ok(items) = fs::read_dir(path) {
        for item in items {
            let item = item.unwrap();
            out.push(item.path());
            if item.file_type().unwrap().is_dir() {
                out.extend(entries(&item.path()));
            }
        }
    }
    out.sort();
    out
}

#[test]
fn opening_a_missing_store_does_not_create_any_path() {
    let directory = TestDir::new();
    let missing = directory.0.join("not-created");
    let store = CasStore::open(&missing).unwrap();
    let root = cas::root(b"").unwrap();
    assert!(!store.contains(root).unwrap());
    assert!(matches!(store.verify(root, 0), Err(StoreError::Missing(_))));
    assert!(!missing.exists());
    assert!(entries(&directory.0).is_empty());
}

#[test]
fn read_only_tree_inspection_returns_the_complete_closure_without_sync() {
    let directory = TestDir::new();
    let mut writer = directory.store();
    let object = writer.put_bytes(b"retained evidence").unwrap();
    let reader = directory.store();
    reader.fail_sync_after.set(Some(0));
    let before = entries(&directory.0);
    let tree = reader.verify_tree(object.root, 1024).unwrap();
    assert_eq!(tree.object, object);
    assert_eq!(tree.objects.len(), 2);
    assert!(tree.objects.contains(&object.root));
    assert!(tree.objects.contains(&object.chunks[0]));
    assert_eq!(reader.fail_sync_after.get(), Some(0));
    assert!(reader.is_writable());
    assert_eq!(entries(&directory.0), before);
}

#[test]
fn put_get_reopen_and_reachability_preserve_bytes_and_address_layout() {
    let directory = TestDir::new();
    let mut store = directory.store();
    let payload = b"durable payload";
    let object = store.put_bytes(payload).unwrap();
    assert_eq!(object.root, cas::root(payload).unwrap());
    assert_eq!(object.len, payload.len() as u64);
    let hex = object.root.to_string();
    assert_eq!(
        store.object_path(object.root),
        directory.0.join("cas").join(&hex[..2]).join(&hex)
    );
    assert!(
        hex.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    );
    drop(store);
    let store = directory.store();
    assert_eq!(store.get(object.root, 1024).unwrap(), payload);
    assert_eq!(store.verify(object.root, 1024).unwrap(), object);
    assert_eq!(
        store.reachable(object.root, 1024).unwrap(),
        BTreeSet::from([object.root, object.chunks[0]])
    );
    assert!(entries(&directory.0).iter().all(|p| {
        !p.file_name()
            .unwrap()
            .to_string_lossy()
            .starts_with(".tmp.")
    }));
}

#[test]
fn empty_object_is_a_persisted_nine_byte_root() {
    let directory = TestDir::new();
    let mut store = directory.store();
    let object = store.put_bytes(b"").unwrap();
    assert_eq!(
        fs::read(store.object_path(object.root)).unwrap(),
        vec![0; 9]
    );
    assert!(object.chunks.is_empty());
    assert_eq!(store.get(object.root, 0).unwrap(), b"");
    assert_eq!(
        store.reachable(object.root, 0).unwrap(),
        BTreeSet::from([object.root])
    );
}

#[test]
fn stream_boundaries_do_not_change_chunking_or_golden_roots() {
    let directory = TestDir::new();
    let mut store = directory.store();
    for (size, expected) in [
        (
            1,
            "a6f97302a5c93efe4df75f1988b951537022c17b3cd8b7685023f53e5467570b",
        ),
        (
            cas::CHUNK_SIZE as u64,
            "b54eedea1b9f54ac167f710017b0f12c6704fe928e491753bfd76293867fd097",
        ),
        (
            cas::CHUNK_SIZE as u64 + 1,
            "0f4eb5848b4648240006754cc9203d52abf4df3c95a0c54e46affa5a2759fc5b",
        ),
    ] {
        let object = store
            .put(ZeroReader {
                remaining: size,
                maximum_read: 997,
            })
            .unwrap();
        assert_eq!(object.root.to_string(), expected);
        assert_eq!(store.verify(object.root, size).unwrap(), object);
        let payload = store.get(object.root, size).unwrap();
        assert_eq!(payload.len() as u64, size);
        assert!(payload.iter().all(|byte| *byte == 0));
    }
}

#[test]
fn hundred_mib_is_streamed_with_deduplicated_leaves_and_two_level_root() {
    let directory = TestDir::new();
    let mut store = directory.store();
    let len = 100 * 1024 * 1024;
    let object = store
        .put(ZeroReader {
            remaining: len,
            maximum_read: cas::CHUNK_SIZE,
        })
        .unwrap();
    assert_eq!(
        object.root.to_string(),
        "d37aa69ac31ed3512003c7b9a385e43f2303095020ef2d96aca246e5928c9e7f"
    );
    assert_eq!(object.chunks.len(), 25);
    assert!(object.chunks.iter().all(|id| *id == object.chunks[0]));
    assert_eq!(store.verify(object.root, len).unwrap(), object);
    assert_eq!(store.reachable(object.root, len).unwrap().len(), 4);
}

#[test]
fn valid_idempotent_put_preserves_existing_file_identity() {
    let directory = TestDir::new();
    let mut store = directory.store();
    let object = store.put_bytes(b"once").unwrap();
    let before: Vec<_> = store
        .reachable(object.root, 4)
        .unwrap()
        .into_iter()
        .map(|id| {
            let path = store.object_path(id);
            let metadata = fs::metadata(&path).unwrap();
            (path, metadata.modified().unwrap(), metadata.len())
        })
        .collect();
    assert_eq!(store.put_bytes(b"once").unwrap(), object);
    for (path, modified, len) in before {
        let metadata = fs::metadata(path).unwrap();
        assert_eq!(metadata.modified().unwrap(), modified);
        assert_eq!(metadata.len(), len);
    }
}

#[test]
fn flipped_leaf_refuses_reads_and_puts_without_repairing_bytes() {
    let directory = TestDir::new();
    let mut store = directory.store();
    let object = store.put_bytes(b"abcdef").unwrap();
    let path = store.object_path(object.chunks[0]);
    fs::write(&path, b"abcdeg").unwrap();
    for error in [
        store.get(object.root, 6).unwrap_err(),
        store.verify(object.root, 6).unwrap_err(),
        store.put_bytes(b"abcdef").unwrap_err(),
    ] {
        assert_eq!(error.code(), Some(218));
        assert_eq!(error.exit_code(), 8);
    }
    assert_eq!(fs::read(path).unwrap(), b"abcdeg");
}

#[test]
fn missing_child_of_existing_root_is_not_silently_restored_by_put() {
    let directory = TestDir::new();
    let mut store = directory.store();
    let object = store.put_bytes(b"must remain missing").unwrap();
    let leaf_path = store.object_path(object.chunks[0]);
    fs::remove_file(&leaf_path).unwrap();
    let error = store.put_bytes(b"must remain missing").unwrap_err();
    assert!(error.is_missing());
    assert_eq!(error.code(), Some(218));
    assert!(!leaf_path.exists());
    assert!(entries(&directory.0).iter().all(|p| {
        !p.file_name()
            .unwrap()
            .to_string_lossy()
            .starts_with(".tmp.")
    }));
}

#[test]
fn corrupted_node_is_not_overwritten_by_a_put() {
    let directory = TestDir::new();
    let mut store = directory.store();
    let object = store.put_bytes(b"node corruption").unwrap();
    let path = store.object_path(object.root);
    let mut corrupt = fs::read(&path).unwrap();
    corrupt[8] ^= 1;
    fs::write(&path, &corrupt).unwrap();
    assert_eq!(
        store.get(object.root, u64::MAX).unwrap_err().code(),
        Some(218)
    );
    assert_eq!(
        store.put_bytes(b"node corruption").unwrap_err().code(),
        Some(218)
    );
    assert_eq!(fs::read(path).unwrap(), corrupt);
}

#[test]
fn caller_budget_is_distinct_from_integrity_failure() {
    let directory = TestDir::new();
    let mut store = directory.store();
    let object = store.put_bytes(b"payload").unwrap();
    let error = store.get(object.root, 3).unwrap_err();
    assert!(matches!(
        error,
        StoreError::PayloadLimit { len: 7, limit: 3 }
    ));
    assert_eq!(error.code(), None);
    assert_eq!(error.exit_code(), 4);
    assert_eq!(store.get(object.root, 7).unwrap(), b"payload");
}

#[test]
fn input_failure_leaves_no_published_root_and_removes_owned_temporary_files() {
    struct Broken {
        remaining: usize,
    }
    impl Read for Broken {
        fn read(&mut self, bytes: &mut [u8]) -> io::Result<usize> {
            if self.remaining == 0 {
                return Err(io::Error::other("injected source failure"));
            }
            let count = bytes.len().min(self.remaining);
            bytes[..count].fill(1);
            self.remaining -= count;
            Ok(count)
        }
    }
    let directory = TestDir::new();
    let mut store = directory.store();
    assert!(matches!(
        store.put(Broken {
            remaining: cas::CHUNK_SIZE + 10
        }),
        Err(StoreError::Input(_))
    ));
    let paths = entries(&directory.0);
    assert!(
        paths
            .iter()
            .filter(|p| p.is_file())
            .all(|p| p.file_name().unwrap() == ".writer.lock")
    );
    assert!(store.is_writable());
    store.put_bytes(b"retry a different input").unwrap();
}

#[test]
fn oversized_file_is_refused_by_metadata_before_payload_collection() {
    let directory = TestDir::new();
    let mut store = directory.store();
    let object = store.put_bytes(b"x").unwrap();
    let path = store.object_path(object.root);
    OpenOptions::new()
        .write(true)
        .open(&path)
        .unwrap()
        .set_len(1024 * 1024 * 1024)
        .unwrap();
    let error = store.get(object.root, 1).unwrap_err();
    assert!(matches!(
        error,
        StoreError::ObjectTooLarge {
            limit: cas::MAX_NODE_SIZE,
            ..
        }
    ));
    assert_eq!(error.code(), Some(218));
}

#[test]
fn stale_temporary_files_are_never_used_as_committed_content() {
    let directory = TestDir::new();
    let mut store = directory.store();
    let root = cas::root(b"x").unwrap();
    let leaf = cas::leaf_digest(b"x").unwrap();
    let shard = store.object_path(leaf).parent().unwrap().to_owned();
    fs::create_dir_all(&shard).unwrap();
    let stale = shard.join(format!(".tmp.{leaf}.0"));
    fs::write(&stale, b"uncommitted damaged bytes").unwrap();
    assert!(!store.contains(root).unwrap());
    assert_eq!(store.put_bytes(b"x").unwrap().root, root);
    assert_eq!(fs::read(stale).unwrap(), b"uncommitted damaged bytes");
}

#[cfg(unix)]
#[test]
fn object_and_shard_symlinks_are_refused() {
    use std::os::unix::fs::symlink;
    let directory = TestDir::new();
    let mut store = directory.store();
    let object = store.put_bytes(b"payload").unwrap();
    let leaf_path = store.object_path(object.chunks[0]);
    let outside = directory.0.join("outside");
    fs::rename(&leaf_path, &outside).unwrap();
    symlink(&outside, &leaf_path).unwrap();
    assert!(matches!(
        store.get(object.root, 7),
        Err(StoreError::UnsafePath(_))
    ));
    assert_eq!(fs::read(&outside).unwrap(), b"payload");
    fs::remove_file(&leaf_path).unwrap();
    let shard = leaf_path.parent().unwrap();
    fs::remove_dir(shard).unwrap();
    symlink(&directory.0, shard).unwrap();
    assert!(matches!(
        store.put_bytes(b"payload"),
        Err(StoreError::UnsafePath(_))
    ));
}

#[test]
fn independent_store_handles_share_the_same_checked_objects() {
    let directory = TestDir::new();
    let mut first = directory.store();
    let mut second = directory.store();
    let one = first.put_bytes(b"first").unwrap();
    let two = second.put_bytes(b"second").unwrap();
    assert_eq!(second.get(one.root, 5).unwrap(), b"first");
    assert_eq!(first.get(two.root, 6).unwrap(), b"second");
}

#[test]
fn durability_sync_failure_quarantines_writes_but_preserves_verified_reads() {
    let directory = TestDir::new();
    let mut store = directory.store();
    let object = store.put_bytes(b"acknowledge only after syncing").unwrap();
    assert_eq!(
        store.ensure_durable(object.root, object.len).unwrap(),
        object
    );
    // Let the leaf fsync complete, then fail the root fsync acknowledgement.
    store.fail_sync_after.set(Some(1));
    assert!(matches!(
        store.ensure_durable(object.root, object.len),
        Err(StoreError::Io { .. })
    ));
    assert!(!store.is_writable());
    for error in [
        store.ensure_durable(object.root, object.len).unwrap_err(),
        store.put_bytes(b"later").unwrap_err(),
    ] {
        assert_eq!(error.code(), Some(245));
        assert_eq!(error.exit_code(), 5);
    }
    assert_eq!(
        store.get(object.root, object.len).unwrap(),
        b"acknowledge only after syncing"
    );
    // A fresh handle must perform its own complete durability check.
    assert_eq!(
        directory
            .store()
            .ensure_durable(object.root, object.len)
            .unwrap(),
        object
    );
}

#[test]
fn durability_acknowledgement_checks_integrity_before_syncing_and_never_repairs() {
    let directory = TestDir::new();
    let mut store = directory.store();
    let object = store.put_bytes(b"integrity first").unwrap();
    let path = store.object_path(object.chunks[0]);
    fs::remove_file(&path).unwrap();
    let before = entries(&directory.0);
    store.fail_sync_after.set(Some(0));
    let error = store.ensure_durable(object.root, object.len).unwrap_err();
    assert!(error.is_missing());
    assert!(store.is_writable());
    assert!(!path.exists());
    assert_eq!(entries(&directory.0), before);
    let refusal = error.to_refusal("cas.child").unwrap().unwrap();
    assert_eq!(refusal.code().0, 218);
    assert_eq!(refusal.exit().0, 8);
    assert!(
        StoreError::PayloadLimit { len: 9, limit: 8 }
            .to_refusal("cas.budget")
            .unwrap()
            .is_none()
    );
}
