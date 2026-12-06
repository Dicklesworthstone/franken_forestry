#![forbid(unsafe_code)]
//! BD-074 INV-CX-5 full `LabRuntime` protocol suite (seeds 0..=999) with real BD-061 CAS
//! and BD-062 `CellJournal` checkpoint commits, crash-point interruption, recovery,
//! restart identity, independent failure classes, harness self-tests, and canonical P-8
//! summary output at `target/labruntime/summary.json`.
//!
//! Placed in `fforest-ledger` tests (which already depends on `fforest-runtime` per
//! `registries/layers.toml`) so zero S1<->S1 layer cycle exists while exercising both
//! `fforest_runtime::lab` (`asupersync =0.7.0`) and real BD-062 `CellJournal::append_observed`.

use fforest_core::canonical::{self, Canonical, Value, obj};
use fforest_core::ids::{Anchor, CELL_PLAN, Digest32, TenantId, WorldKind};
use fforest_core::kernelctl::{
    DeterminismClass, Kernel, KernelCtl, KernelStop, WorkBudget, draw_key,
};
use fforest_core::rand::{PhiloxKey, draw_u64};
use fforest_core::time::{ForestTime, TimeBounds, TimeEvidence, TimeSource};
use fforest_ledger::cas::CasStore;
use fforest_ledger::ledger::store::{
    CellJournal, CommitPoint, StorageModel, StoreOptions,
};
use fforest_ledger::ledger::{CommittedHead, LedgerRecord, RecordKind};
use fforest_runtime::lab::{
    ASUPERSYNC_PACKAGE_ID, ASUPERSYNC_VERSION, LabBatchSpec, run_lab_replicates, self_test,
};
use fforest_runtime::{ReplicateId, ReplicatePlan, RuntimeRefusal};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

const SEED_ROOT: PhiloxKey = PhiloxKey {
    seed: 0x0123_4567_89ab_cdef,
    kernel: 0x1020_3040,
    tile: 0x5566_7788,
};

const REPLICATES: u32 = 16;
const STEPS_PER_REPLICATE: u64 = 8;
const VIRTUAL_WORKERS: usize = 4;
const CHECKPOINT_CUSTOM_KIND: u16 = 74;

const CRASH_POINTS: [CommitPoint; 7] = [
    CommitPoint::CasDurable,
    CommitPoint::FrameAppended,
    CommitPoint::SegmentDirectorySynced,
    CommitPoint::TemporaryHeadSynced,
    CommitPoint::HeadRenamed,
    CommitPoint::HeadDirectorySynced,
    CommitPoint::Acknowledged,
];

fn commit_point_persists_head(point: CommitPoint) -> bool {
    matches!(
        point,
        CommitPoint::HeadRenamed | CommitPoint::HeadDirectorySynced | CommitPoint::Acknowledged
    )
}

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .expect("workspace root")
        .to_path_buf()
}

fn scratch_dir(tag: &str) -> PathBuf {
    static NONCE: AtomicU64 = AtomicU64::new(0);
    let n = NONCE.fetch_add(1, Ordering::Relaxed);
    let dir = repo_root()
        .join("target/labruntime/scratch")
        .join(format!("{tag}-{}-{n}", std::process::id()));
    if dir.exists() {
        let _ = fs::remove_dir_all(&dir);
    }
    fs::create_dir_all(&dir).expect("create scratch dir");
    dir
}

fn scratch_world() -> WorldKind {
    WorldKind::Shadow {
        tenant: TenantId::new("labruntime-scratch").expect("valid scratch tenant"),
    }
}

fn ext4_options() -> StoreOptions {
    StoreOptions {
        storage_model: StorageModel::RecordedExt4LinuxX86_64 {
            evidence: Digest32([0x6d; 32]),
        },
        ..StoreOptions::default()
    }
}

fn recorded_bounds(seq: u64) -> TimeBounds {
    let t = ForestTime::from_micros(1_700_000_000_000_000 + (seq as i64) * 1_000);
    TimeBounds::new(
        t,
        t,
        TimeEvidence {
            source: TimeSource::HostClock,
            receipt: None,
        },
    )
    .expect("valid time bounds")
}

fn make_plan() -> ReplicatePlan {
    ReplicatePlan {
        replicates: (0..REPLICATES).map(ReplicateId).collect(),
        seed_root: SEED_ROOT,
        budget_each: WorkBudget {
            stand_years: 0,
            solver_iters: STEPS_PER_REPLICATE,
        },
        now: ForestTime::from_micros(1_700_000_000_000_000),
        class: DeterminismClass::BitwisePortable,
    }
}

#[derive(Clone)]
struct ToyKernel;

#[derive(Clone, Debug, Eq, PartialEq)]
struct ToyOut {
    seed: PhiloxKey,
    sum: u128,
}

impl Kernel for ToyKernel {
    type Input = u64;
    type Out = ToyOut;

    fn run(&self, ctl: &KernelCtl<'_>, steps: &u64) -> Result<ToyOut, KernelStop> {
        let identity = PhiloxKey {
            seed: 123,
            kernel: 7,
            tile: 456,
        };
        let key = draw_key(&ctl.seed, &identity);
        let mut meter = ctl.meter();
        let mut sum = 0_u128;
        for i in 0..*steps {
            meter.step_solver_iters(1)?;
            sum += u128::from(draw_u64(&key, i));
        }
        meter.checkpoint()?;
        Ok(ToyOut {
            seed: ctl.seed,
            sum,
        })
    }
}

/// Planted defective kernel that drifts between reference and restart (models wall-clock
/// dependence) to prove `detects_replay_mismatch`.
#[derive(Clone)]
struct WallClockDriftKernel {
    epoch: Arc<AtomicU64>,
}

impl Kernel for WallClockDriftKernel {
    type Input = u64;
    type Out = ToyOut;

    fn run(&self, ctl: &KernelCtl<'_>, steps: &u64) -> Result<ToyOut, KernelStop> {
        let mut out = ToyKernel.run(ctl, steps)?;
        let wall = fforest_runtime::wall_clock().as_micros();
        let tick = self.epoch.fetch_add(1, Ordering::AcqRel);
        out.sum = out
            .sum
            .wrapping_add(u128::from(tick))
            .wrapping_add(wall.unsigned_abs() as u128);
        Ok(out)
    }
}

fn outputs_digest(outputs: &[(ReplicateId, ToyOut)]) -> Digest32 {
    let rows: Vec<Value> = outputs
        .iter()
        .map(|(id, out)| {
            obj([
                ("id", Value::Int(i128::from(id.0))),
                ("seed", Value::Int(i128::from(out.seed.seed))),
                ("sum", Value::Str(out.sum.to_string())),
                ("tile", Value::Int(i128::from(out.seed.tile))),
            ])
        })
        .collect();
    let bytes = canonical::encode(&Value::Array(rows)).expect("P-8 encode outputs");
    Digest32::derive("FFOREST-LABRUNTIME-1/output", &bytes)
}

fn encode_completed_ids(done: &[ReplicateId]) -> Vec<u8> {
    let ids: Vec<u64> = done.iter().map(|r| u64::from(r.0)).collect();
    canonical::to_bytes(&ids).expect("P-8 encode completed ids")
}

fn decode_completed_ids(bytes: &[u8]) -> Result<Vec<ReplicateId>, String> {
    let raw: Vec<u64> = canonical::from_bytes(bytes).map_err(|e| e.to_string())?;
    let mut out = Vec::with_capacity(raw.len());
    for v in raw {
        let id = u32::try_from(v).map_err(|_| "replicate id overflow".to_owned())?;
        out.push(ReplicateId(id));
    }
    Ok(out)
}

fn cancel_poll_for_seed(seed: u64) -> u64 {
    let span = u64::from(REPLICATES) * (STEPS_PER_REPLICATE / 2);
    1 + (seed % span.max(1))
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum CheckpointStatus {
    Recovered,
    Lost,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum ReplayStatus {
    Match,
    ProvisionalMismatch,
    NotComparable,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct SeedVerdict {
    seed: u64,
    scopes_live_after_quiescence: usize,
    partial_outputs_published: usize,
    checkpoint: CheckpointStatus,
    uncommitted_heads: usize,
    replay: ReplayStatus,
}

impl SeedVerdict {
    fn passed(&self) -> bool {
        self.scopes_live_after_quiescence == 0
            && self.partial_outputs_published == 0
            && self.checkpoint == CheckpointStatus::Recovered
            && self.uncommitted_heads == 0
            && self.replay == ReplayStatus::Match
    }
}

#[derive(Clone, Copy, Debug, Default)]
struct HarnessInjections {
    leak_scope: bool,
    partial_publish: bool,
    persist_output_to_cas: bool,
    lose_checkpoint_dir_sync: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct SuiteSummary {
    seeds_run: u64,
    leaked_scope_failures: u64,
    first_leaked_scope_seed: Option<u64>,
    partial_output_failures: u64,
    first_partial_output_seed: Option<u64>,
    lost_checkpoint_failures: u64,
    first_lost_checkpoint_seed: Option<u64>,
    provisional_replay_mismatches: u64,
    first_replay_mismatch_seed: Option<u64>,
    not_comparable_replays: u64,
    asupersync_version: String,
    asupersync_package_id: String,
    reference_digest: Digest32,
    checkpoint_cell: String,
    checkpoint_record_kind: String,
}

impl SuiteSummary {
    fn from_verdicts(verdicts: &[SeedVerdict], reference_digest: Digest32) -> Self {
        let mut s = Self {
            seeds_run: verdicts.len() as u64,
            leaked_scope_failures: 0,
            first_leaked_scope_seed: None,
            partial_output_failures: 0,
            first_partial_output_seed: None,
            lost_checkpoint_failures: 0,
            first_lost_checkpoint_seed: None,
            provisional_replay_mismatches: 0,
            first_replay_mismatch_seed: None,
            not_comparable_replays: 0,
            asupersync_version: ASUPERSYNC_VERSION.to_owned(),
            asupersync_package_id: ASUPERSYNC_PACKAGE_ID.to_owned(),
            reference_digest,
            checkpoint_cell: "CELL_PLAN".to_owned(),
            checkpoint_record_kind: format!("Custom({CHECKPOINT_CUSTOM_KIND})"),
        };
        for v in verdicts {
            if v.scopes_live_after_quiescence > 0 {
                s.leaked_scope_failures += 1;
                s.first_leaked_scope_seed.get_or_insert(v.seed);
            }
            if v.partial_outputs_published > 0 {
                s.partial_output_failures += 1;
                s.first_partial_output_seed.get_or_insert(v.seed);
            }
            if v.checkpoint == CheckpointStatus::Lost || v.uncommitted_heads > 0 {
                s.lost_checkpoint_failures += 1;
                s.first_lost_checkpoint_seed.get_or_insert(v.seed);
            }
            match v.replay {
                ReplayStatus::Match => {}
                ReplayStatus::ProvisionalMismatch => {
                    s.provisional_replay_mismatches += 1;
                    s.first_replay_mismatch_seed.get_or_insert(v.seed);
                }
                ReplayStatus::NotComparable => {
                    s.not_comparable_replays += 1;
                }
            }
        }
        s
    }

    fn to_p8_bytes(&self) -> Vec<u8> {
        let opt_u64 = |v: Option<u64>| match v {
            Some(n) => Value::Int(i128::from(n)),
            None => Value::Null,
        };
        let value = obj([
            (
                "asupersync_package_id",
                Value::Str(self.asupersync_package_id.clone()),
            ),
            (
                "asupersync_version",
                Value::Str(self.asupersync_version.clone()),
            ),
            ("checkpoint_cell", Value::Str(self.checkpoint_cell.clone())),
            (
                "checkpoint_record_kind",
                Value::Str(self.checkpoint_record_kind.clone()),
            ),
            (
                "first_leaked_scope_seed",
                opt_u64(self.first_leaked_scope_seed),
            ),
            (
                "first_lost_checkpoint_seed",
                opt_u64(self.first_lost_checkpoint_seed),
            ),
            (
                "first_partial_output_seed",
                opt_u64(self.first_partial_output_seed),
            ),
            (
                "first_replay_mismatch_seed",
                opt_u64(self.first_replay_mismatch_seed),
            ),
            (
                "leaked_scope_failures",
                Value::Int(i128::from(self.leaked_scope_failures)),
            ),
            (
                "lost_checkpoint_failures",
                Value::Int(i128::from(self.lost_checkpoint_failures)),
            ),
            (
                "not_comparable_replays",
                Value::Int(i128::from(self.not_comparable_replays)),
            ),
            (
                "partial_output_failures",
                Value::Int(i128::from(self.partial_output_failures)),
            ),
            (
                "provisional_replay_mismatches",
                Value::Int(i128::from(self.provisional_replay_mismatches)),
            ),
            ("reference_digest", self.reference_digest.to_value()),
            ("seeds_run", Value::Int(i128::from(self.seeds_run))),
        ]);
        canonical::encode(&value).expect("P-8 encode summary")
    }
}

/// Count any leftover uncommitted temporary head files (`head.tmp*`) in `base/ledger/<cell>/`.
fn count_uncommitted_head_temps(base: &Path) -> usize {
    let cell_dir = base.join("ledger").join(CELL_PLAN.get().to_string());
    let Ok(entries) = fs::read_dir(&cell_dir) else {
        return 0;
    };
    entries
        .flatten()
        .filter(|e| {
            let name = e.file_name();
            let s = name.to_string_lossy();
            s.contains(".tmp") || s.starts_with("head.new")
        })
        .count()
}

fn init_journal_genesis(base: &Path) -> CommittedHead {
    let mut journal =
        CellJournal::open(base, CELL_PLAN, scratch_world(), ext4_options()).expect("open journal");
    journal.genesis().expect("genesis head")
}

/// Execute one INV-CX-5 seed against a live BD-061 `CasStore` + BD-062 `CellJournal`
/// under `base`, advancing `prev_head` when the checkpoint commits before `crash_at`.
#[allow(clippy::too_many_arguments)]
fn run_one_seed<K>(
    seed: u64,
    crash_at: Option<CommitPoint>,
    base: &Path,
    prev_head: &mut CommittedHead,
    plan: &ReplicatePlan,
    kernel: Arc<K>,
    input: Arc<u64>,
    reference_ids: &[ReplicateId],
    reference_digest: Digest32,
    inject: HarnessInjections,
) -> SeedVerdict
where
    K: Kernel<Input = u64, Out = ToyOut> + Send + Sync + 'static,
{
    let cancel_spec =
        LabBatchSpec::cancel_at_poll(seed, VIRTUAL_WORKERS, cancel_poll_for_seed(seed));
    let cancelled = match (inject.leak_scope, inject.partial_publish) {
        (false, false) => {
            run_lab_replicates(&cancel_spec, plan, Arc::clone(&kernel), Arc::clone(&input))
        }
        (true, false) => {
            self_test::run_with_leaked_scope(&cancel_spec, plan, Arc::clone(&kernel), Arc::clone(&input))
        }
        (false, true) => {
            self_test::run_with_partial_publish(&cancel_spec, plan, Arc::clone(&kernel), Arc::clone(&input))
        }
        (true, true) => self_test::run_with_leaked_scope_and_partial_publish(
            &cancel_spec,
            plan,
            Arc::clone(&kernel),
            Arc::clone(&input),
        ),
    };

    let done_ids = match &cancelled.result {
        Err(RuntimeRefusal::Cancelled { done }) => done.clone(),
        other => panic!("seed {seed}: expected mid-replicate Cancelled, got {other:?}"),
    };

    // Checkpoint step: write sorted completed IDs to CAS and commit one BD-062 ledger record.
    let mut cas = CasStore::open(base).expect("open CAS");
    let checkpoint_bytes = encode_completed_ids(&done_ids);
    let checkpoint_obj = cas.put_bytes(&checkpoint_bytes).expect("put checkpoint CAS");

    // Self-test defect: if `persist_output_to_cas` is set, write a replicate output blob to
    // CAS before every replicate finishes; our oracle detects any non-checkpoint CAS object!
    let mut persisted_output_blobs = 0_usize;
    if inject.persist_output_to_cas {
        let leaked_blob = format!("leaked-replicate-output-seed-{seed}");
        let leaked_obj = cas.put_bytes(leaked_blob.as_bytes()).expect("put leaked blob");
        if cas.contains(leaked_obj.root).unwrap_or(false) && leaked_obj.root != checkpoint_obj.root
        {
            persisted_output_blobs += 1;
        }
    }

    let expected_head = prev_head.expected();
    let next_seq = prev_head.seq() + 1;
    let next_epoch = prev_head.epoch();
    let prev_digest = prev_head.digest();

    let record = LedgerRecord {
        cell: CELL_PLAN,
        epoch: next_epoch,
        seq: next_seq,
        prev: prev_digest,
        body: checkpoint_obj.root,
        cites: Vec::new(),
        kind: RecordKind::Custom(CHECKPOINT_CUSTOM_KIND),
        author: None,
        recorded: recorded_bounds(next_seq),
    };

    let head_path = base
        .join("ledger")
        .join(CELL_PLAN.get().to_string())
        .join("head");
    let prior_head_bytes = if inject.lose_checkpoint_dir_sync {
        fs::read(&head_path).ok()
    } else {
        None
    };

    let mut journal =
        CellJournal::open(base, CELL_PLAN, scratch_world(), ext4_options()).expect("open journal");
    let append_res = journal.append_observed(
        expected_head,
        &Anchor::default(),
        std::slice::from_ref(&record),
        |_| Ok(()),
        |point| {
            if crash_at == Some(point) {
                Err(io::Error::new(
                    io::ErrorKind::Interrupted,
                    format!("injected INV-CX-5 interrupt at {point:?}"),
                ))
            } else {
                Ok(())
            }
        },
    );

    // Self-test defect: simulate a broken writer that acknowledged without directory fsync
    // by rewinding the on-disk head file back to its pre-commit bytes so recovery observes a
    // lost checkpoint despite the earlier acknowledgement.
    let acked_head = append_res.as_ref().ok().map(|r| r.head);
    if inject.lose_checkpoint_dir_sync {
        if let Some(old_bytes) = prior_head_bytes {
            fs::write(&head_path, old_bytes).expect("rewind head to pre-ack state");
        } else if head_path.exists() {
            let _ = fs::remove_file(&head_path);
        }
    }

    // Reopen fresh journal and run recovery (`BD-062`).
    let mut reopened =
        CellJournal::open(base, CELL_PLAN, scratch_world(), ext4_options()).expect("reopen");
    let recovered = reopened.recover().expect("recover");
    let uncommitted_heads = count_uncommitted_head_temps(base);

    let expect_new_head = match crash_at {
        None => true,
        Some(pt) => commit_point_persists_head(pt),
    };

    let checkpoint_status = if inject.lose_checkpoint_dir_sync {
        // An acked write that disappeared on reopen is a lost checkpoint.
        if (acked_head.is_some() && recovered != acked_head) || recovered.is_none() {
            CheckpointStatus::Lost
        } else {
            CheckpointStatus::Recovered
        }
    } else if expect_new_head {
        match recovered {
            Some(head) if head.seq() == next_seq && head.digest() != prev_head.digest() => {
                let recs = reopened.records().expect("read committed records");
                let last = recs.last().expect("committed checkpoint record");
                let cas_ro = CasStore::open(base).expect("reopen CAS");
                let body_bytes = cas_ro.get(last.body, 1024 * 1024).expect("read body");
                let decoded = decode_completed_ids(&body_bytes).expect("decode completed ids");
                let subset_ok = decoded.iter().all(|id| reference_ids.contains(id));
                let sorted_ok = decoded.windows(2).all(|w| w[0] < w[1]);
                if last.body == checkpoint_obj.root && decoded == done_ids && subset_ok && sorted_ok
                {
                    *prev_head = head;
                    CheckpointStatus::Recovered
                } else {
                    CheckpointStatus::Lost
                }
            }
            _ => CheckpointStatus::Lost,
        }
    } else {
        // Interrupt before HeadRenamed must recover the exact previous committed head.
        if recovered == Some(*prev_head) {
            CheckpointStatus::Recovered
        } else {
            CheckpointStatus::Lost
        }
    };

    // Restart: rerun the entire plan uninterrupted under the same LabRuntime seed.
    let restart = run_lab_replicates(
        &LabBatchSpec::uninterrupted(seed, VIRTUAL_WORKERS),
        plan,
        Arc::clone(&kernel),
        Arc::clone(&input),
    );

    let scopes_live =
        cancelled.scopes_live_after_quiescence + restart.scopes_live_after_quiescence;
    let partial_outputs =
        cancelled.partial_outputs_published + restart.partial_outputs_published + persisted_output_blobs;

    // A lost checkpoint never suppresses scope/output reporting, and marks replay
    // `NotComparable` rather than hiding or misclassifying it as a determinism mismatch.
    let replay_status = if checkpoint_status == CheckpointStatus::Lost {
        ReplayStatus::NotComparable
    } else {
        match &restart.result {
            Ok(outputs) => {
                let ids: Vec<ReplicateId> = outputs.iter().map(|(id, _)| *id).collect();
                if ids == reference_ids && outputs_digest(outputs) == reference_digest {
                    ReplayStatus::Match
                } else {
                    ReplayStatus::ProvisionalMismatch
                }
            }
            Err(_) => ReplayStatus::ProvisionalMismatch,
        }
    };

    SeedVerdict {
        seed,
        scopes_live_after_quiescence: scopes_live,
        partial_outputs_published: partial_outputs,
        checkpoint: checkpoint_status,
        uncommitted_heads,
        replay: replay_status,
    }
}

fn compute_reference(plan: &ReplicatePlan) -> (Vec<ReplicateId>, Digest32) {
    let report = run_lab_replicates(
        &LabBatchSpec::uninterrupted(0, VIRTUAL_WORKERS),
        plan,
        Arc::new(ToyKernel),
        Arc::new(STEPS_PER_REPLICATE),
    );
    assert_eq!(report.scopes_live_after_quiescence, 0);
    assert!(report.quiescent);
    let outputs = report.result.expect("reference run succeeds");
    let ids = outputs.iter().map(|(id, _)| *id).collect();
    let digest = outputs_digest(&outputs);
    (ids, digest)
}

mod labruntime {
    use super::*;

    #[test]
    fn protocol_seeds_0_999() {
        if !cfg!(all(target_os = "linux", target_arch = "x86_64")) {
            // StorageModel::RecordedExt4LinuxX86_64 requires Linux x86_64 ext4; on rch workers
            // this always executes in full.
            panic!("BD-074 full ledger protocol must run on Linux x86_64 ext4");
        }
        let plan = make_plan();
        let (reference_ids, reference_digest) = compute_reference(&plan);
        let kernel = Arc::new(ToyKernel);
        let input = Arc::new(STEPS_PER_REPLICATE);

        let base = scratch_dir("seeds-0-999");
        let mut prev_head = init_journal_genesis(&base);
        let mut verdicts = Vec::with_capacity(1_000);

        for seed in 0_u64..1_000 {
            let crash = Some(CRASH_POINTS[(seed as usize) % CRASH_POINTS.len()]);
            let verdict = run_one_seed(
                seed,
                crash,
                &base,
                &mut prev_head,
                &plan,
                Arc::clone(&kernel),
                Arc::clone(&input),
                &reference_ids,
                reference_digest,
                HarnessInjections::default(),
            );
            verdicts.push(verdict);
        }

        let summary = SuiteSummary::from_verdicts(&verdicts, reference_digest);
        let summary_bytes = summary.to_p8_bytes();
        let summary_path = repo_root().join("target/labruntime/summary.json");
        fs::create_dir_all(summary_path.parent().expect("parent")).expect("mkdir summary");
        fs::write(&summary_path, &summary_bytes).expect("write summary.json");
        let _ = fs::remove_dir_all(&base);

        assert_eq!(summary.seeds_run, 1_000);
        assert_eq!(summary.leaked_scope_failures, 0, "{summary:?}");
        assert_eq!(summary.partial_output_failures, 0, "{summary:?}");
        assert_eq!(summary.lost_checkpoint_failures, 0, "{summary:?}");
        assert_eq!(summary.provisional_replay_mismatches, 0, "{summary:?}");
        assert_eq!(summary.not_comparable_replays, 0, "{summary:?}");
        assert!(verdicts.iter().all(SeedVerdict::passed));
        assert!(
            prev_head.seq() >= 400,
            "post-rename crash points across 1,000 seeds must advance committed checkpoints"
        );
    }

    #[test]
    fn detects_leaked_scope() {
        let plan = make_plan();
        let (reference_ids, reference_digest) = compute_reference(&plan);
        let base = scratch_dir("selftest-leak");
        let mut prev_head = init_journal_genesis(&base);
        let v = run_one_seed(
            7,
            None,
            &base,
            &mut prev_head,
            &plan,
            Arc::new(ToyKernel),
            Arc::new(STEPS_PER_REPLICATE),
            &reference_ids,
            reference_digest,
            HarnessInjections {
                leak_scope: true,
                ..HarnessInjections::default()
            },
        );
        let _ = fs::remove_dir_all(&base);
        assert!(v.scopes_live_after_quiescence > 0);
        assert_eq!(v.partial_outputs_published, 0);
        assert_eq!(v.checkpoint, CheckpointStatus::Recovered);
        assert_eq!(v.replay, ReplayStatus::Match);
    }

    #[test]
    fn detects_partial_publish() {
        let plan = make_plan();
        let (reference_ids, reference_digest) = compute_reference(&plan);
        let base = scratch_dir("selftest-partial");
        let mut prev_head = init_journal_genesis(&base);
        let v = run_one_seed(
            11,
            None,
            &base,
            &mut prev_head,
            &plan,
            Arc::new(ToyKernel),
            Arc::new(STEPS_PER_REPLICATE),
            &reference_ids,
            reference_digest,
            HarnessInjections {
                partial_publish: true,
                ..HarnessInjections::default()
            },
        );
        let _ = fs::remove_dir_all(&base);
        assert_eq!(v.scopes_live_after_quiescence, 0);
        assert!(v.partial_outputs_published > 0);
        assert_eq!(v.checkpoint, CheckpointStatus::Recovered);
        assert_eq!(v.replay, ReplayStatus::Match);
    }

    #[test]
    fn detects_lost_checkpoint() {
        let plan = make_plan();
        let (reference_ids, reference_digest) = compute_reference(&plan);
        let base = scratch_dir("selftest-lost-ckpt");
        let mut prev_head = init_journal_genesis(&base);
        let v = run_one_seed(
            13,
            None,
            &base,
            &mut prev_head,
            &plan,
            Arc::new(ToyKernel),
            Arc::new(STEPS_PER_REPLICATE),
            &reference_ids,
            reference_digest,
            HarnessInjections {
                lose_checkpoint_dir_sync: true,
                ..HarnessInjections::default()
            },
        );
        let _ = fs::remove_dir_all(&base);
        assert_eq!(v.scopes_live_after_quiescence, 0);
        assert_eq!(v.partial_outputs_published, 0);
        assert_eq!(v.checkpoint, CheckpointStatus::Lost);
        assert_eq!(v.replay, ReplayStatus::NotComparable);
    }

    #[test]
    fn detects_persisted_output() {
        let plan = make_plan();
        let (reference_ids, reference_digest) = compute_reference(&plan);
        let base = scratch_dir("selftest-persisted-out");
        let mut prev_head = init_journal_genesis(&base);
        let v = run_one_seed(
            17,
            None,
            &base,
            &mut prev_head,
            &plan,
            Arc::new(ToyKernel),
            Arc::new(STEPS_PER_REPLICATE),
            &reference_ids,
            reference_digest,
            HarnessInjections {
                persist_output_to_cas: true,
                ..HarnessInjections::default()
            },
        );
        let _ = fs::remove_dir_all(&base);
        assert_eq!(v.scopes_live_after_quiescence, 0);
        assert!(v.partial_outputs_published > 0);
        assert_eq!(v.checkpoint, CheckpointStatus::Recovered);
    }

    #[test]
    fn checkpoint_record_body() {
        let plan = make_plan();
        let (reference_ids, reference_digest) = compute_reference(&plan);
        let base = scratch_dir("selftest-ckpt-body");
        let mut prev_head = init_journal_genesis(&base);

        let v = run_one_seed(
            23,
            None,
            &base,
            &mut prev_head,
            &plan,
            Arc::new(ToyKernel),
            Arc::new(STEPS_PER_REPLICATE),
            &reference_ids,
            reference_digest,
            HarnessInjections::default(),
        );
        assert!(v.passed());
        let journal =
            CellJournal::open(&base, CELL_PLAN, scratch_world(), ext4_options()).expect("open");
        let records = journal.records().expect("records");
        assert_eq!(records.len(), 1);
        assert_eq!(records[0].kind, RecordKind::Custom(CHECKPOINT_CUSTOM_KIND));

        let cas = CasStore::open(&base).expect("cas");
        let bytes = cas.get(records[0].body, 1024 * 1024).expect("cas get");
        let decoded = decode_completed_ids(&bytes).expect("decode ids");
        assert!(decoded.windows(2).all(|w| w[0] < w[1]));
        assert!(decoded.iter().all(|id| reference_ids.contains(id)));
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn interrupt_each_crash_point() {
        let plan = make_plan();
        let (reference_ids, reference_digest) = compute_reference(&plan);
        let kernel = Arc::new(ToyKernel);
        let input = Arc::new(STEPS_PER_REPLICATE);

        for (idx, &point) in CRASH_POINTS.iter().enumerate() {
            let base = scratch_dir(&format!("selftest-crash-{idx}"));
            let mut prev_head = init_journal_genesis(&base);
            // First commit a baseline checkpoint so pre-rename crashes have a real prior head.
            let base_v = run_one_seed(
                100 + idx as u64,
                None,
                &base,
                &mut prev_head,
                &plan,
                Arc::clone(&kernel),
                Arc::clone(&input),
                &reference_ids,
                reference_digest,
                HarnessInjections::default(),
            );
            assert!(base_v.passed());
            let before = prev_head;

            let crash_v = run_one_seed(
                200 + idx as u64,
                Some(point),
                &base,
                &mut prev_head,
                &plan,
                Arc::clone(&kernel),
                Arc::clone(&input),
                &reference_ids,
                reference_digest,
                HarnessInjections::default(),
            );
            let _ = fs::remove_dir_all(&base);
            assert!(
                crash_v.passed(),
                "crash point {point:?} failed recovery: {crash_v:?}"
            );
            if commit_point_persists_head(point) {
                assert_eq!(prev_head.seq(), before.seq() + 1);
            } else {
                assert_eq!(prev_head, before);
            }
        }
    }

    #[test]
    fn detects_replay_mismatch() {
        let plan = make_plan();
        let (reference_ids, reference_digest) = compute_reference(&plan);
        let base = scratch_dir("selftest-replay-mismatch");
        let mut prev_head = init_journal_genesis(&base);
        let drift = Arc::new(WallClockDriftKernel {
            epoch: Arc::new(AtomicU64::new(1)),
        });

        let v = run_one_seed(
            29,
            None,
            &base,
            &mut prev_head,
            &plan,
            drift,
            Arc::new(STEPS_PER_REPLICATE),
            &reference_ids,
            reference_digest,
            HarnessInjections::default(),
        );
        let _ = fs::remove_dir_all(&base);
        assert_eq!(v.scopes_live_after_quiescence, 0);
        assert_eq!(v.partial_outputs_published, 0);
        assert_eq!(v.checkpoint, CheckpointStatus::Recovered);
        assert_eq!(v.replay, ReplayStatus::ProvisionalMismatch);
    }

    #[test]
    fn classes_independent() {
        let plan = make_plan();
        let (reference_ids, reference_digest) = compute_reference(&plan);
        let base = scratch_dir("selftest-independent");
        let mut prev_head = init_journal_genesis(&base);
        let drift = Arc::new(WallClockDriftKernel {
            epoch: Arc::new(AtomicU64::new(1)),
        });

        // Plant BOTH a leaked scope and a replay mismatch simultaneously: both classes
        // must surface independently.
        let v1 = run_one_seed(
            31,
            None,
            &base,
            &mut prev_head,
            &plan,
            drift,
            Arc::new(STEPS_PER_REPLICATE),
            &reference_ids,
            reference_digest,
            HarnessInjections {
                leak_scope: true,
                ..HarnessInjections::default()
            },
        );
        assert!(v1.scopes_live_after_quiescence > 0);
        assert_eq!(v1.checkpoint, CheckpointStatus::Recovered);
        assert_eq!(v1.replay, ReplayStatus::ProvisionalMismatch);

        // Plant BOTH a lost checkpoint and a leaked scope: leak still reported, replay
        // marked NotComparable rather than hidden or conflated.
        let v2 = run_one_seed(
            37,
            None,
            &base,
            &mut prev_head,
            &plan,
            Arc::new(ToyKernel),
            Arc::new(STEPS_PER_REPLICATE),
            &reference_ids,
            reference_digest,
            HarnessInjections {
                leak_scope: true,
                lose_checkpoint_dir_sync: true,
                ..HarnessInjections::default()
            },
        );
        let _ = fs::remove_dir_all(&base);
        assert!(v2.scopes_live_after_quiescence > 0);
        assert_eq!(v2.checkpoint, CheckpointStatus::Lost);
        assert_eq!(v2.replay, ReplayStatus::NotComparable);
    }

    #[test]
    fn summary_p8() {
        let plan = make_plan();
        let (_, reference_digest) = compute_reference(&plan);
        let verdicts = vec![
            SeedVerdict {
                seed: 0,
                scopes_live_after_quiescence: 0,
                partial_outputs_published: 0,
                checkpoint: CheckpointStatus::Recovered,
                uncommitted_heads: 0,
                replay: ReplayStatus::Match,
            },
            SeedVerdict {
                seed: 1,
                scopes_live_after_quiescence: 0,
                partial_outputs_published: 0,
                checkpoint: CheckpointStatus::Recovered,
                uncommitted_heads: 0,
                replay: ReplayStatus::Match,
            },
        ];
        let s1 = SuiteSummary::from_verdicts(&verdicts, reference_digest);
        let s2 = SuiteSummary::from_verdicts(&verdicts, reference_digest);
        let b1 = s1.to_p8_bytes();
        let b2 = s2.to_p8_bytes();
        assert_eq!(b1, b2, "summary P-8 bytes must be stable across reruns");
        let decoded = canonical::decode(&b1).expect("canonical P-8 decodes");
        let reencoded = canonical::encode(&decoded).expect("re-encodes");
        assert_eq!(b1, reencoded, "summary must be canonical P-8");
        assert_eq!(
            Digest32::derive("FFOREST-LABRUNTIME-1/summary", &b1),
            Digest32::derive("FFOREST-LABRUNTIME-1/summary", &b2)
        );
    }
}
