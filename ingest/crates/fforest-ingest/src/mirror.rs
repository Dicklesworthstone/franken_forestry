//! Ingest-side FMT-CAS-1 object store (`BD-098` foundation consumed by `quarantine`).
//!
//! Uses `fforest-core::cas` framing directly (4 MiB raw leaves, fanout-16 nodes,
//! domain-separated BLAKE3 `Digest32`) without linking `fforest-ledger`.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use fforest_core::cas::{self, Builder, CHUNK_SIZE};
use fforest_core::ids::Digest32;
use fforest_core::refusal::{REF_218, REF_553, Refusal};

/// Minimal filesystem-backed FMT-CAS-1 writer/reader inside the ingest closure.
///
/// Layout: `<root>/objects/<2-hex>/<64-hex>` written via temp-file + sync + atomic rename.
#[derive(Clone, Debug)]
pub struct IngestCasStore {
    root: PathBuf,
}

impl IngestCasStore {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    fn object_path(&self, digest: &Digest32) -> PathBuf {
        let hex = digest.to_string();
        self.root.join("objects").join(&hex[..2]).join(&hex)
    }

    fn write_blob(&self, digest: &Digest32, bytes: &[u8]) -> Result<(), Refusal> {
        let target = self.object_path(digest);
        if target.exists() {
            return Ok(());
        }
        let parent = target.parent().expect("object path has parent dir");
        fs::create_dir_all(parent).map_err(|_| {
            Refusal::at(REF_553, "ingest.cas.create_dir").expect("owned refusal 553")
        })?;
        let tmp = parent.join(format!("{}.tmp.{}", digest, std::process::id()));
        let mut f = fs::File::create(&tmp).map_err(|_| {
            Refusal::at(REF_553, "ingest.cas.create_tmp").expect("owned refusal 553")
        })?;
        f.write_all(bytes)
            .and_then(|()| f.sync_all())
            .map_err(|_| {
                let _ = fs::remove_file(&tmp);
                Refusal::at(REF_553, "ingest.cas.write_tmp").expect("owned refusal 553")
            })?;
        drop(f);
        fs::rename(&tmp, &target).map_err(|_| {
            let _ = fs::remove_file(&tmp);
            Refusal::at(REF_553, "ingest.cas.rename").expect("owned refusal 553")
        })?;
        Ok(())
    }

    /// Compute the deterministic FMT-CAS-1 root digest of `payload` without writing to disk.
    pub fn compute_root(payload: &[u8]) -> Result<Digest32, Refusal> {
        let mut builder = Builder::new();
        for chunk in payload.chunks(CHUNK_SIZE) {
            builder.push_leaf(chunk).map_err(|_| {
                Refusal::at(REF_218, "ingest.cas.leaf").expect("owned refusal 218")
            })?;
        }
        let plan = builder
            .finish()
            .map_err(|_| Refusal::at(REF_218, "ingest.cas.finish").expect("owned refusal 218"))?;
        Ok(plan.object.root)
    }

    /// Store `payload` as a verified FMT-CAS-1 Merkle tree and return its root [`Digest32`].
    pub fn put_bytes(&self, payload: &[u8]) -> Result<Digest32, Refusal> {
        let mut builder = Builder::new();
        for chunk in payload.chunks(CHUNK_SIZE) {
            let leaf_id = builder.push_leaf(chunk).map_err(|_| {
                Refusal::at(REF_218, "ingest.cas.leaf").expect("owned refusal 218")
            })?;
            self.write_blob(&leaf_id, chunk)?;
        }
        let plan = builder
            .finish()
            .map_err(|_| Refusal::at(REF_218, "ingest.cas.finish").expect("owned refusal 218"))?;
        for node in &plan.nodes {
            self.write_blob(&node.digest, &node.bytes)?;
        }
        Ok(plan.object.root)
    }

    /// Read and cryptographically verify `root` up to `max_bytes` total payload length.
    pub fn get_bytes(&self, root: Digest32, max_bytes: u64) -> Result<Vec<u8>, Refusal> {
        let root_raw = fs::read(self.object_path(&root)).map_err(|_| {
            Refusal::at(REF_218, "ingest.cas.missing_root").expect("owned refusal 218")
        })?;
        let root_node = cas::verify_node(root, &root_raw).map_err(|_| {
            Refusal::at(REF_218, "ingest.cas.corrupt_root").expect("owned refusal 218")
        })?;
        if root_node.len() > max_bytes {
            return Err(
                Refusal::at(REF_218, "ingest.cas.payload_limit").expect("owned refusal 218"),
            );
        }
        if root_node.level() == 0 {
            return Ok(Vec::new());
        }
        let mut out = Vec::with_capacity(usize::try_from(root_node.len()).unwrap_or(0));
        self.collect_node(&root_node, &mut out)?;
        if out.len() as u64 != root_node.len() {
            return Err(
                Refusal::at(REF_218, "ingest.cas.length_mismatch").expect("owned refusal 218"),
            );
        }
        Ok(out)
    }

    fn collect_node(&self, node: &cas::Node, out: &mut Vec<u8>) -> Result<(), Refusal> {
        if node.level() == 1 {
            for child in node.children() {
                let raw = fs::read(self.object_path(child)).map_err(|_| {
                    Refusal::at(REF_218, "ingest.cas.missing_leaf").expect("owned refusal 218")
                })?;
                cas::verify_leaf(*child, &raw).map_err(|_| {
                    Refusal::at(REF_218, "ingest.cas.corrupt_leaf").expect("owned refusal 218")
                })?;
                out.extend_from_slice(&raw);
            }
            return Ok(());
        }
        for child in node.children() {
            let raw = fs::read(self.object_path(child)).map_err(|_| {
                Refusal::at(REF_218, "ingest.cas.missing_node").expect("owned refusal 218")
            })?;
            let sub = cas::verify_node(*child, &raw).map_err(|_| {
                Refusal::at(REF_218, "ingest.cas.corrupt_node").expect("owned refusal 218")
            })?;
            if sub.level() + 1 != node.level() {
                return Err(
                    Refusal::at(REF_218, "ingest.cas.bad_level").expect("owned refusal 218"),
                );
            }
            self.collect_node(&sub, out)?;
        }
        Ok(())
    }

    /// Count stored CAS object files under `<root>/objects/`.
    pub fn object_count(&self) -> usize {
        let base = self.root.join("objects");
        let Ok(shards) = fs::read_dir(base) else {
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
}
