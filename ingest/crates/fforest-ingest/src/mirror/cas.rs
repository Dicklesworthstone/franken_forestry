//! Ingest-closure `FMT-CAS-1` file store (`fforest-ingest::mirror::cas`, `BD-098`).
//!
//! All framing — 4,194,304-byte leaf chunking, fanout-16 node bodies, `FMT-CAS-1/leaf` and
//! `FMT-CAS-1/node` BLAKE3 `derive_key` digests, length and hash verification — delegates
//! strictly to pure S0 `fforest_core::cas` (B3D-LEAD-21b). This module owns only filesystem
//! paths (`cas/<hex[0:2]>/<hex>`) and atomic publish ordering (leaves, then nodes lowest level
//! to root, via temp file + `sync_all` + atomic rename + directory `sync_all`). It never links
//! `fforest-ledger` (`522`).

use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use fforest_core::cas::{self, Builder, CHUNK_SIZE};
use fforest_core::ids::Digest32;
use fforest_core::refusal::{REF_218, REF_267, REF_553, Refusal};

static TMP_SEQ: AtomicU64 = AtomicU64::new(0);

fn ref218(loc: &str) -> Refusal {
    Refusal::at(REF_218, loc).expect("owned refusal 218")
}

fn ref267(loc: &str) -> Refusal {
    Refusal::at(REF_267, loc).expect("owned refusal 267")
}

fn ref553(loc: &str) -> Refusal {
    Refusal::at(REF_553, loc).expect("owned refusal 553")
}

/// Optional durability fault hook for `put_bytes_with_fault`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PublishFault {
    BeforeRootRename,
}

/// Optional order-recording and fault hooks for [`IngestCasStore::put_bytes_with_hooks`].
#[derive(Default)]
pub struct PublishHooks<'a> {
    pub fault: Option<PublishFault>,
    pub s0_calls: Option<&'a AtomicU64>,
    pub published: Option<&'a mut Vec<(&'static str, u8, Digest32)>>,
}

/// Filesystem-backed `FMT-CAS-1` writer/reader inside the ingest closure.
///
/// Layout: `<base>/<hex[0:2]>/<hex>` where `<base>` is `<root>` when `<root>` ends with `cas`,
/// otherwise `<root>/cas`.
#[derive(Clone, Debug)]
pub struct IngestCasStore {
    root: PathBuf,
    cas_dir: PathBuf,
}

/// Alias matching the §33.8 `BD-098` design signature.
pub type CasStore = IngestCasStore;

impl IngestCasStore {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        let root = root.into();
        let cas_dir = if root.file_name().and_then(|s| s.to_str()) == Some("cas") {
            root.clone()
        } else {
            root.join("cas")
        };
        Self { root, cas_dir }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn cas_dir(&self) -> &Path {
        &self.cas_dir
    }

    /// Exact shard path `cas/<hex[0:2]>/<hex>` (64 lowercase hex digits).
    pub fn object_path(&self, digest: &Digest32) -> PathBuf {
        let hex = digest.to_string();
        self.cas_dir.join(&hex[..2]).join(&hex)
    }

    /// True if the object file for `digest` exists on disk.
    pub fn has_object(&self, digest: &Digest32) -> bool {
        self.object_path(digest).is_file()
    }

    fn write_blob(&self, digest: &Digest32, bytes: &[u8]) -> Result<(), Refusal> {
        let target = self.object_path(digest);
        if target.is_file() {
            return Ok(());
        }
        let parent = target.parent().expect("object path has parent dir");
        fs::create_dir_all(parent).map_err(|_| ref553("ingest.cas.create_dir"))?;
        let seq = TMP_SEQ.fetch_add(1, Ordering::Relaxed);
        let tmp = parent.join(format!("{digest}.tmp.{}.{seq}", std::process::id()));
        let mut f = File::create(&tmp).map_err(|_| ref553("ingest.cas.create_tmp"))?;
        f.write_all(bytes)
            .and_then(|()| f.sync_all())
            .map_err(|_| {
                let _ = fs::remove_file(&tmp);
                ref553("ingest.cas.write_tmp")
            })?;
        drop(f);
        fs::rename(&tmp, &target).map_err(|_| {
            let _ = fs::remove_file(&tmp);
            ref553("ingest.cas.rename")
        })?;
        if let Ok(dir) = File::open(parent) {
            let _ = dir.sync_all();
        }
        Ok(())
    }

    /// Compute the deterministic `FMT-CAS-1` root digest via S0 `fforest_core::cas::root`.
    pub fn compute_root(payload: &[u8]) -> Result<Digest32, Refusal> {
        cas::root(payload).map_err(|_| ref218("ingest.cas.root"))
    }

    /// Store `payload` as a verified `FMT-CAS-1` Merkle tree and return its root [`Digest32`].
    ///
    /// Publishes leaves first, then nodes from lowest level up to root (root last).
    pub fn put_bytes(&self, payload: &[u8]) -> Result<Digest32, Refusal> {
        self.put_bytes_with_hooks(payload, &mut PublishHooks::default())
    }

    /// Store `payload` from arbitrary caller-supplied chunks (re-chunked onto exact 4 MiB
    /// `FMT-CAS-1` boundaries via S0 `fforest_core::cas::Builder`).
    pub fn put_chunks<'a>(
        &self,
        chunks: impl IntoIterator<Item = &'a [u8]>,
    ) -> Result<Digest32, Refusal> {
        let mut builder = Builder::new();
        let mut pending = Vec::new();
        for piece in chunks {
            let mut rest = piece;
            while !rest.is_empty() {
                let need = CHUNK_SIZE - pending.len();
                let take = need.min(rest.len());
                pending.extend_from_slice(&rest[..take]);
                rest = &rest[take..];
                if pending.len() == CHUNK_SIZE {
                    let leaf_id = builder
                        .push_leaf(&pending)
                        .map_err(|_| ref218("ingest.cas.leaf"))?;
                    self.write_blob(&leaf_id, &pending)?;
                    pending.clear();
                }
            }
        }
        if !pending.is_empty() {
            let leaf_id = builder
                .push_leaf(&pending)
                .map_err(|_| ref218("ingest.cas.leaf"))?;
            self.write_blob(&leaf_id, &pending)?;
        }
        let plan = builder.finish().map_err(|_| ref218("ingest.cas.finish"))?;
        for node in &plan.nodes {
            self.write_blob(&node.digest, &node.bytes)?;
        }
        Ok(plan.object.root)
    }

    /// Variant of [`put_bytes`](Self::put_bytes) exposing S0 framing call count, publish order,
    /// and a crash fault right before renaming the root node.
    pub fn put_bytes_with_hooks(
        &self,
        payload: &[u8],
        hooks: &mut PublishHooks<'_>,
    ) -> Result<Digest32, Refusal> {
        let mut builder = Builder::new();
        for chunk in payload.chunks(CHUNK_SIZE) {
            if let Some(c) = hooks.s0_calls {
                c.fetch_add(1, Ordering::Relaxed);
            }
            let leaf_id = builder
                .push_leaf(chunk)
                .map_err(|_| ref218("ingest.cas.leaf"))?;
            self.write_blob(&leaf_id, chunk)?;
            if let Some(log) = hooks.published.as_deref_mut() {
                log.push(("leaf", 0, leaf_id));
            }
        }
        if let Some(c) = hooks.s0_calls {
            c.fetch_add(1, Ordering::Relaxed);
        }
        let plan = builder.finish().map_err(|_| ref218("ingest.cas.finish"))?;
        for (i, node) in plan.nodes.iter().enumerate() {
            let is_root = i + 1 == plan.nodes.len() && node.digest == plan.object.root;
            if is_root && hooks.fault == Some(PublishFault::BeforeRootRename) {
                return Err(ref553("ingest.cas.injected_crash_before_root"));
            }
            self.write_blob(&node.digest, &node.bytes)?;
            if let Some(log) = hooks.published.as_deref_mut() {
                let level = node.bytes.first().copied().unwrap_or(0);
                log.push(("node", level, node.digest));
            }
        }
        Ok(plan.object.root)
    }

    fn load_bounded(&self, digest: Digest32, max_obj_bytes: usize) -> Result<Vec<u8>, Refusal> {
        let p = self.object_path(&digest);
        if !p.exists() {
            return Err(ref267(&format!("ingest.cas.missing.{digest}")));
        }
        let meta = fs::metadata(&p).map_err(|_| ref218(&format!("ingest.cas.stat.{digest}")))?;
        if meta.len() > max_obj_bytes as u64 {
            return Err(ref218(&format!("ingest.cas.object_limit.{digest}")));
        }
        fs::read(&p).map_err(|_| ref218(&format!("ingest.cas.read.{digest}")))
    }

    /// Verify every node and leaf reachable from `root` using S0 `fforest_core::cas::verify_tree`.
    ///
    /// Missing root/child refuses `267`; corrupted bytes or malformed node/leaf framing refuses `218`.
    pub fn verify_root(&self, root: Digest32, max_bytes: u64) -> Result<cas::VerifiedTree, Refusal> {
        cas::verify_tree(root, max_bytes, |digest, limit| {
            self.load_bounded(digest, limit)
        })
        .map_err(|err| match err {
            cas::VerifyError::Load(r) => r,
            cas::VerifyError::Integrity(_) | cas::VerifyError::PayloadLimit { .. } => {
                ref218(&format!("ingest.cas.corrupt.{root}"))
            }
        })
    }

    /// Read and cryptographically verify `root` up to `max_bytes` using S0 `fforest_core::cas::read_tree`.
    pub fn get_bytes(&self, root: Digest32, max_bytes: u64) -> Result<Vec<u8>, Refusal> {
        let (_tree, bytes) = cas::read_tree(root, max_bytes, |digest, limit| {
            let p = self.object_path(&digest);
            let meta =
                fs::metadata(&p).map_err(|_| ref218(&format!("ingest.cas.missing.{digest}")))?;
            if meta.len() > limit as u64 {
                return Err(ref218(&format!("ingest.cas.object_limit.{digest}")));
            }
            fs::read(&p).map_err(|_| ref218(&format!("ingest.cas.read.{digest}")))
        })
        .map_err(|err| match err {
            cas::VerifyError::Load(r) => r,
            cas::VerifyError::Integrity(_) | cas::VerifyError::PayloadLimit { .. } => {
                ref218(&format!("ingest.cas.corrupt.{root}"))
            }
        })?;
        Ok(bytes)
    }

    /// Count stored CAS object files under `cas/<2-hex>/<64-hex>`.
    pub fn object_count(&self) -> usize {
        let Ok(shards) = fs::read_dir(&self.cas_dir) else {
            return 0;
        };
        let mut count = 0usize;
        for shard in shards.flatten() {
            if let Ok(entries) = fs::read_dir(shard.path()) {
                count += entries
                    .flatten()
                    .filter(|e| e.file_type().is_ok_and(|t| t.is_file()))
                    .count();
            }
        }
        count
    }

    /// Copy all CAS objects under `self` into `dst` (used by scratch-only perturbation tests).
    pub fn clone_to(&self, dst: &Path) -> Result<Self, Refusal> {
        let out = Self::new(dst);
        let Ok(shards) = fs::read_dir(&self.cas_dir) else {
            return Ok(out);
        };
        for shard in shards.flatten() {
            let sname = shard.file_name();
            let spath = shard.path();
            if !spath.is_dir() {
                continue;
            }
            let target_shard = out.cas_dir.join(&sname);
            fs::create_dir_all(&target_shard).map_err(|_| ref553("ingest.cas.clone_dir"))?;
            let entries = fs::read_dir(&spath).map_err(|_| ref553("ingest.cas.clone_read"))?;
            for ent in entries.flatten() {
                let ep = ent.path();
                if ep.is_file() {
                    fs::copy(&ep, target_shard.join(ent.file_name()))
                        .map_err(|_| ref553("ingest.cas.clone_copy"))?;
                }
            }
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fforest_core::lift::philox::philox4x32_10;

    fn temp_cas(tag: &str) -> (PathBuf, CasStore) {
        let seq = TMP_SEQ.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!(
            "fforest-ingest-cas-{tag}-{}-{seq}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let store = CasStore::new(&dir);
        (dir, store)
    }

    #[test]
    fn golden_roots() {
        // Five all-zero FMT-CAS-1 goldens from §12.4 / r4_p2_checks.py.
        assert_eq!(
            CasStore::compute_root(&[]).unwrap().to_string(),
            "299109d14365c27f34dcef9501631fdc3f6c8a9cfc06b62e67ca789468bda43d"
        );
        assert_eq!(
            CasStore::compute_root(&[0u8; 1]).unwrap().to_string(),
            "a6f97302a5c93efe4df75f1988b951537022c17b3cd8b7685023f53e5467570b"
        );
        let z4 = vec![0u8; CHUNK_SIZE];
        let z4_leaf = cas::leaf_digest(&z4).unwrap();
        let mut b_4m = Builder::new();
        b_4m.push_leaf_ref(z4_leaf, CHUNK_SIZE as u64).unwrap();
        assert_eq!(
            b_4m.finish().unwrap().object.root.to_string(),
            "b54eedea1b9f54ac167f710017b0f12c6704fe928e491753bfd76293867fd097"
        );

        let z1_leaf = cas::leaf_digest(&[0u8; 1]).unwrap();
        let mut b_4m1 = Builder::new();
        b_4m1.push_leaf_ref(z4_leaf, CHUNK_SIZE as u64).unwrap();
        b_4m1.push_leaf_ref(z1_leaf, 1).unwrap();
        assert_eq!(
            b_4m1.finish().unwrap().object.root.to_string(),
            "0f4eb5848b4648240006754cc9203d52abf4df3c95a0c54e46affa5a2759fc5b"
        );

        // 100 MiB = 25 * 4 MiB all-zero leaves via push_leaf_ref (no 100 MiB heap alloc).
        let mut b_100m = Builder::new();
        for _ in 0..25 {
            b_100m.push_leaf_ref(z4_leaf, CHUNK_SIZE as u64).unwrap();
        }
        assert_eq!(
            b_100m.finish().unwrap().object.root.to_string(),
            "d37aa69ac31ed3512003c7b9a385e43f2303095020ef2d96aca246e5928c9e7f"
        );
    }

    #[test]
    fn rejects_malformed() {
        // 1. Short leaf before last leaf.
        let mut b = Builder::new();
        b.push_leaf(&[1u8; 10]).unwrap();
        assert!(b.push_leaf(&[2u8; 10]).is_err());

        // 2. Oversized leaf (4 MiB + 1 byte).
        let big = vec![0u8; CHUNK_SIZE + 1];
        assert!(cas::leaf_digest(&big).is_err());

        // 3. Wrong level (level 0 with non-zero len or child).
        assert!(cas::Node::new(0, 1, vec![]).is_err());
        assert!(cas::Node::new(0, 0, vec![Digest32([1; 32])]).is_err());

        // 4. 17-child group (> fanout 16).
        let children = vec![Digest32([0xaa; 32]); 17];
        assert!(cas::Node::new(1, 17, children).is_err());

        // 5. Corrupted node stored in CasStore refuses 218 on verify_root / get_bytes.
        let (dir, store) = temp_cas("malformed");
        let root = store.put_bytes(b"hello cas").unwrap();
        let p = store.object_path(&root);
        let mut bytes = fs::read(&p).unwrap();
        bytes[0] ^= 0x02;
        fs::write(&p, &bytes).unwrap();
        assert_eq!(store.verify_root(root, 1024).unwrap_err().code().0, 218);
        assert_eq!(store.get_bytes(root, 1024).unwrap_err().code().0, 218);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn publish_order_atomic() {
        let (dir, store) = temp_cas("publish-order");
        let payload = vec![0x5a_u8; CHUNK_SIZE + 17];
        let expected_root = CasStore::compute_root(&payload).unwrap();

        let mut log = Vec::new();
        let err = store
            .put_bytes_with_hooks(
                &payload,
                &mut PublishHooks {
                    fault: Some(PublishFault::BeforeRootRename),
                    s0_calls: None,
                    published: Some(&mut log),
                },
            )
            .unwrap_err();
        assert_eq!(err.code().0, 553);
        // Leaves were published, root was NOT renamed into place.
        assert_eq!(log.len(), 2);
        assert!(log.iter().all(|(kind, _, _)| *kind == "leaf"));
        assert!(!store.has_object(&expected_root));

        // Retry completes idempotently and publishes root last.
        let mut log2 = Vec::new();
        let root = store
            .put_bytes_with_hooks(
                &payload,
                &mut PublishHooks {
                    fault: None,
                    s0_calls: None,
                    published: Some(&mut log2),
                },
            )
            .unwrap();
        assert_eq!(root, expected_root);
        assert_eq!(log2.last().unwrap().0, "node");
        assert_eq!(log2.last().unwrap().2, expected_root);
        assert!(store.has_object(&expected_root));
        assert_eq!(store.get_bytes(root, 16 * 1024 * 1024).unwrap(), payload);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn matches_bd061() {
        // Store and verify exact layout `cas/<hex[0:2]>/<hex>` against S0 BD-061 golden root.
        let (dir, store) = temp_cas("bd061");
        let r0 = store.put_bytes(&[]).unwrap();
        let hex0 = r0.to_string();
        assert_eq!(
            hex0,
            "299109d14365c27f34dcef9501631fdc3f6c8a9cfc06b62e67ca789468bda43d"
        );
        let stored0 = fs::read(dir.join("cas").join(&hex0[..2]).join(&hex0)).unwrap();
        assert_eq!(stored0, [0u8; 9]);
        assert_eq!(store.get_bytes(r0, 64).unwrap(), Vec::<u8>::new());

        let r1 = store.put_bytes(&[0u8; 1]).unwrap();
        assert_eq!(r1, cas::root(&[0u8; 1]).unwrap());
        assert_eq!(store.get_bytes(r1, 64).unwrap(), vec![0u8]);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn frames_through_s0() {
        // B3D-LEAD-21b: no hand-rolled framing context string in this module, and every leaf/finish
        // hits S0 fforest_core::cas.
        let src = include_str!("cas.rs");
        let prod_only = src.split("#[cfg(test)]").next().unwrap();
        let code_only: String = prod_only
            .lines()
            .filter(|l| !l.trim_start().starts_with("//"))
            .collect::<Vec<_>>()
            .join("\n");
        assert!(!code_only.contains("derive_key"));
        assert!(!code_only.contains("to_le_bytes"));
        assert!(!code_only.contains("FMT-CAS-1/"));

        let (dir, store) = temp_cas("s0-calls");
        let calls = AtomicU64::new(0);
        let r = store
            .put_bytes_with_hooks(
                b"framed-by-s0",
                &mut PublishHooks {
                    fault: None,
                    s0_calls: Some(&calls),
                    published: None,
                },
            )
            .unwrap();
        assert_eq!(calls.load(Ordering::Relaxed), 2); // 1 leaf + 1 finish
        assert_eq!(r, cas::root(b"framed-by-s0").unwrap());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn prop_roundtrip_splitting_and_bitflip() {
        let (dir, store) = temp_cas("prop-rt");
        let key = [0x0098_u32, 0xc451_u32];
        // Test varied sizes including 0, small, and > 4 MiB boundary (splitting invariance).
        let lengths = [0usize, 1, 7, 128, 4097, CHUNK_SIZE - 1, CHUNK_SIZE, CHUNK_SIZE + 5];
        for (i, &len) in lengths.iter().enumerate() {
            let mut data = vec![0u8; len];
            for (j, byte) in data.iter_mut().enumerate() {
                if j % 4096 == 0 {
                    let b = philox4x32_10([i as u32, j as u32, 0, 0], key);
                    *byte = (b[0] & 0xff) as u8;
                } else {
                    *byte = ((i + j) & 0xff) as u8;
                }
            }
            let r_whole = store.put_bytes(&data).unwrap();
            assert_eq!(r_whole, cas::root(&data).unwrap());
            assert_eq!(store.get_bytes(r_whole, (len as u64) + 16).unwrap(), data);

            // Arbitrary uneven chunk split produces the exact same root.
            let pieces: Vec<&[u8]> = data.chunks(131_071).collect();
            let r_split = store.put_chunks(pieces).unwrap();
            assert_eq!(r_split, r_whole);
        }

        // Single-bit flip in stored payload object refuses 218 on verify_root.
        let sample = b"single-bit-flip-sensitivity-check";
        let root = store.put_bytes(sample).unwrap();
        let leaf = cas::leaf_digest(sample).unwrap();
        let lp = store.object_path(&leaf);
        let orig = fs::read(&lp).unwrap();
        for bit in 0..8 {
            let mut flipped = orig.clone();
            flipped[bit % orig.len()] ^= 1u8 << bit;
            fs::write(&lp, &flipped).unwrap();
            assert_eq!(store.verify_root(root, 1024).unwrap_err().code().0, 218);
        }
        let _ = fs::remove_dir_all(&dir);
    }
}
