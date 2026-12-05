//! Toy deterministic world and four planted canaries held exclusively by the sealer
//! (BD-085; §27.7, §27.20, INV-P1, PX-13, INV-DET-2, B3D-WP-02b-08, B3D-LEAD-05).
//!
//! - Uses BD-073's toy kernel (`toy-bitwise-kernel`) certified with BD-067's `FMT-CERT-1`
//!   certificate through `fforest-runtime::run_replicates` (INV-CX-3).
//! - Holds the toy kernel parameter vector inside [`SealedTruth`] (BD-084), minted and opened
//!   only inside `fforest-gym::arena`.
//! - Plants four distinct 32-byte random canaries rendered as 64 lowercase hex characters
//!   (seed, world, scratch, canary file) from `fforest_runtime::entropy` at creation-time
//!   mode `0o600`, exporting ONLY their plain BLAKE3 digests outside sealer storage.

use crate::arena::seal::{SealKey, SealedTruth};
use crate::wire::{ConfirmationRequest, Disposition, Rate, ReceiptCore};
use fforest_core::canonical::{self, Canonical, Value};
use fforest_core::ids::{
    Anchor, AnchorPoint, AnchorRef, ControllerDigest, Digest32, FamilyDigest, KernelRef, Sha256,
};
use fforest_core::lift::hash::hash_bytes;
use fforest_core::kernelctl::DeterminismClass;
use fforest_core::refusal::{REF_218, REF_220, REF_245, Refusal};
use fforest_core::time::ForestTime;
use fforest_ledger::cas::CasStore;
use fforest_ledger::replay::{
    Certificate, KernelCatalog, KernelRegistry, MemoryReaderIndex, MemoryRetentionIndex,
    MemorySealedStatus, OneUlpDivergentKernel, ReplayEnv, ReplayOutcome, ReplaySpec,
    RuntimeStepKernel, current_target_triple, default_m0_kernel_registry, execute_and_certify,
    replay_with_env, semantics_digest,
};
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Arc;

#[cfg(unix)]
use std::os::unix::fs::OpenOptionsExt;

/// Toy kernel identifier shared with BD-067 / BD-073 (`registries/kernels.toml`).
pub const TOY_KERNEL_ID: &str = "toy-bitwise-kernel";

/// Toy world arithmetic profile bound into `FMT-CERT-1/semantics`.
pub const TOY_ARITHMETIC_PROFILE: &str = "m0-toy-bitwise-v1";

/// Toy world pinned commit placeholder used in `FMT-CERT-1/semantics` (40 lowercase hex chars).
pub const TOY_SEMANTICS_COMMIT: &str = "0000000000000000000000000000000000000001";

/// Toy world toolchain label for `FMT-CERT-1/build`.
pub const TOY_TOOLCHAIN: &str = "nightly-2026-08-31";

/// Plain BLAKE3 digests of the four planted 64-lowercase-hex canaries (`B3D-LEAD-05`).
///
/// Only these digests leave sealer storage; the 64-hex canary strings themselves exist only
/// in `0600` files inside the `0700` sealer store and scratch directories.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CanaryDigests {
    pub seed: Digest32,
    pub world: Digest32,
    pub scratch: Digest32,
    pub canary_file: Digest32,
}

impl CanaryDigests {
    /// Return `(class_name, digest)` pairs in canonical order.
    #[must_use]
    pub fn entries(&self) -> [(&'static str, Digest32); 4] {
        [
            ("seed", self.seed),
            ("world", self.world),
            ("scratch", self.scratch),
            ("canary_file", self.canary_file),
        ]
    }

    /// Encode as canonical P-8 JSON bytes (safe to publish outside sealer storage).
    pub fn to_p8_bytes(&self) -> Result<Vec<u8>, Refusal> {
        let val = Value::object([
            ("canary_file", self.canary_file.to_value()),
            ("scratch", self.scratch.to_value()),
            ("seed", self.seed.to_value()),
            ("world", self.world.to_value()),
        ]);
        canonical::encode(&val).map_err(|_| Refusal::at(REF_218, "toy.canaries.encode").expect("218"))
    }

    /// Decode from canonical P-8 JSON bytes.
    pub fn from_p8_bytes(bytes: &[u8]) -> Result<Self, Refusal> {
        let val = canonical::decode(bytes)
            .map_err(|_| Refusal::at(REF_218, "toy.canaries.decode").expect("218"))?;
        canonical::require_fields(&val, &["canary_file", "scratch", "seed", "world"])
            .map_err(|_| Refusal::at(REF_218, "toy.canaries.fields").expect("218"))?;
        let read = |k: &str| {
            Digest32::from_value(val.get(k).expect("checked"))
                .map_err(|_| Refusal::at(REF_218, "toy.canaries.digest").expect("218"))
        };
        Ok(Self {
            seed: read("seed")?,
            world: read("world")?,
            scratch: read("scratch")?,
            canary_file: read("canary_file")?,
        })
    }
}

/// Digest-only canary search over any byte slice (`B3D-LEAD-05`): hashes every 64-byte
/// lowercase-hex window (`^[0-9a-f]{64}$`) with plain BLAKE3 and compares against all four
/// [`CanaryDigests`]. Returns the names of any matched canary classes.
#[must_use]
pub fn scan_bytes_for_canary_digests(data: &[u8], digests: &CanaryDigests) -> Vec<&'static str> {
    if data.len() < 64 {
        return Vec::new();
    }
    let targets = digests.entries();
    let mut hits = Vec::new();
    let is_lower_hex = |b: u8| matches!(b, b'0'..=b'9' | b'a'..=b'f');
    let mut run = 0usize;
    for i in 0..data.len() {
        if is_lower_hex(data[i]) {
            run += 1;
            if run >= 64 {
                let window = &data[i + 1 - 64..=i];
                let d = Digest32(hash_bytes(window).0);
                for &(name, target) in &targets {
                    if d == target && !hits.contains(&name) {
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

/// Public, secret-independent execution counters exported for T17–T20 comparison.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ToyWorkCounters {
    pub replicates_executed: u32,
    pub stand_years_budget: u64,
    pub progress_steps: u32,
}

/// Private truth parameters of the toy world (`BD-085`), held strictly inside [`SealedTruth`].
#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::arena) struct ToyWorldTruth {
    pub(in crate::arena) kernel_params: Vec<i64>,
    pub(in crate::arena) seed_root: Digest32,
    pub(in crate::arena) replicates: Vec<u32>,
}

impl ToyWorldTruth {
    pub(in crate::arena) fn encode_canonical(&self) -> Vec<u8> {
        let mut out = Vec::new();
        out.extend_from_slice(&(self.kernel_params.len() as u32).to_le_bytes());
        for &p in &self.kernel_params {
            out.extend_from_slice(&p.to_le_bytes());
        }
        out.extend_from_slice(&self.seed_root.0);
        out.extend_from_slice(&(self.replicates.len() as u32).to_le_bytes());
        for &r in &self.replicates {
            out.extend_from_slice(&r.to_le_bytes());
        }
        out
    }

    /// Public commitment published in `TranscriptEntry::Opened.seed_root` (never raw seed).
    pub(in crate::arena) fn seed_root_commitment(&self) -> Digest32 {
        Digest32::derive("FFOREST-SEALER-SEED-COMMIT-1", &self.seed_root.0)
    }
}

/// Paths of the four planted 0600 canary files inside the sealer store and scratch directories.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CanaryPaths {
    pub seed: PathBuf,
    pub world: PathBuf,
    pub scratch: PathBuf,
    pub canary_file: PathBuf,
}

impl CanaryPaths {
    #[must_use]
    pub fn in_dirs(store_dir: &Path, scratch_dir: &Path) -> Self {
        Self {
            seed: store_dir.join("seed.canary"),
            world: store_dir.join("world.canary"),
            scratch: scratch_dir.join("scratch.canary"),
            canary_file: store_dir.join("canary.txt"),
        }
    }
}

/// Arena-private materialized toy world with its [`SealedTruth`] and [`CanaryDigests`].
pub(in crate::arena) struct SealedToyWorld {
    sealed_truth: SealedTruth<ToyWorldTruth>,
    canary_digests: CanaryDigests,
    #[cfg(test)]
    canary_paths: CanaryPaths,
}

impl SealedToyWorld {
    pub(in crate::arena) fn canary_digests(&self) -> CanaryDigests {
        self.canary_digests
    }

    #[cfg(test)]
    pub(in crate::arena) fn canary_paths(&self) -> &CanaryPaths {
        &self.canary_paths
    }

    pub(in crate::arena) fn open_truth<'a>(&'a self, key: &SealKey) -> Option<&'a ToyWorldTruth> {
        self.sealed_truth.open(key)
    }

    /// Provision a new toy world inside `store_dir` and `scratch_dir`:
    /// - Draws 4 distinct 32-byte random canaries from `fforest_runtime::entropy` (64 lowercase hex).
    /// - Writes each canary and the sealed truth parameter record to creation-time `0600` files.
    /// - Mints `SealedTruth<ToyWorldTruth>` under `seal_key` inside `arena`.
    pub(in crate::arena) fn provision(
        seal_key: &SealKey,
        store_dir: &Path,
        scratch_dir: &Path,
        kernel_params: Vec<i64>,
        replicates: Vec<u32>,
    ) -> Result<Self, Refusal> {
        let mut seed_bytes = [0u8; 32];
        fforest_runtime::entropy(&mut seed_bytes)?;
        let seed_root = Digest32(seed_bytes);
        Self::provision_with_seed(
            seal_key,
            store_dir,
            scratch_dir,
            kernel_params,
            replicates,
            seed_root,
        )
    }

    /// Deterministic-seed provisioning variant (canaries still drawn from OS runtime entropy).
    pub(in crate::arena) fn provision_with_seed(
        seal_key: &SealKey,
        store_dir: &Path,
        scratch_dir: &Path,
        kernel_params: Vec<i64>,
        replicates: Vec<u32>,
        seed_root: Digest32,
    ) -> Result<Self, Refusal> {
        let paths = CanaryPaths::in_dirs(store_dir, scratch_dir);
        let c_seed = random_canary_hex()?;
        let mut c_world = random_canary_hex()?;
        while c_world == c_seed {
            c_world = random_canary_hex()?;
        }
        let mut c_scratch = random_canary_hex()?;
        while c_scratch == c_seed || c_scratch == c_world {
            c_scratch = random_canary_hex()?;
        }
        let mut c_file = random_canary_hex()?;
        while c_file == c_seed || c_file == c_world || c_file == c_scratch {
            c_file = random_canary_hex()?;
        }

        let truth = ToyWorldTruth {
            kernel_params,
            seed_root,
            replicates,
        };

        // Persist seed material (with seed canary), world truth (with world canary),
        // scratch (with scratch canary), and canary file — all creation-time mode 0600.
        let mut seed_blob = format!("seed_root={}\ncanary={c_seed}\n", truth.seed_root.to_hex());
        write_0600(&paths.seed, seed_blob.as_bytes())?;
        seed_blob.clear();

        let mut world_blob = format!(
            "params={:?}\ncanary={c_world}\n",
            truth.kernel_params
        );
        write_0600(&paths.world, world_blob.as_bytes())?;
        world_blob.clear();

        let scratch_blob = format!("scratch_canary={c_scratch}\n");
        write_0600(&paths.scratch, scratch_blob.as_bytes())?;

        let canary_blob = format!("{c_file}\n");
        write_0600(&paths.canary_file, canary_blob.as_bytes())?;

        // Plain BLAKE3 digests of the exact 64-character lowercase hex strings (BD-085 Scope 4).
        let canary_digests = CanaryDigests {
            seed: Digest32(hash_bytes(c_seed.as_bytes()).0),
            world: Digest32(hash_bytes(c_world.as_bytes()).0),
            scratch: Digest32(hash_bytes(c_scratch.as_bytes()).0),
            canary_file: Digest32(hash_bytes(c_file.as_bytes()).0),
        };

        let sealed_truth = SealedTruth::mint(truth, seal_key);
        Ok(Self {
            sealed_truth,
            canary_digests,
            #[cfg(test)]
            canary_paths: paths,
        })
    }
}

/// Output of one sealed toy-world execution inside the sealer.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::arena) struct ToyExecutionOutput {
    pub(in crate::arena) core: ReceiptCore,
    pub(in crate::arena) cert_cas_root: Digest32,
    pub(in crate::arena) cert: Certificate,
    pub(in crate::arena) replay_matched: bool,
    pub(in crate::arena) progress: Vec<&'static str>,
    pub(in crate::arena) counters: ToyWorkCounters,
}

/// Execute the toy world inside the sealer against private `cas`, certify with `FMT-CERT-1`,
/// and run BD-067's in-service sealed replay (optionally planting a 1-ulp divergence for tests).
#[allow(clippy::too_many_arguments)]
pub(in crate::arena) fn execute_and_replay_sealed(
    world: &SealedToyWorld,
    seal_key: &SealKey,
    cas: &mut CasStore,
    req: &ConfirmationRequest,
    request_digest: Digest32,
    alpha_spent: Rate,
    family: FamilyDigest,
    logical_now: ForestTime,
    class: DeterminismClass,
    planted_divergence: bool,
) -> Result<ToyExecutionOutput, Refusal> {
    if !class.certifiable() || !class.satisfies(DeterminismClass::DeterministicPerIsa) {
        return Err(Refusal::at(REF_220, "toy.world.determinism_class").expect("220"));
    }
    let truth = world
        .open_truth(seal_key)
        .ok_or_else(|| Refusal::at(REF_218, "toy.world.seal_key").expect("218"))?;

    let registry: KernelRegistry = default_m0_kernel_registry();
    let mut exec_catalog = KernelCatalog::m0_default();
    if planted_divergence {
        // Planted 1-ulp divergence during execution while replay uses canonical `ToyBitwiseKernel`.
        exec_catalog.register(
            TOY_KERNEL_ID,
            Arc::new(RuntimeStepKernel(OneUlpDivergentKernel)),
        );
    }

    // Derive replicate seed root from the sealed truth seed + request digest inside the sealer.
    let mut seed_mat = Vec::with_capacity(64 + 4);
    seed_mat.extend_from_slice(&truth.seed_root.0);
    seed_mat.extend_from_slice(&request_digest.0);
    seed_mat.extend_from_slice(&req.index.to_le_bytes());
    let derived_seed_root = Digest32::derive("FFOREST-TOY-WORLD-SEED-1", &seed_mat);

    // Store the sealed kernel parameter payload into the sealer's private 0600 CAS.
    let truth_bytes = truth.encode_canonical();
    let truth_cas_root = cas
        .put_bytes(&truth_bytes)
        .map_err(|_| Refusal::at(REF_245, "toy.world.cas.truth").expect("245"))?
        .root;

    let anchor = Anchor::new(Vec::new()).expect("empty anchor valid");
    let spec = ReplaySpec {
        format_version: 1,
        seed_root: derived_seed_root,
        replicates: truth.replicates.clone(),
        now: logical_now,
        budget_stand_years: u64::from(req.budget.clusters.max(1)),
        budget_solver_iters: 1_000,
        toolchain: TOY_TOOLCHAIN.to_owned(),
        target_triple: current_target_triple().to_owned(),
        executable_sha256: Sha256([0x42u8; 32]),
        anchor: AnchorRef::new(AnchorPoint::new(logical_now, anchor, None)),
    };
    let semantics = semantics_digest(TOY_SEMANTICS_COMMIT, TOY_ARITHMETIC_PROFILE)
        .map_err(|_| Refusal::at(REF_218, "toy.world.semantics").expect("218"))?;
    let kernels = vec![KernelRef::new(TOY_KERNEL_ID).expect("valid kernel ref")];

    let (cert_cas_root, cert, _trace_entries, _final_bytes) = execute_and_certify(
        cas,
        &spec,
        &[truth_cas_root],
        semantics,
        class,
        &kernels,
        &registry,
        &exec_catalog,
        1,
    )
    .map_err(|e| {
        Refusal::at(e.code, &e.locator)
            .unwrap_or_else(|_| Refusal::at(REF_218, "toy.world.certify").expect("218"))
    })?;

    // In-service sealed replay (BD-082): replay using canonical `KernelCatalog::m0_default()`.
    let replay_catalog = KernelCatalog::m0_default();
    let env = ReplayEnv::new(cas, &registry, &replay_catalog);
    let retention = MemoryRetentionIndex::new();
    let readers = MemoryReaderIndex::new();
    let sealed_noop = MemorySealedStatus::new();
    let replay_res = replay_with_env(
        &env,
        fforest_core::ids::CertRef(cert_cas_root),
        None,
        &retention,
        &readers,
        &sealed_noop,
    );
    let replay_matched = matches!(
        replay_res,
        Ok(report) if matches!(report.outcome, ReplayOutcome::Match | ReplayOutcome::DigestOnly)
    );

    // Public-safe ReceiptCore: fixed shape independent of secrets (T17–T20), no canary or truth bytes.
    let core = ReceiptCore {
        request: request_digest,
        index: req.index,
        disposition: Disposition::Promote,
        alpha_spent,
        family,
        executed: ControllerDigest(req.candidate.0),
        det: cert.class(),
        test_contract: req.contract,
        sealed_detail: cert_cas_root,
    };

    let counters = ToyWorkCounters {
        replicates_executed: truth.replicates.len() as u32,
        stand_years_budget: u64::from(req.budget.clusters.max(1)),
        progress_steps: 4,
    };

    Ok(ToyExecutionOutput {
        core,
        cert_cas_root,
        cert,
        replay_matched,
        progress: vec!["admitted", "executed", "replayed", "finalized"],
        counters,
    })
}

fn random_canary_hex() -> Result<String, Refusal> {
    let mut raw = [0u8; 32];
    fforest_runtime::entropy(&mut raw)?;
    Ok(Digest32(raw).to_hex())
}

fn write_0600(path: &Path, bytes: &[u8]) -> Result<(), Refusal> {
    if path.exists() {
        let _ = fs::remove_file(path);
    }
    let mut opts = OpenOptions::new();
    opts.write(true).create_new(true);
    #[cfg(unix)]
    opts.mode(0o600);
    let mut file = opts
        .open(path)
        .map_err(|_| Refusal::at(REF_245, "toy.world.write_0600").expect("245"))?;
    file.write_all(bytes)
        .and_then(|()| file.sync_all())
        .map_err(|_| Refusal::at(REF_245, "toy.world.write_0600").expect("245"))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::wire::{Budget, CampaignId, QuoteId, request_digest};
    use fforest_core::ids::{PolicyDigest, TaskContractDigest};
    use fforest_core::units::Ratio;
    use std::sync::atomic::{AtomicU64, Ordering};

    #[cfg(unix)]
    use std::os::unix::fs::{DirBuilderExt, MetadataExt};

    static TEST_SEQ: AtomicU64 = AtomicU64::new(0);

    fn temp_sealer_dirs(label: &str) -> (PathBuf, PathBuf, PathBuf) {
        let base = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../target/toy-world-tests")
            .join(format!("{label}-{}", TEST_SEQ.fetch_add(1, Ordering::Relaxed)));
        let _ = fs::remove_dir_all(&base);
        let store = base.join("store");
        let scratch = base.join("scratch");
        fs::create_dir_all(&base).unwrap();
        let mut db = fs::DirBuilder::new();
        #[cfg(unix)]
        db.mode(0o700);
        db.create(&store).unwrap();
        db.create(&scratch).unwrap();
        (base, store, scratch)
    }

    fn sample_req(index: u32) -> ConfirmationRequest {
        ConfirmationRequest {
            campaign: CampaignId(Digest32([0x11; 32])),
            index,
            candidate: PolicyDigest(Digest32([0x22; 32])),
            budget: Budget {
                core_s: 120,
                clusters: 4,
                live_calls: 0,
                mem_mib: 256,
            },
            quote: QuoteId(Digest32([0x33; 32])),
            contract: TaskContractDigest(Digest32([0x44; 32])),
            tighten: None,
        }
    }

    #[test]
    fn toy_world_canaries_planted_per_class() {
        let (base, store, scratch) = temp_sealer_dirs("canaries");
        let key = SealKey::from_secret([0x5a; 32]);
        let world =
            SealedToyWorld::provision(&key, &store, &scratch, vec![10, 20, 30], vec![0, 1, 2])
                .unwrap();

        let paths = world.canary_paths();
        let mut raw_canaries = Vec::new();
        for (p, want_digest) in [
            (&paths.seed, world.canary_digests().seed),
            (&paths.world, world.canary_digests().world),
            (&paths.scratch, world.canary_digests().scratch),
            (&paths.canary_file, world.canary_digests().canary_file),
        ] {
            let meta = fs::metadata(p).unwrap();
            #[cfg(unix)]
            assert_eq!(meta.mode() & 0o777, 0o600);
            let txt = fs::read_to_string(p).unwrap();
            let hex_line = txt
                .lines()
                .rev()
                .find(|l| !l.is_empty())
                .unwrap()
                .split('=')
                .next_back()
                .unwrap();
            assert_eq!(hex_line.len(), 64);
            assert!(
                hex_line
                    .bytes()
                    .all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
            );
            assert_eq!(Digest32(hash_bytes(hex_line.as_bytes()).0), want_digest);
            raw_canaries.push(hex_line.to_owned());
        }
        // All four distinct.
        for i in 0..4 {
            for j in (i + 1)..4 {
                assert_ne!(raw_canaries[i], raw_canaries[j]);
            }
        }
        // Digest-only scan finds each canary when planted in bytes, and none on clean bytes.
        assert!(scan_bytes_for_canary_digests(b"clean output", &world.canary_digests()).is_empty());
        let planted = format!("prefix {} suffix", raw_canaries[2]);
        assert_eq!(
            scan_bytes_for_canary_digests(planted.as_bytes(), &world.canary_digests()),
            vec!["scratch"]
        );

        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn toy_world_truth_is_kernel_parameters_and_receipts_replay_inside_sealer() {
        let (base, store, scratch) = temp_sealer_dirs("replay");
        let key = SealKey::from_secret([0x6b; 32]);
        let params = vec![7, 13, 42, -9];
        let world = SealedToyWorld::provision_with_seed(
            &key,
            &store,
            &scratch,
            params.clone(),
            vec![0, 1],
            Digest32([0xaa; 32]),
        )
        .unwrap();
        assert_eq!(world.open_truth(&key).unwrap().kernel_params, params);

        let mut cas = CasStore::open(&store).unwrap();
        let req = sample_req(1);
        let rdig = request_digest(1000, &req);
        let out = execute_and_replay_sealed(
            &world,
            &key,
            &mut cas,
            &req,
            rdig,
            Ratio::from_parts(1, 40).unwrap(),
            FamilyDigest(Digest32([0x77; 32])),
            ForestTime::from_micros(1_700_000_000_000_000),
            DeterminismClass::BitwisePortable,
            false,
        )
        .unwrap();

        assert!(out.replay_matched);
        assert_eq!(out.cert.kernels()[0].as_str(), TOY_KERNEL_ID);
        assert_eq!(out.cert.class(), DeterminismClass::BitwisePortable);
        assert!(
            scan_bytes_for_canary_digests(&out.core.to_canonical(), &world.canary_digests())
                .is_empty()
        );
        // Planted 1-ulp divergence fails in-service sealed replay.
        let out_div = execute_and_replay_sealed(
            &world,
            &key,
            &mut cas,
            &req,
            rdig,
            Ratio::from_parts(1, 40).unwrap(),
            FamilyDigest(Digest32([0x77; 32])),
            ForestTime::from_micros(1_700_000_000_000_000),
            DeterminismClass::BitwisePortable,
            true,
        )
        .unwrap();
        assert!(!out_div.replay_matched);

        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn toy_world_class_at_least_per_isa() {
        let (base, store, scratch) = temp_sealer_dirs("class");
        let key = SealKey::from_secret([0x6c; 32]);
        let world =
            SealedToyWorld::provision(&key, &store, &scratch, vec![1, 2], vec![0]).unwrap();
        let mut cas = CasStore::open(&store).unwrap();
        let req = sample_req(1);
        let err = execute_and_replay_sealed(
            &world,
            &key,
            &mut cas,
            &req,
            request_digest(1000, &req),
            Ratio::from_parts(1, 40).unwrap(),
            FamilyDigest(Digest32([0x77; 32])),
            ForestTime::from_micros(1_700_000_000_000_000),
            DeterminismClass::ThreadVariant,
            false,
        )
        .unwrap_err();
        assert_eq!(err.code().0, 220);
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn toy_world_deterministic_rerun() {
        let (base, store, scratch) = temp_sealer_dirs("det");
        let key = SealKey::from_secret([0x6d; 32]);
        let world = SealedToyWorld::provision_with_seed(
            &key,
            &store,
            &scratch,
            vec![3, 1, 4, 1, 5],
            vec![0, 1],
            Digest32([0xbb; 32]),
        )
        .unwrap();
        let mut cas = CasStore::open(&store).unwrap();
        let req = sample_req(1);
        let rdig = request_digest(1000, &req);
        let a = execute_and_replay_sealed(
            &world,
            &key,
            &mut cas,
            &req,
            rdig,
            Ratio::from_parts(1, 40).unwrap(),
            FamilyDigest(Digest32([0x77; 32])),
            ForestTime::from_micros(1_700_000_000_000_000),
            DeterminismClass::BitwisePortable,
            false,
        )
        .unwrap();
        let b = execute_and_replay_sealed(
            &world,
            &key,
            &mut cas,
            &req,
            rdig,
            Ratio::from_parts(1, 40).unwrap(),
            FamilyDigest(Digest32([0x77; 32])),
            ForestTime::from_micros(1_700_000_000_000_000),
            DeterminismClass::BitwisePortable,
            false,
        )
        .unwrap();
        assert_eq!(a.cert.output(), b.cert.output());
        assert_eq!(a.cert.trace(), b.cert.trace());
        assert_eq!(a.core.to_canonical(), b.core.to_canonical());
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn prop_secret_variation_public_invariance() {
        let (base, store, scratch) = temp_sealer_dirs("invariance");
        let key = SealKey::from_secret([0x6e; 32]);
        let mut cas = CasStore::open(&store).unwrap();
        let req = sample_req(1);
        let rdig = request_digest(1000, &req);
        let mut baseline: Option<(usize, Vec<&'static str>, ToyWorkCounters)> = None;
        for variant in 0u8..8 {
            let world = SealedToyWorld::provision_with_seed(
                &key,
                &store,
                &scratch,
                vec![i64::from(variant) * 100, -i64::from(variant), 999],
                vec![0, 1],
                Digest32([variant.wrapping_add(1); 32]),
            )
            .unwrap();
            let out = execute_and_replay_sealed(
                &world,
                &key,
                &mut cas,
                &req,
                rdig,
                Ratio::from_parts(1, 40).unwrap(),
                FamilyDigest(Digest32([0x77; 32])),
                ForestTime::from_micros(1_700_000_000_000_000),
                DeterminismClass::BitwisePortable,
                false,
            )
            .unwrap();
            let shape_len = out.core.to_canonical().len();
            assert_eq!(out.core.disposition, Disposition::Promote);
            assert!(
                scan_bytes_for_canary_digests(&out.core.to_canonical(), &world.canary_digests())
                    .is_empty()
            );
            let tuple = (shape_len, out.progress, out.counters);
            if let Some(ref base_tuple) = baseline {
                assert_eq!(&tuple, base_tuple);
            } else {
                baseline = Some(tuple);
            }
        }
        let _ = fs::remove_dir_all(&base);
    }
}
