# fforest-runtime contract

Status: implemented supervised replicate execution, INV-CX-5 LabRuntime protocol harness,
INV-CX-3 fixed-order determinism & spawn-cost benchmark, and INV-CX-2/INV-CX-4 conformance
slices of BD-072/BD-073/BD-074/BD-075/BD-076.
Layer: S1. Closure: main. The owner remains the only forestry crate with a
direct asupersync dependency.

## Purpose, layer, closure and unlock

Execute pure `fforest-core::kernelctl::Kernel` values in supervised child
regions using exactly `asupersync = "=0.7.0"`, default features disabled,
and `slim-runtime-profile`. The latter enables upstream `runtime-core` and
`native-runtime`; no macros, test-internals, service protocols or alternate
executor are enabled by this crate.

A private native runtime and private `Cx` own scheduling. A successful batch
opens one child region and submits one `spawn_blocking_drained` task per
replicate. Synchronous kernels execute on the native runtime's bounded blocking
pool. No task is created per stand, tree, draw or solver iteration. Runtime
worker and blocking-worker maxima are explicit constructor input; logical
`KernelCtl.now` always comes from the plan, never a clock.

## Ownership and exclusions

### Public API and ownership

- `Runtime::new(workers)` constructs the backend; zero workers is an error.
  Clones share the same parent root. `stats()` reports observed region opens,
  task submissions and successful region closes; it is not a fabricated live
  task count. `is_quiescent()` asks the backend about actual tasks and I/O.
- `ReplicatePlan` carries dense IDs, a seed root, per-replicate logical budget,
  logical time and requested determinism class.
- `run_replicates(&Runtime, &ReplicatePlan, &K, &Input)` clones a clonable kernel
  and input once, then shares them immutably.
- `run_replicates_shared` accepts `Arc<K>` and `Arc<Input>`, so large or
  non-clonable inputs need no contents clone. Both forms require
  `K: Send + Sync + 'static`, `Input: Send + Sync + 'static`, and
  `Out: Send + 'static`. These are safe native task ownership bounds, not a
  requirement for leaked allocations.
- `run_replicates_with_cancel` adds a `BatchCancellation` handle to the shared
  form. The handle is single-use; clones refer to the same batch. Cancelling
  that child leaves the parent available for another run with a fresh handle.
- `Runtime::cancel()` requests actual root shutdown and permanently closes
  new admission. `shutdown(bound)` waits up to a host duration and returns
  the native root's quiescence result and unfinished-resource counts.
  A timeout retains work and is never presented as successful cleanup.
- Deterministic INV-CX-5 `LabRuntime` protocol harness (`pub mod lab`; BD-074):
  - `LabBatchSpec`, `LabBatchReport`, `run_lab_replicates`, `ASUPERSYNC_VERSION`,
    `ASUPERSYNC_PACKAGE_ID`.
  - Runs seeded `asupersync::lab::LabRuntime` schedules (`0..=999`) with mid-unit
    cancellation, explicit child-region close, and direct live-scope/quiescence checks.
  - No `asupersync` type appears in any public signature; production `engine::run_replicates*`
    never imports or calls `lab`.
- Narrow sealer-facing OS boundary APIs (BD-072; LEAD DECISION B3D-WP-02b-04;
  consumer: **BD-081** `fforest-sealer` in layer E):
  - `UnixListener::bind(path: &Path) -> Result<UnixListener, Refusal>` and
    `UnixListener::accept(&self) -> Result<(UnixStream, u32), Refusal>` (reads
    kernel peer UID safely via `asupersync::net::unix::UnixStream::peer_cred`,
    zero `unsafe` in forestry);
  - `UnixStream` implementing `std::io::Read + std::io::Write`;
  - `entropy(buf: &mut [u8]) -> Result<(), Refusal>` (`asupersync::util::OsEntropy`,
    `getrandom`-backed; empty buffer succeeds);
  - `wall_clock() -> ForestTime` (host `SystemTime::now()` as signed `i64` µs);
  - `run_subprocess(program: &Path, args: &[String], cwd: Option<&Path>) -> Result<SubprocessOutput, Refusal>` (shell-free helper invocation for `fforest-cli` → `fforest-ingest` under INV-CX-1, B3D-WP-03-40; maps spawn failures to `FFOREST-REF-553`).
  - `run_subprocess_with_env` accepts the same arguments plus child-only environment overrides. A missing value removes the key. Forest process tests use this to supply a fixture clock and storage marker without changing the parent or inheriting a principal.
  No `asupersync` type appears in any public signature.

All backend types, including contexts, regions, handles and errors, remain
private. Kernels receive only the core `KernelCtl` and its `CancelProbe`.
The runtime does not wrap backend values in `catch_unwind`.

## Public types and formats

### Exact replicate-key format and goldens

`replicate_key(root, ReplicateId(n))` uses BLAKE3 derive-key context
`FFOREST-PHILOX-1/replicate` over exactly 20 bytes:

1. root.seed as u64 little endian;
2. root.kernel as u32 little endian;
3. root.tile as u32 little endian;
4. n as u32 little endian.

There is no version prefix. The first eight digest bytes become the seed and
the next four become the tile, both little endian. The kernel word is retained
from the root. Identity-specific draws are composed only by core
`kernelctl::draw_key`; the runtime has no duplicate draw composition or
mutable RNG stream.

For root `{ seed: 0x0123456789abcdef, kernel: 0x10203040, tile: 0x55667788 }`:

| Replicate | Derived seed | Derived tile | Retained kernel |
|---|---|---|---|
| 0 | `0x181f6c30b7619f9d` | `0x57912d16` | `0x10203040` |
| 1 | `0xc7edb9735f4d2a06` | `0xd18c4e04` | `0x10203040` |
| 2 | `0xfea60f9beebdaa3d` | `0x45f5c93d` | `0x10203040` |
| 3 | `0x5da752e2f6d7af8e` | `0x7f8ac866` | `0x10203040` |

These constants were independently derived with a short-input BLAKE3
compression implementation cross-checked against the standard empty digest
and core's existing named gate seed-root golden. The Rust regression also
reconstructs every fixed-field preimage directly through the admitted core hash.

## Invariants and guards

### Admission, work and publication

Before opening any region, `validate_plan` requires at least one ID, exactly
`0..n-1` in ascending order, and a budget with at least one nonzero dimension.
Invalid plans return catalogue refusal 110/exit 2. A reused cancellation handle
is also a pre-admission usage refusal. A pre-cancelled batch opens no region.

Each submitted task receives its own derived seed, the exact plan time,
requested class and work allowance. The native scheduling budget is infinite;
the forestry budget counts logical stand-years and solver iterations through
the kernel's one core `WorkMeter`. Kernels must charge before work and poll at
bounded step boundaries. The adapter also checks cancellation immediately
before and after the kernel call, and before publishing the complete batch.

Submission stops if cancellation is observed. A cancellation racing backend
admission remains a cancellation result. Every already submitted task is joined
through the drained blocking handle, including its closure and capture
destruction. The child region then closes through the native quiescence
protocol. Joining and closing have no cancellation shortcut.

Join results are consumed in ascending `ReplicateId` order. This prevents an
observed higher-ID failure from cancelling an unobserved lower-ID failure.
Only after all handles retire, the child closes, and the final cancellation gate
passes does the caller receive the complete sorted vector. A cancellation
request accepted before the publication gate suppresses output; a later
request cannot revoke a completed result. No replicate output is written to
a ledger, filesystem, world slab or other durable sink by this crate.

The native child-close notification can precede its worker's remaining
cancellation-dispatch bookkeeping. After `block_on` retires its caller task,
the last active batch holds a short admission gate and waits for the backend's
actual `is_quiescent()` result. A batch finishing while another is active
returns after its own child closes; it never waits for that other batch.
New admission cannot race the otherwise-idle parent's final observation.
Root cancellation and shutdown remain available while the gate is held.

This epilogue has a five-second host-time cleanup bound, separate from every
kernel's logical work budget and time. Exhaustion returns an `IdleDrain`
execution failure, publishes no output, and closes further batch admission
on that parent. It does not turn a false native quiescence result into true,
forcefully drop resources, or claim a completed root shutdown.

A non-cooperative synchronous kernel can keep a drain waiting: the runtime
does not forcibly terminate a closure or silently detach its memory.
`shutdown(bound)` can report that the root is still draining, while the owning
run remains responsible for joining its children.

## Refusals

### Error semantics

`RuntimeRefusal::Plan` preserves usage refusal 110/exit 2.
`Kernel { at, refusal }` preserves the lowest failing kernel's original
catalogue code and exit. `Budget { done }` and `Cancelled { done }` use exit 4
and contain sorted completed IDs only; they never return output values.
Budget exhaustion takes precedence over generic cancellation once all results
are accounted for.

Backend admission, task panic and lifecycle faults are distinct
`Execution { at, stage, message }` values with exit 8. This adds no domain
refusal catalogue row and never disguises a backend fault as a successful or
certified run. Such failures take precedence over domain stops. Submitted
children are still joined; a failed close is reported rather than claiming
quiescence. A task panic is obtained from the backend's task result, with no
forestry unwind wrapper.
`ExecutionStage::IdleDrain` identifies unresolved otherwise-idle parent
bookkeeping after the submitted batch work and child scopes have finished.

## No claims

### Regression coverage and remaining limits

`tests/replicates.rs` covers pre-admission validation, context propagation,
one task per successful replicate, 10,000 distinct keyed streams, exact key
goldens, deliberately reversed completion, equality across one and four
workers, charging before work, lowest-ID refusal selection, discarded partial
outputs, cooperative cancellation at several step boundaries, cancellation
during admission, parent reuse, restart equality, task panic retirement, and
root shutdown with closed future admission.
The immediate-quiescence regression repeats successful and cancelled batches;
the concurrent-batch regression keeps one child blocked until another caller
returns, proving that the idle-parent barrier does not serialize live batches
or wait for unrelated work.

Run the supplied workload with `cargo run -p fforest-runtime --example growth_run`.
Its placement keeps native scheduling dependencies out of pure gym builds.

All 18 native regressions and the supplied 30-year
`fforest-runtime/examples/growth_run.rs` integration passed in
[CI run 46929251949, job 143632885509](https://github.com/Dicklesworthstone/franken_forestry/actions/runs/46929251949/job/143632885509)
at commit `36c74bb5304046dbe84f0d76190d7c92c4a52ee9`. This includes both
previously failing immediate-quiescence cases, repeated success/cancellation
cleanup, and independent concurrent batches. The integration completed 16
replicates of two stands with 200 records each over 30 annual steps; one and
four workers, reversed stand order, and restart produced identical digests.
A 59-stand-year allowance refused the 60-stand-year run without publishing
output. Local compilation was still killed inside the pinned upstream
`asupersync` crate despite disk-backed compiler and cache storage; the cited
CI job supplies the native execution evidence. These results cover the
declared supplied workload and lifecycle regressions, not the full gate family.

This implements the native orchestration, sealer boundary, LabRuntime protocol harness
(BD-074), fixed-order/spawn-cost verification (BD-075), and INV-CX-2/INV-CX-4 conformance
checks (BD-076); GATE-SUB-01 (BD-077) and GATE-LEDGER-01 (BD-078) gate records remain
separate gate beads. Determinism classes are passed unchanged; the kernel and its
evidence remain responsible for satisfying them. Restart repeats the whole
caller-owned plan and input; completed IDs are diagnostic data, not an
incremental checkpoint protocol.

## Stack, lifts and analogues

Uses `asupersync = "=0.7.0"` (default features off, `slim-runtime-profile`; stack row
FF-AS-00) and fforest-core; fforest-growth only as a dev-dependency for the growth_run example.
No lift or analogue row.

## Verbs and gates

Serves no CLI verb. Library: `Runtime`, `ReplicatePlan`, `run_replicates`,
`run_replicates_shared`, `run_replicates_with_cancel`, `lab::{LabBatchSpec, LabBatchReport,
run_lab_replicates}`, plus the narrow BD-081 sealer APIs (`UnixListener`, `UnixStream`,
`entropy`, `wall_clock`); `tests/{replicates,sealer,labruntime_protocol,fixed_order,conformance}.rs`,
`benches/spawn_cost.rs`, `examples/{growth_run,regions,peer_uid}.rs`, and
`e2e/{runtime_graph,labruntime,fixed_order,conformance}.sh` exercise it. The BD-077
GATE-SUB-01 gate will admit FF-AS-00.

## Split or retirement

No split planned through M4 (§31.4). Pure controls, identity draws and work
meters remain in core; no K-layer crate may depend on this runtime.
