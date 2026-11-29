# R5: asupersync and Franken-suite inventory for FrankenForestry

Date: 2026-11-27. Scope: read-only survey of `~/projects/asupersync` and 38 sibling repos, plus `frankensim`, `franken_mining` and `franken_accounting` as references. Nothing outside `franken_forestry/planning/research/` was modified.

**Evidence labels used below**

- **FACT**: I read it in source, a manifest, a lockfile, git output or a command result.
- **README-CLAIM**: the repo says this about itself. I did not verify it.
- **PLAN-CLAIM**: another repo's plan says this. I did not verify it.
- **INFERENCE**: my reasoning from the facts.
- **REC**: a recommendation for FrankenForestry.

Maturity words are mine. They summarise the repo's own status text and the code I saw.

---

## 0. Bottom line

1. **asupersync is the only async runtime in the suite, and it is pre-1.0.**
   - FACT: version 0.7.0, released 2026-11-21. The working tree is at `v0.7.0-197-g9c64d5d89`.
   - FACT: its tracker has 722 open, 206 in-progress and 31 blocked beads (90 of the open or in-progress ones are P0).
   - README-CLAIM: it is not production-ready "in the sense tokio is", and no independent production user is known.
2. **FrankenMining's asupersync pin is intent only.**
   - FACT: `franken_mining/Cargo.lock` contains no asupersync and no suite crate. Its only external crate is `lz4_flex`.
   - FACT: `fmine-runtime` describes itself as "the compile-time half. asupersync is not a dependency yet, so no region here runs, supervises or cancels anything."
   - So the `=0.5.0` pin in `franken-stack.lock` has never been linked.
3. **The suite is split across five asupersync versions.**
   - FACT: the lockfiles resolve 0.3.10, 0.5.0, 0.6.0, 0.6.2 and 0.7.0.
   - FACT: `frankensim` and `franken_node` each link more than one copy.
   - FACT: 0.5.0 contains a capability escalation that 0.6.0 fixed: a restricted `Cx` could open a child region and get back `Cx<cap::All>`. FrankenMining's plan calls this defect S3(a).
   - REC: FrankenForestry should start on 0.7.0.
4. **asupersync suits forestry orchestration, not inner loops.**
   - It is fit for orchestration, supervision, cancellation, Monte Carlo fan-out and protocol-level deterministic testing.
   - It is not fit for running each tree-, stand- or agent-step as a task. README-CLAIM: spawn+join costs 4.4–10.7 µs, 12–23× tokio.
   - Simulation determinism has to come from keyed RNG streams and fixed-order reductions in domain code. The scheduler cannot supply it.
5. **Usable at M0, in this order:**
   - asupersync 0.7.0 with `franken-kernel`, `franken-evidence` and `franken-decision` at the same release;
   - frankensqlite as a projection store;
   - frankenscipy with asupersync features off;
   - lifted pieces of frankensim: Philox RNG, e-processes, VOI, UQ;
   - patterns from robotics, chemistry, frankenlife, distributor, textiles, mining and accounting.
6. **Defer or avoid everything else, including all seven empty or plan-only repos.**
7. **No geospatial substrate exists anywhere in the suite.** I found no projection/CRS, polygon-overlay, raster or LiDAR crate among the 38 repos. Forestry needs all of these.

---

## 1. Summary table

Consume-how:

- **PIN**: exact-version dependency.
- **PIN-dev**: test or oracle use only.
- **LIFT**: copy the code with a provenance header and a golden test.
- **PATTERN**: copy the design, not the code.
- **AVOID**: no dependency now.

| Repo | Purpose | Maturity (honest) | Concrete forestry use | Consume-how |
|---|---|---|---|---|
| asupersync | Structured-concurrency async runtime with lab runtime | 0.7.0, pre-1.0; ~930 open or in-progress beads; README says not tokio-grade | Daemon, session owner, Monte Carlo orchestration, supervision, lab tests of protocols | **PIN =0.7.0**, default-features off, one adapter crate |
| frankensqlite | Ground-up SQLite with MVCC concurrent writers (`fsqlite`) | 0.5.1; 11,577 commits; README: hybrid, compat pager path live, native/ECS path partial | Local projection store for stands, plots, contracts, tickets; R-tree for stand bounding boxes | **PIN** (projection only, not authority) |
| frankensearch | Two-tier hybrid local search, `fsfs` CLI | facade 0.8.0; on asupersync 0.6.2 | Search over deeds, timber-sale contracts, cruise reports | AVOID at M0; PIN later after it moves to 0.7.0 |
| frankentui | TUI framework (`ftui`) | 0.11.1; README: no stable API | Operator console for sims and the work queue | AVOID at M0; PIN later |
| fastmcp_rust | MCP server framework | 0.14.0; README: "Early Development", 2026-07-28 protocol incomplete and unverified; own toolchain; asupersync 0.6.2 | Agent interface to the OS of record | AVOID in process; subprocess later |
| franken_numpy | NumPy port | 0.6.0; README claims 499/499 `numpy.__all__` names | Oracle for array math; `.npy` IO for model fixtures | PIN-dev |
| frankenpandas | pandas port | 0.7.1; no decimal dtype; datetime as Int64 ns | Analysis tables (cruise summaries) in tooling, not the ledger | AVOID in core; PIN-dev possible |
| frankenscipy | SciPy port | 0.5.1, pre-1.0, CPU only, no BLAS; 1,498 of 1,538 symbols declared; known gaps | Stats (volume and biomass regressions), interpolation, KD-trees, optimizers | **PIN**, asupersync features off |
| frankenjax | JAX port | 0.1.0, no tags; CPU only; "jit" is interpretation | Autodiff for calibrating growth models | AVOID at M0; later `fj-core`/`fj-lax`/`fj-ad` only |
| frankensympy | SymPy port | No version; README: "pre-certification", all gates open | Build-time derivation checks for growth/taper equations | PIN-dev or AVOID |
| frankengraphdb | Graph database (GQL/Cypher) | 34 crates; README in present tense describing 1.0; single-leader; asupersync 0.6.0 by git | Ownership, easement and chain-of-title graph | AVOID as authority; optional projection later |
| franken_networkx | NetworkX port | 0.4.1 on PyPI with wheels; README claims 4,129/4,129 paths | Haul-road routing; stand adjacency for green-up/adjacency harvest constraints | PIN at M1 (no asupersync feature) |
| frankentorch | PyTorch port | 0.1.0; PLAN-CLAIM: CPU only, no PPO, no vmap | Small learned models; gradient oracle | AVOID for RL; PIN-dev possible |
| frankenredis | Clean-room Redis 7.2.4 | 0.3.0; README FAQ: production-ready? "No" | None needed | AVOID |
| franken_ocr | Pure-Rust CPU OCR | 0.10.0; own toolchain; asupersync 0.5.0; README: hard-page tail remains | Ingest scanned deeds, old cruise sheets, scale tickets | AVOID in process; subprocess at ingest |
| franken_markdown | Markdown to HTML/PDF/WASM | 0.9.0 on crates.io; asupersync 0.6.2 | Appraisal and cruise report rendering | Subprocess later |
| franken_drone_geometry_reconstruction | Drone photogrammetry | 0.0.1; README: custody through reprojection works; no bundle adjustment or reconstruction | UAV canopy and stand surveys (future) | AVOID |
| franken_threed | Three.js port | README: "Phase 0/1… no speedup has been measured" | 3D stand visualisation | AVOID |
| franken_distributor | Distributor OS of record | M0/M−1 walking skeleton; 50 commits since 2026-11-26 | Analogous OS-of-record patterns (money, evidence log, synthetic world) | PATTERN |
| franken_railroads | Empty: research prompt and result only | No code, no git | Rail haul of logs and lumber (future) | AVOID |
| franken_chemistry | Planning only; contains the gym design B3 | No code | Gym/arena design | PATTERN |
| franken_concrete | Empty: prompt and result | No code | None | AVOID |
| franken_textiles | Textile/garment CAD | Every crate has code; many verbs run | Lift-header, golden-hash and budget-overrun discipline | PATTERN |
| franken_surveillance_system | Video surveillance | README: "Unqualified reference implementation" | Trail-camera and fire-lookout media custody (future) | AVOID (PATTERN: anchors) |
| franken_agent_detection | Detects coding agents, parses their sessions | v0.4.1 | Dev tooling only | AVOID |
| franken_lean | Lean 4 reimplementation | README in present tense describing 1.0 | Formal anchors for ledger invariants (future) | AVOID |
| franken_engine | JS/TS extension runtime | v0.2.0; README: "research-grade"; own toolchain | User-scripted policies (future) | AVOID |
| franken_node | Trust-native JS runtime | v0.2.0; links three asupersync copies | None | AVOID |
| franken_nlp | Single-model CPU NLP | README in present tense describing 1.0 | Contract clause extraction (future) | AVOID |
| franken_robotics | Robotics simulator, gym (Cortex), arena | M0 under construction; README: no physics step, no training run yet | VecEnv and Arena rules for the forestry gym | PATTERN |
| franken_waste_management | Empty: prompt and result | No code | None | AVOID |
| franken_oil_refining | Empty planning scaffold | No code | None | AVOID |
| franken_pipelines | Empty: prompt and result | No code | None | AVOID |
| franken_aggregates | Empty: two prompts, two results | No code | None | AVOID |
| franken_trends | Google Trends client | 25 commits; README: "Early development" | Housing-demand signals | AVOID |
| frankenlife | Artificial-life lab | Foundations FL-001 to FL-031; 4,096-organism preset; asupersync 0.6.2 by git | Session owner, command book, checkpoint and fork for multi-decade sims | PATTERN (LIFT candidate) |
| frankengit | Git server | README: pre-release, "not yet a general-purpose Git server" | None | AVOID |
| franken_whisper | ASR with diarisation | 0.12.1; asupersync 0.5.0; single machine | Transcribe forester and operator interviews, field voice notes | Subprocess later |
| franken_manim | Math animation engine | 0.5.0; README describes 1.0 target; 38.2% of the 3b1b corpus completes | Explainer videos | AVOID |
| frankensim (extra) | Simulation substrate, 174 native crates | Registry: 27 capabilities, 10 at L1, 17 at L2, none at L3 or above | Philox RNG, e-processes, VOI, UQ, assimilation, BO, evidence types | **LIFT** selected crates |
| franken_accounting (extra) | Accounting OS of record | On asupersync 0.5.0 by git; mining consumes it as a subprocess | General ledger for timber revenue, depletion, cost basis | Subprocess (mining precedent) |

---

## 2. asupersync

### 2.1 Identity and versions (FACT)

**Package**

- `asupersync` 0.7.0, edition 2024.
- Licence `LicenseRef-MIT-OpenAI-Anthropic-Rider`.
- `rust-toolchain.toml` pins `nightly-2026-08-31`. README-CLAIM: the stable floor is 1.95, but `?` on `Outcome` (feature `nightly-outcome-try`) is inactive on stable.

**Workspace members:** `asupersync-macros`, `asupersync-browser-core`, `asupersync-tokio-compat`, `asupersync-zstd`, `conformance`, `franken_kernel`, `franken_evidence`, `franken_decision`, `frankenlab`, `drop_unwrap_finder`.

**Release dates (CHANGELOG)**

| Version | Date |
|---|---|
| v0.5.0 | 2026-09-12 |
| v0.6.0 | 2026-11-01 |
| v0.6.2 | 2026-11-03 |
| v0.7.0 | 2026-11-21 |

**Semver policy:** breaking changes ship in `0.(x+1).0`.

- The v0.7.0 entry says a rustdoc-JSON diff against v0.6.2 found "zero removed public items". The minor version was bumped only because nine public types lost `UnwindSafe`/`RefUnwindSafe`.
- v0.6.0 lists six source-breaking changes. Change 2 matters most: `ChildRegion`/`ChildRegionOpening` became generic over the opener's capability set. The entry explains why: "Before, a restricted context such as `Cx<cap::None>` could open a child region and get back a `Cx<cap::All>`… that was the escalation" (`05f6ab6c6`, `asupersync-cwxavr`, GitHub #77).

**Downstream guidance**

- README-CLAIM: depend on crates.io `asupersync = "0.7.0"`. Git main carries unreleased work.
- FACT: frankensqlite's manifest comment states the house pattern. `default-features = false` drops the proc-macro and runtime extras, and "local asupersync development belongs in an uncommitted Cargo patch/config override."

### 2.2 Core model (README-CLAIM unless marked)

**Regions**

- Every task belongs to a region. Regions form a tree, and closing a region waits for quiescence: children finish, finalisers run, obligations resolve.
- Tasks spawned through a `RuntimeHandle` land in the root region. `#[main]` drains the root on exit (`drain_ms`, default 2000).
- APIs: `cx.spawn`, `cx.spawn_in(&scope)`, `JoinSet::new(&scope)`, `cx.scope_with_budget(...)`, and `fiber::scope`. Fibers are borrow-safe and run concurrently on one thread, not in parallel.

**Cancellation protocol**

- States: Running → CancelRequested → Cancelling → Finalizing → Completed(Cancelled).
- Cancellation is cooperative. It takes effect only at `cx.checkpoint()` or a cancel-aware await. A task that never reaches either is never stopped and holds its region open.
- Cleanup budgets are advisory on the production runtime. `Runtime::shutdown_timeout` bounds only the caller's wait.
- `CancelKind` values are User, Timeout, Deadline, PollQuota, CostBudget, FailFast, RaceLost, ParentCancelled, ResourceUnavailable, Shutdown and LinkedExit, ordered by severity.
- Related tools: `cx.masked` for critical sections, `spawn_blocking_drained`, and `race!`, which drains its losers.

**Outcome** has four values, Ok, Err, Cancelled(reason) and Panicked, in a severity lattice Ok < Err < Cancelled < Panicked.

**Obligations**

- SendPermit, Ack and Lease. A region cannot close while any are unresolved.
- Channels are two-phase: `tx.reserve(&cx).await?.send(v)`. Semaphore permits are obligations too.
- Session permits and DB transaction tokens are standalone `ObligationToken<K>`, which the oracles cannot see.
- On a leak, `ObligationLeakResponse` is one of Panic, Log, Silent or Recover.

**Budget**

- Fields: `deadline: Option<Time>`, `poll_quota: u32`, `cost_quota: Option<u64>`, `priority: u8`.
- `meet` takes the componentwise minimum, except priority, which takes the maximum. Budgets therefore only tighten as they flow down the tree.

**Capabilities**

- `Cx` gates spawn, time, trace and entropy (`cx.now()`, `cx.random_u64()`).
- README-CLAIM: most public IO entry points (`TcpStream::connect`, `File::open`) take no `Cx` and check no capability. This is tracked as `asupersync-issue65-criticisms-kpmoy5.5`. The runtime refuses such a call with ASUP-E009 when the task's context lacks IO.

**Time** (FACT, `src/types/id.rs`): `Time(u64)` counts nanoseconds since the epoch. It is wall time in production and virtual time in the lab. A u64 of nanoseconds spans about 584 years.

### 2.3 LabRuntime (FACT from `src/lab/config.rs` and `TESTING_FOR_AGENTS.md`)

**`LabConfig` fields**

- `seed` and `entropy_seed`, which can be decoupled.
- `worker_count`: "This does not spawn threads; it controls deterministic multi-worker simulation."
- `panic_on_obligation_leak`, `trace_capacity`.
- `futurelock_max_idle_steps`, `panic_on_futurelock`.
- `max_steps`, `chaos`, `replay_recording`.
- `auto_advance_time`: "a 24-hour wall-clock scenario completes in <1 second of real time".
- `enable_cancellation_oracle`, `oracle_selection`.
- `LabConfig::from_time` is deprecated as non-replayable.

**Chaos** (`ChaosConfig`): probabilities for cancellation, delay (with a range), IO errors (with kinds), wakeup storms and budget exhaustion. Presets `with_light_chaos()` (CI) and `with_heavy_chaos()`.

**Determinism tooling**

- `assert_deterministic_for_seeds` runs each seed twice and fails with `[ASUP-E403]` at the first divergent event. Its checklist hints are ambient-clock, ambient-entropy, scheduler-ordering, user-trace and trace-length.
- `#[lab_test(seeds = 1..5)]` writes crashpacks on failure.
- `dual_run.rs` supports lab-versus-live differential testing through a `DualRunScenarioSpec` with a `SeedPlan`.
- Other modules: snapshot/restore, schedule minimiser, LDFI, exact DPOR and an explorer.

**Scenario YAML:** `frankenlab run|explore|replay` reads it. The module doc warns: "Parsing a field does not by itself mean that the current runner gives that field a simulated runtime effect."

**README-CLAIMs about limits**

- Exploration is DPOR-style with Mazurkiewicz/Foata deduplication. It does not backtrack exact prefixes and claims no completeness.
- Of 24 oracles, 12 receive events. The rest (channel atomicity, waker dedup, the actor oracles) report passed without being fed (`asupersync-52hxjz`).
- The adaptive UCB1 selector does not run in the lab, so a lab replay does not reproduce production arm choices.
- Use `util::DetHashMap` rather than std `HashMap`.

### 2.4 Actors, supervision, combinators (README-CLAIM)

- **Actors:** `spawn_gen_server`, `spawn_actor`, `spawn_supervised_actor`, `monitor`, `link`, `link_trapping`.
- **Spork supervision:** `CompiledSupervisor::bind_managed` supports one_for_one, one_for_all and rest_for_one, with an intensity/backoff policy.
  - FACT: v0.6.0 added `restart_storm_detected` to `ManagedSupervisorReport`.
  - Name leases are drop-bomb tokens that region close does not check.
- **Combinators:** quorum, hedge, first_ok, pipeline, `map_reduce` (with `MapReduceLimits`), circuit_breaker, bulkhead, rate_limit, bracket, retry, retry_scoped.

### 2.5 Networking and IO (README-CLAIM)

- **Complete or near-complete:** TCP; HTTP/1.1 and HTTP/2 client and server; TLS via rustls/ring; DNS and UDP.
- **Partial:** WebSocket conformance; QUIC and HTTP/3; the browser WASM edition. Phase 2 IO is partial and the BSD/Windows reactors are narrower.
- **Database and messaging clients:** SQLite (rusqlite on the blocking pool); PostgreSQL and MySQL wire clients; Kafka through rdkafka.
- **Transfer and distribution:** RaptorQ; ATP file transfer; a remote runtime over mTLS; `VirtualTcp` for the lab.
- **Time types:** `UtcTimestamp` covers years 0000–9999 with no leap seconds.
- **Default build:** the production dependency graph is tokio-free.

### 2.6 Performance (README-CLAIM, measured 2026-10-08)

| Operation | Cost relative to tokio |
|---|---|
| spawn+join | 12–23× slower (4.4–10.7 µs) |
| mpsc round trip | 4.5–7.5× slower |
| `fiber::scope` fan-out | 0.7–1.5× |
| HTTP/1.1 serving | about half of hyper's throughput |

The README says the per-task gap matters for millions of tiny tasks and recommends fibers for fine-grained fan-out.

### 2.7 Known limitations (README-CLAIM unless marked)

1. Pre-1.0 and experimental. The author's own projects run on it, but no independent production user is known.
2. Cancellation is cooperative only.
3. Lean checks six invariants of an abstract model. There is no refinement proof of the Rust code.
4. The region heap has no public allocation API.
5. Sharded state is opt-in.
6. Most IO entry points skip capability checks (§2.2).
7. 12 of the 24 lab oracles are fed; the rest pass vacuously.
8. The lab does not reproduce production adaptive choices.
9. FACT: the tracker holds 722 open, 206 in-progress and 31 blocked beads.

### 2.8 asupersync versions across the suite (FACT, from each repo's `Cargo.lock`)

| Resolved version | Repos |
|---|---|
| none | franken_mining (no suite crates at all), frankenredis, franken_drone_geometry_reconstruction, franken_textiles, franken_distributor, franken_trends |
| 0.5.0 | franken_accounting (git `78b64636e`), franken_surveillance_system, franken_whisper, frankengit, franken_threed; per manifests also frankenjax and franken_ocr |
| 0.6.0 | frankengraphdb (git `3d0151aec`) |
| 0.6.2 | frankensearch, frankenlife and franken_manim (git `a5d23e8dd`), franken_markdown, franken_lean (path dependency, lock stale); per manifests also fastmcp_rust and franken_agent_detection |
| 0.7.0 | frankensqlite, frankenscipy, frankenpandas, franken_numpy, frankentorch, franken_networkx, frankentui, franken_robotics (path) |
| several | frankensim [0.6.2, 0.7.0]; franken_node [0.3.10, 0.6.2, 0.7.0] |

INFERENCE: Cargo treats 0.5, 0.6 and 0.7 as separate semver-incompatible packages. A graph that pulls two siblings on different minors links two runtimes, and Cargo does not complain. A `Cx` from one cannot be passed to the other, and each copy keeps its own runtime state.

FACT: franken_accounting already handles this. It patches fastmcp-rust (`=0.12.0` at rev `1fd4b6c4`) through `[patch.crates-io]` so the graph keeps one asupersync package id.

### 2.9 What FrankenMining actually built (FACT)

**`franken-stack.lock` row FD-AS-00:** asupersync, posture `consume`, `=0.5.0`, git_rev `78b64636e`. It is confined to the runtime, authz, ledger, object, telemetry, sync, lab and decide crates, behind gate INT-AS-001. `[workspace.metadata.fmine]` declares `sole_async_runtime = "asupersync"`.

**`crates/fmine-runtime`** contains the parts that need no runtime:

- `CapSet<SPAWN,TIME,RANDOM,IO,REMOTE>` and `Cx<C>`, with `open::<R>()` and `narrow::<D>()` checked at compile time over 18 regions.
- `Budget{deadline_ns, poll_quota, cost_quota, priority}` with `meet` and a `Meter`.
- `ObligationRegistry` and `DurableObligationRegistry` over eight families (OB-SYNC-ACK, OB-SEAL, OB-POST, OB-REVIEW, OB-EFFECT, OB-LAB, OB-TARP, OB-COMMIT), journalled to the ledger.
- `AppSpec` compiles to a `CompiledSupervisor` (5 restarts per 60 s) that decides restarts but executes nothing.
- `xtask check-caps` bans `SystemTime::now`, `Instant::now` and `thread::spawn` outside the runtime crate.

**PLAN-CLAIM (mining plan §26.6–§27.5)**

- The region tree, budget table, Spork supervision and LabRuntime plan run seeds 0..999 in CI and 10⁴ nightly with DPOR, plus chaos link-drops at p ∈ {0.01, 0.2}.
- Three different `Cx` types exist: `asupersync::Cx`; `franken_kernel::Cx` (no_std, carrying TraceId and Budget); and `fs_exec::Cx`, frankensim's per-tile context.
- `fmine-simbridge` is the only crate allowed to name `fs_exec::Cx`.

REC: copy the shape of `fmine-runtime`. Do not copy its pin.

### 2.10 Patterns from the RABS master plan (FACT: headings skimmed, §10.7 and §12–14 read)

`COMPREHENSIVE_MASTER_PLAN_FOR_RABS_ASUPERSYNC_NATIVE.md` (v1.6, 2026-08-06; 479 headings) plans a build sidecar that consumes asupersync. Patterns worth copying:

- **§10.7:** one adapter crate (`rabs-asupersync`) is the only place asupersync types appear. No durable schema contains an asupersync type.
- **§12:** an explicit region tree.
- **§13:** a domain obligation catalog.
- **§14:** a mapping from `Outcome` to domain failure classes.
- **§144:** a trust ladder.
- **§146:** deterministic scenarios.

### 2.11 Fitness for forestry simulation and replay (INFERENCE from the facts above)

**Millions of agent-steps (trees, stands, cohorts, market agents).**

- At 4.4–10.7 µs per spawn+join, a task per step adds roughly 4–11 s of pure overhead per million steps. The overhead is not the real problem, though. The production scheduler's ordering is nondeterministic, so step order would vary between runs.
- REC: write step kernels as synchronous, deterministic functions over struct-of-arrays state.
  - Drive them from one region-owned task per replicate or tile.
  - Have the kernel call `cx.checkpoint()` between simulated years, or take a cancel predicate. Mining's simbridge rule R-2 uses an `FnMut() -> bool` closure for this.
  - Use `fiber::scope` only for cheap fan-out on one thread.

**Multi-decade runs.**

- Keep simulated forest time as a domain clock (year, season, tick), separate from runtime `Time`. Runtime `Time` should measure wall budgets and deadlines only.
- Calendar records can use `UtcTimestamp` or a domain date type.
- Durable progress needs domain checkpoints. Lab snapshots cover runtime state, not stand state. FACT: frankenlife already has this pattern (§4.8).

**Parallel Monte Carlo.**

- Run replicates as children of a scenario region, using `JoinSet` or `map_reduce` with `MapReduceLimits` and a `bulkhead` to cap concurrency. Each replicate gets its own `Budget` (`cost_quota`, deadline), and cancelling the parent stops all of them.
- Results must not depend on completion order:
  - draw randomness from Philox streams keyed by logical identity, (scenario, replicate, stand, year, process), as `fs-rand` does;
  - never draw simulation randomness from `cx.random_u64()`;
  - reduce in a fixed order (sort by replicate id, or use a fixed tree).

**Deterministic replay.** There are two kinds, and they need different tools.

1. *Protocol replay* covers cancellation mid-year, checkpoint-commit obligations, supervisor restarts and journal admission. The lab handles this well: seeds, chaos, `assert_deterministic_for_seeds`, crashpacks. Keep lab worlds small, because the lab is single-threaded and a long synchronous kernel counts as one poll. Set `max_steps` and `futurelock_max_idle_steps` deliberately.
2. *Simulation replay* means the same inputs give the same outputs, bit for bit. It must come from content-addressed inputs, recorded seed plans, a command journal and fixed reductions. The scheduler does not provide it.

Do not depend on unfed oracles or on the lab reproducing adaptive choices.

**Verdict.** asupersync is suitable as the orchestration and correctness-testing runtime. It must not be the place where simulation compute or simulation determinism lives.

---

## 3. Where the evidence and decision crates live

| Crate | Location (FACT) | What it is |
|---|---|---|
| `franken-kernel` 0.7.0 | `asupersync/franken_kernel` | Suite-wide type substrate, no_std, depends only on serde (~1,800 LOC). Holds TraceId (UUIDv7-style), DecisionId, PolicyId, SchemaVersion, Budget (tropical semiring), `Cx` and `NoCaps`. Calls itself the "SOLE canonical definitions… No other crate may define competing types"; `scripts/check_type_forks.sh` enforces this. |
| `franken-evidence` 0.7.0 | `asupersync/franken_evidence` | Canonical `EvidenceLedger` with short serde keys (ts, c, a, p, …). Records `posterior` (sums to about 1), `expected_loss_by_action` (BTreeMap), `chosen_expected_loss`, `calibration_score` in [0,1], `fallback_active` and `top_features`. Provides `EvidenceLedgerBuilder`, export and render. States: "All FrankenSuite projects import this crate — no forking allowed." |
| `franken-decision` 0.7.0 | `asupersync/franken_decision` | `DecisionContract` trait (state_space, action_set, loss_matrix, update_posterior, choose_action, fallback_action, fallback_policy). Also `LossMatrix` (TOML-serialisable, `bayes_action`), `Posterior` (`bayesian_update`, `uniform`), `FallbackPolicy` (triggers: calibration drift, e-process breach, CI width), `DecisionAuditEntry`, `EvalContext` and `evaluate()`. |
| `fs-evidence` | `frankensim/crates/fs-evidence` | A different design under a similar name. `Evidence<T>`/`Certified<T>` carry four uncertainty slices: Numerical, Statistical, Model, Sensitivity. Includes conservative `combine`, `assess` returning EscalationAdvice, claim classes, falsifiers, prediction bundles and V&V. Depends on fs-blake3, fs-obs and fs-qty; needs nightly through fs-qty's `generic_const_exprs`. |
| `frankenlab` | `asupersync/frankenlab` | Binary (~2,500 LOC): run, explore (`--seeds 1000`) and replay YAML scenarios. Includes a minimiser and a RaptorQ journal. |

**Consumers (FACT)**

- On `=0.5.0`: franken_whisper and coding_agent_session_search; remote_compilation_helper by git rev.
- franken_engine takes them as optional 0.5.0 dependencies.
- frankenmermaid uses franken-kernel 0.7.0.
- franken_accounting's stack lock lists all three in `package_patterns`.

**What each crate is for (INFERENCE)**

- **franken-evidence and franken-decision** cover runtime *decision* audit. Use them for "which action did the policy pick and why": a harvest-deferral trigger, a sale-timing rule, a fallback when a growth model is out of calibration.
- **fs-evidence** covers *claims about a computed quantity*: projected volume with numerical, statistical and model uncertainty.
- Both are relevant to FrankenForestry. Neither replaces the other, and the name collision will confuse agents (upstream ask U-9).

---

## 4. Per-repo detail

Commit counts and versions are FACT from git and manifests. Status text is README-CLAIM unless marked.

### 4.1 Data, storage, search

**frankensqlite**

- FACT: 11,577 commits, 31 crates, `fsqlite` 0.5.1, on asupersync 0.7.0 with default features off, toolchain nightly-2026-08-31.
- README "Current Implementation Status":
  - hybrid; the compatibility/pager path is live;
  - some CTE, view, JOIN and window shapes run through compatibility fallback;
  - the CLI is a small shell;
  - native/ECS/RaptorQ self-healing is design plus partial implementation;
  - the write-merge ladder is dormant, so same-page conflicts abort and retry;
  - FTS5, JSON1, R-tree/geopoly, ICU and misc extensions are live; FTS3/4 are not.
- Mining pins `=0.4.12` as a projection store.
- PLAN-CLAIM (frankensim): fs-ledger GC tests are red because of a FrankenSQLite cascade bug.
- Forestry: local projections (stand table, plot table, ticket table) rebuildable from the authoritative journal; R-tree for stand bounding boxes.

**frankensearch**

- FACT: 6,508 commits, facade `frankensearch` 0.8.0 (core 0.5.0), 16 crates (core, embed, index, lexical, fusion, rerank, storage, durability, fsfs, tui, ops, quill), resolves asupersync 0.6.2.
- Mining pins facade `=0.7.1` without ort/fastembed.
- Forestry: full-text search over contracts and reports, once it reaches 0.7.0.

**frankengraphdb**

- FACT: 6,804 commits, 34 crates (`fgdb` 0.0.1), asupersync git `3d0151aec` (0.6.0).
- The README carries a "note on tense": it describes the 1.0 design in the present tense. Today the CLI and server write, query and recover.
- Limitations: no sharding; single-leader replication.
- FA uses it as its authority substrate. PLAN-CLAIM (mining): it is an optional projection under kill criterion KILL-2 and cannot index Point properties.
- Forestry: ownership, easement and chain-of-title graphs. Wait until it converges.

**frankenredis**

- FACT: 8,906 commits, 0.3.0, no asupersync. Clean-room Redis 7.2.4.
- FAQ: production-ready? "No". No cluster sharding; plaintext listener.
- No forestry need.

### 4.2 Numerics

**frankenscipy**

- FACT: 10,152 commits, 0.5.1. asupersync 0.7.0 with default features off, used only for RaptorQ.
- Crates: linalg, sparse, opt, stats, spatial, interpolate, integrate, signal, fft, special, ndimage, cluster, odr, io and others.
- README: pre-1.0; CPU only; no BLAS; 1,498 of 1,538 symbols declared. A loss-matrix solver selector (CASP) is included.
- PLAN-CLAIM (mining) gaps: no sparse Cholesky; CG only with ILU preconditioning; `linprog` is not HiGHS-class; no censored MLE; RBF capped at 4,096 points.
- Forestry: regressions for volume, taper and biomass equations; KD-trees for plot neighbourhoods; interpolation.
- Gaps that bite forestry (INFERENCE):
  - harvest scheduling (Model I/II LP/MIP) needs a real LP/MIP solver;
  - mortality and survival data are censored;
  - plot kriging and RBF surfaces exceed 4,096 points.

**franken_numpy**

- FACT: 8,433 commits, 0.6.0, optional asupersync `=0.7.0`. Crates fnp-dtype, -ndarray, -ufunc, -linalg, -random, -io and others.
- README: 499/499 `numpy.__all__` names; pure-Rust linalg is slower above 2000²; `UFuncArray` stores f64 plus an integer sidecar; no PyPI release.
- Mining uses it as an oracle plus `fnp-io`.
- Forestry: differential oracle for array math. Not a production RNG (mining rule ADR-RNG-01 uses lifted Philox instead).

**frankenpandas**

- FACT: 9,860 commits, 0.7.1, optional asupersync 0.7.0.
- Limitations: Python is not a drop-in; datetime is Int64 ns; no decimal dtype (per mining).
- Forestry: tooling only. Money and volume tables in the OS of record need fixed-point types.

**frankenjax**

- FACT: 4,491 commits, 0.1.0, no tags. HEAD `fa93fb77` is mining's pin. asupersync 0.5.0.
- README: about 342k library LOC; 157 V1 primitives with full VJP/JVP; vmap; ThreeFry RNG; 861 JAX oracle cases; CPU only; no XLA; jit is interpretation.
- Mining consumes only fj-core, fj-lax and fj-ad, because fj-api pulls in fj-ffi.
- Forestry: gradient-based calibration of growth-model parameters, later.

**frankensympy**

- FACT: 1,633 commits since 2026-08-19, 32 `fsym-*` crates, asupersync by path, toolchain nightly-2026-08-20.
- README: "implementation in progress, pre-certification"; no certified profile; all gates open.
- Mining uses it as a build-time oracle.

**frankentorch**

- FACT: 6,455 commits, 0.1.0, asupersync 0.7.0.
- README Current State: workspace scaffolded, phase2c artifacts.
- PLAN-CLAIM (robotics §23.8, read at frankentorch `8165d6a18028`):
  - CPU only; `Device::Cuda`/`Metal` are metadata;
  - reverse-mode tape; Linear, GRU, LSTM and attention modules; Adam;
  - a passing MLP training test; safetensors and limited ONNX export;
  - no PPO and no vmap.
- Robotics also records that the suite's only PPO (`frankensim/fs-g1-train`) exports a checkpoint with an all-zero policy head.
- Forestry: do not base a learning gym on it yet.

### 4.3 Graphs, agent interfaces, UI

**franken_networkx**

- FACT: 9,588 commits, 0.4.1 on PyPI, optional asupersync (">=0.3.4, <0.8"; resolves 0.7.0).
- README: 4,129/4,129 NetworkX paths present; drawing delegated; some functions run NetworkX code; performance gates run on Linux only.
- Forestry: shortest and least-cost haul routes over a road graph; stand-adjacency graphs for green-up and maximum-opening constraints.

**fastmcp_rust**

- FACT: 5,472 commits, 0.14.0, workspace pins asupersync `=0.6.2`, toolchain nightly-2026-08-25.
- README: MCP 2026-07-28 support incomplete and unverified; root `PROTOCOL_VERSION` 2024-11-05; "Early Development, API may change"; OAuth unverified.
- Chemistry B3 put its MCP server in a separate process for exactly these reasons.

**frankentui**

- FACT: 4,429 commits, `ftui` 0.11.1; asupersync 0.7.0 as an optional `asupersync-executor` feature.
- README: no stable API; 17 of 20 crates published.
- Mining pins `=0.9.0`.

### 4.4 Documents, media, perception

**franken_ocr**

- FACT: 985 commits, 0.10.0, asupersync 0.5.0, toolchain nightly-2026-08-25.
- README: CPU-only pure-Rust OCR over a small model family (Unlimited-OCR, GOT-OCR2, SmolVLM2, OneChart, TrOMR); native PDF rasterisation; a hard-page tail remains.
- Forestry: digitising deeds, legacy cruise sheets and scale tickets, run as a subprocess behind a review queue.

**franken_markdown**

- FACT: 2,547 commits, 0.9.0, asupersync 0.6.2.
- Renders HTML, PDF and WASM, including Mermaid and financial tables.
- Forestry: appraisal and cruise reports.

**franken_whisper**

- FACT: 3,983 commits, 0.12.1. Pins asupersync and the kernel, evidence and decision crates at `=0.5.0`.
- README Limitations:
  - both default model packages are required;
  - single-machine, with local SQLite;
  - one-way JSONL sync;
  - source checkouts need pinned siblings;
  - "Native execution is the default, not a certification claim."
- Forestry: transcribing operator interviews and field voice notes, as a subprocess.

**franken_drone_geometry_reconstruction**

- FACT: 326 commits, last on 2026-10-26, 0.0.1, about 33 `fdgr-*` crates, no asupersync.
- README boundary statement (2026-10-26): recorded-media custody through reprojection evidence works. Not yet built: live DJI acquisition, owned FFmpeg, feature generation, bundle adjustment, metric pose, sparse or dense reconstruction, semantics, production.

**franken_threed**

- FACT: 1,235 commits, `f3d-*` crates, asupersync `=0.5.0`.
- README: "Honest status: Phase 0/1… no speedup has been measured"; 10-scene pixel parity against Three.js r186.

**franken_surveillance_system**

- FACT: 5,838 commits, about 30 `fss-*` crates, asupersync 0.5.0.
- README: "Unqualified reference implementation". Bit-exact H.264/H.265 decode, a YOLOX-Nano detector, 14 agent operations over CLI and MCP.
- Patterns worth taking: evidence anchors and a knowledge-state lattice.

**franken_manim**

- FACT: 4,645 commits, 0.5.0, asupersync git `a5d23e8dd` (0.6.2).
- README: describes the 1.0 target; a semantic port, not a pixel emulator; 1,074 of 2,814 3b1b scene classes (38.2%) run to completion as of 2026-11-04.

### 4.5 Language runtimes and dev tools

**franken_lean**

- FACT: 8,658 commits, 35 `fln-*` crates, asupersync by path (lock records 0.6.2).
- README describes a finished 1.0 in the present tense.

**franken_engine**

- FACT: 11,452 commits, v0.2.0, nightly-2026-09-21, optional kernel, evidence and decision 0.5.0.
- README: "research-grade infrastructure"; a claim-to-proof gate using OBSERVED/TARGETED/HYPOTHESIS labels.

**franken_node**

- FACT: 6,418 commits, v0.2.0, nightly-2026-09-21; the lockfile resolves asupersync 0.3.10, 0.6.2 and 0.7.0 together.
- README: fleet operations run over plaintext HTTP.

**franken_nlp**

- FACT: 1,542 commits, optional asupersync by git rev `362dc5b`.
- README: a single-model (Nanbeige4.2-3B) CPU stack, described in the present tense.

**frankengit**

- FACT: 5,814 commits, about 50 `fgit-*` crates, asupersync 0.5.0.
- README: "active implementation and pre-release integration… not yet a general-purpose Git server."

**franken_agent_detection**

- FACT: 447 commits, v0.4.1, optional asupersync 0.6.2. It detects coding agents and parses their sessions.

**franken_trends**

- FACT: 25 commits; a pure-Rust Google Trends client on ureq and rustls; no asupersync.
- README: "Early development."

### 4.6 Sibling OS-of-record and simulation projects (pattern sources)

**franken_distributor**

- FACT: 50 commits since 2026-11-26, about 11–14 `fdis-*` crates, no asupersync.
- An M0/M−1 walking skeleton with:
  - exact fixed-point `Money`;
  - a hash-chained `EvidenceLog`;
  - a `FrozenJudgment` ledger;
  - a deterministic synthetic-world testkit seeded by SplitMix64;
  - a CLI registry of 233 `OperationDescriptor`s.
- This is the closest structural analogue to a timberland OS of record.

**franken_textiles**

- FACT: 2,455 commits; ftx-core, -body, -pattern, -measure, -drape, -export, -trace, -cli, -wasm and -conformance; no asupersync.
- README: every crate has code and many verbs run.
- Mining cites it for lift headers, golden-hash guards and budget-overrun discipline.

**franken_robotics**

- FACT: 440 commits since 2026-11-21, asupersync by path patch.
- README: building M0 with nine crates; "no frob command yet, no robot design type, no physics step, no GPU kernel and no training run".
- Its plan is the most complete gym design in the suite (§5).
- Revision 2 records an owner ruling from 2026-11-22: "every sibling project is the owner's: a mismatch is fixed in the sibling instead of worked around, one Rust toolchain covers the whole build…"

### 4.7 Empty or plan-only directories (FACT: contents listed, no git, no code)

| Directory | Contents |
|---|---|
| franken_railroads | `deep_research_prompt.md`, `deep-research-results-chatgpt.md` |
| franken_concrete | A prompt and a result |
| franken_waste_management | A prompt and a result |
| franken_pipelines | A prompt and a result |
| franken_aggregates | Two prompts and two results |
| franken_oil_refining | A prompt, a result, `.ee`, and empty `planning/{brenner,idea_wizard,mor,research,reviews}` |
| franken_chemistry | Planning only: `MODES_OF_REASONING_REPORT…md`, `MOR_CASE.md`, `MOR_CLAIMS.jsonl` (500 KB), `.mor`, `.ntm`, and `planning/{PLAN_SPINE.md, brenner/analyses B1–B7, R1, X1–X5, ADJ, distillations, intake, idea_wizard, research, reviews}` |

### 4.8 frankenlife (pattern source for long simulations)

- FACT: 549 commits since 2026-11-07, 14 `flife-*` crates, asupersync git `a5d23e8dd` (0.6.2).
- README: foundations FL-001 to FL-031; a 4,096-organism preset; the energy ledger closes every tick; Metal GPU output is bit-identical to the CPU reference.
- `flife-runtime` has:
  - an asupersync session-owner task;
  - a `CommandBook` that admits commands idempotently by (session, command id) and orders them by (effective tick, admission order);
  - checkpoint and restore;
  - `Fork` into a branch session;
  - a write-ahead journal.
- Forestry analogues: the energy ledger becomes a volume, carbon and area ledger closed every simulated year; Fork supports alternative silvicultural regimes from one inventory state.

### 4.9 frankensim (extra row)

**Facts**

- 20,956 commits since 2026-07-05; toolchain nightly-2026-07-06.
- `[patch.crates-io] asupersync = { path = "../asupersync" }`, yet the lockfile still resolves both 0.6.2 and 0.7.0.
- Capability maturity registry dated 2026-11-24: 27 capabilities, 10 at L1, 17 at L2, none at L3 to L5. The README FAQ still mentions one L3, which contradicts the registry.
- Execution model: tiles under an explicit `Cx`, Philox streams keyed by logical identity, fixed reduction trees.

**Crates relevant to forestry (layer and Cargo description)**

| Crate | Layer | Description |
|---|---|---|
| `fs-rand` | L1 | "Counter-based Philox streams keyed by logical identity; Sobol/Owen QMC" |
| `fs-exec` | L0 | "Two-lane executor: latency lane on asupersync, work-stealing tile lane, Cx contract" |
| `fs-eproc` | L4 | Anytime-valid inference: e-processes, confidence sequences, e-BH |
| `fs-voi` | L4 | Value of information |
| `fs-robust` | L4 | CVaR/robust optima |
| `fs-assimilate` | L4 | Linear-Gaussian belief updates from instrument observations |
| `fs-uq` | L4 | Karhunen-Loeve fields, polynomial chaos, QMC, multilevel Monte Carlo |
| `fs-bo` | L4 | Bayesian optimisation with Matérn GPs |
| `fs-scenario` | L3 | Seeded stochastic ensembles |
| `fs-session` | L6 | Sessions, capability tokens, resource governor |
| `fs-ledger` | L6 | Design Ledger v0 on FrankenSQLite |
| `fs-qty` | UTIL | Compile-time dimensional analysis |

Only `fs-exec` and `fs-opt` reference asupersync.

**README limitations:** no stable API; not on crates.io; no GPU; fs-ledger at L1.

---

## 5. Gym and environment search

**Method (FACT):** `rg -il 'gym|gymnasium|PettingZoo|reinforcement learning|agent arena|environment step'` over README and plan `*.md` files at depth ≤2 under `~/projects`, excluding `target/` and `node_modules/`, followed by a deeper pass over the franken repos.

- Depth-≤2 hits are mostly non-franken projects.
- Franken hits: chemistry's MOR files; the franken_nlp plan (benchmark names only, such as Claw-Gym); robotics plans and README.
- The deeper pass found three more:
  - `franken_chemistry/planning/brenner/analyses/B3_gym.md`, plus `PLAN_SPINE.md` Part IV "THE GYM (Bench)";
  - mining's research note R7 (line 856): "OpenMines (2024) and Mining-Gym (2025) RL benchmark environments… mostly simulation-only";
  - nothing at all in frankensim's top-level docs.

No gym is implemented anywhere in the suite. Two designs exist on paper.

### 5.1 Robotics §23 "Cortex": an RL-style VecEnv (PLAN-CLAIM)

**Crates:** `frob-learn` (VecEnv, PPO, networks, checkpoints, detectors) and the annex `bindings/frob-gymnasium`.

**The trait**

```rust
pub trait VecEnv {
    fn spec(&self) -> &TaskProgram;
    fn reset(&mut self, mask: &WorldMask, seeds: &SeedPlan, cx: &Cx<'_>) -> Result<ResetView<'_>, Refusal>;
    fn step(&mut self, actions: ActionView<'_>, cx: &Cx<'_>) -> Result<StepView<'_>, Refusal>;
    fn snapshot(&self, worlds: &[WorldId]) -> Result<Snapshot, Refusal>;
    fn restore(&mut self, snapshot: &Snapshot) -> Result<(), Refusal>;
}
```

`StepView` carries obs, reward (integrated over the interval), `dt_sim`, terminated, truncated, invalid, needs_reset, applied_action, final_obs and info.

**Rules E-1 to E-9**

- E-1: reset is explicit.
- E-2: the final observation is preserved.
- E-3: termination is not truncation.
- E-4: invalid physics counts as a study error with weight 0, kept and counted.
- E-5: actions are checked before state changes.
- E-6: spaces are typed and carry units.
- E-7: world ids and per-world seeds.
- E-8: three access classes, actor / critic-only / evaluation-only.
- E-9: causality.

**Other features**

- Physical discounting γ(Δt) = exp(−βΔt).
- Two throughput units: env-steps and world-steps.
- Domain randomisation driven by cards.
- Exploitation detectors. The plan cites a box-cone contact exploit that gave 41% extra traction.
- A Gymnasium adapter with declared autoreset, parity digests, and untrusted provenance for rival learners.

**ADRs**

- The Rust VecEnv is the stepping authority.
- PPO is specified by rules that have tests.
- A training gate tests learned behaviour against negative controls, never plumbing.
- Nondeterministic training runs only as class D4 and is re-evaluated before anyone cites it.

### 5.2 Robotics §24 "Arena": requirements and qualification (PLAN-CLAIM)

**Crates:** `frob-spec` and `frob-arena`, with `.ftask` files written in a requirement language.

**ADR-ARENA-01 to 10**

- Requirements decide acceptance; rewards only train.
- Time is bounded.
- Margins are scale-normalised.
- Past-time checks run online, future-time checks offline.
- Exact arithmetic at the acceptance boundary; rational clocks.
- Either anytime-valid testing or fixed-n testing, never both.
- Discovery and confirmation lanes are separate.
- Infeasible scenarios are kept and counted.
- A fixture is complete before its first run.

**§24.13 blinded qualification (`eval.qualify`)**

- Commit first, then spend α_i = α/[i(i+1)], draw fresh sealed clusters, run paired, and return only a receipt.
- Campaigns need `qual:admin`.
- The plan's motivating figure: fourteen null submissions at 5% give a 51% chance of a false promotion.

### 5.3 Chemistry B3: the gym as evidence purchase (PLAN-CLAIM)

**The unit of work has three levels**

1. A *campaign* buys evidence against frozen requirements, using `fs-evidence::assess_requirement` and `fs-voi`.
2. *Committed studies* are written in a typed IR.
3. *Protocol runs* produce `ObservationRecord`s.

B3 rejected RL `VecEnv.step` as the unit and moved it to an `fchem-gymnasium` annex.

**Other elements**

- Claim forms are anchored contrasts, with a data-only null arm.
- Lanes: discovery; virtual confirmation; calibration hold-out (at least 25%); physical confirmation through a prediction registry (`predict.seal` / `predict.score`).
- Anti-exploitation perturbations and planted exploits on the top-k finalists.
- Four budget currencies: compute, error, statistical, lab.
- Determinism classes C0 (exact) to C4 (uncontrolled).
- One verb registry serves both CLI and MCP.
- The MCP server runs as a separate process.
- Upstream asks UA-1 to UA-5 go to frankensim.

**Crates:** fchem-protocol, fchem-arena, fchem-gym, fchem-ir, fchem-cli, fchemd, fchem-mcp.

### 5.4 Implication for a forestry gym (INFERENCE / REC)

**Forestry needs both shapes.**

- *Agent policies* need a VecEnv-like stepping interface: harvest-timing agents, mill-procurement agents, fire-response dispatch.
  - The natural step is a simulated year or season, so `dt_sim` and physical discounting map onto annual discounting.
  - Termination (stand-replacing fire) differs from truncation (end of horizon), as E-3 requires.
- *Evaluation* should follow Arena and Chemistry: frozen requirements, sealed hold-out stands or regions, separate discovery and confirmation lanes, and a qualification lane with an α-spending budget.
  - Reason: a policy that beats a baseline on the simulator it was tuned on has shown nothing. Robotics' 51% false-promotion figure is the warning.

**Borrow E-1 to E-9 and ADR-ARENA-01 to 10 almost verbatim.** Add one forestry-specific rule: real outcomes arrive years later. Use chemistry's prediction registry (`predict.seal` now, `predict.score` when harvest scale tickets arrive). Inventory re-measurement data is the physical-confirmation lane.

---

## 6. AGENTS.md conventions FrankenForestry should inherit

Sources (FACT): `franken_mining/AGENTS.md` (564 lines), `franken_accounting/AGENTS.md` (368 lines) and the machine-wide `~/projects/AGENTS.md`. FA's Rule 0.5 points to `/data/projects/AGENTS.md`, which does not exist on this Mac. The machine-wide file here is `~/projects/AGENTS.md`.

### Inherit

1. **Rule 0, owner override.**
2. **Rule 0.1 (mining), no process porn.**
   - Keep a product/ceremony boundary and apply a value test.
   - Set hard scope limits.
   - No mocks and no fake tests.
   - Checkpoint and stop.
3. **Rule 0.5 (FA), named reward-hacking patterns.**
   - The patterns: gate self-weakening, proof-class inflation, golden regeneration, commit pumping, tautological tests.
   - A self-speedup is maintenance, not a win.
   - Reporting a loss is a success.
4. **Rule 1, no deletion.** No irreversible git or filesystem commands (`reset --hard`, `clean -fd`, `rm -rf`).
5. **Branches.** main is mirrored to master. No branches, worktrees or PRs.
6. **Truth sources.** The plan, MOR_CASE, the registries and per-crate `CONTRACT.md` (ten sections each).
7. **Claims and evidence.**
   - Mining's Four Claims (Parity, Known answers, Reconciliation, Performance), reworded for forestry as growth-model parity, known-answer stands, volume/area/money reconciliation, and performance.
   - Evidence labels FACT, INFERENCE, DESIGN, HYPOTHESIS, TARGET, OPEN.
8. **Honesty rules.**
   - Never regenerate an oracle from the candidate.
   - Register a prediction before resolving it.
   - No number without a source.
   - Refuse, never clamp.
9. **Data confidentiality.** Landowner, tract and price data are confidential by default.
10. **Toolchain and lints.**
    - `nightly-2026-08-31`.
    - `unsafe_code = "forbid"`.
    - `unwrap_used`/`expect_used`/`panic = "deny"`.
11. **Dependency policy L-1 to L-6.**
    - A closed dependency universe that still admits Franken projects.
    - L-5 bans tokio, hyper, reqwest, axum, rusqlite, sqlx, arrow, parquet, polars, petgraph, direct chrono/time, ort, fastembed and tantivy.
    - A crate joins the workspace only with a real slice and a LOC budget.
    - Record each foundation in `franken-stack.lock` with an FD row, a fallback and an INT admission gate.
12. **Capability hygiene.** Ban `SystemTime::now`, `Instant::now` and `thread::spawn` outside the runtime crate, enforced by an xtask.
13. **Gates.**
    - FA's Tier 0/1/2, where the exit code is the verdict.
    - Never weaken a gate.
    - No GitHub Actions; releases go through dsr.
14. **Verification ladder (FA).** Reference oracle, then simulation-first under the lab runtime, then external oracles, then formal anchors.
15. **Agent ergonomics are a release gate (FA).**
    - NDJSON robot envelope.
    - `Refusal{code, what, fix}`.
    - One verb registry for CLI and MCP.
16. **Builds go through rch, fail-closed.**
    - Run as `rch exec -- env CARGO_TARGET_DIR="${RCH_TARGET_BASE:-${TMPDIR:-/tmp}}/rch_target_fforest" cargo test --workspace`.
    - Never call cargo by absolute path.
    - Run `sbh check` before heavy lanes.
    - Put large output on `$BUILD_SSD` with a fallback, never a hardcoded volume path.
    - Maintain `.rchignore`.
17. **Beads.**
    - `br` with typed close reasons (`test:`, `record:`, `ci:`, `decision:`, `commit:`).
    - Evidence-bound closure with an acceptance-tests block.
    - `br sync --flush-only`; never `--force`.
    - Use `bv` in robot mode only.
18. **Tooling and coordination.**
    - Run `ubs` before commit; search with `rg` and `ast-grep`.
    - Agent Mail etiquette: never restart `am`.
    - Treat other agents' changes as normal.
    - Do not touch cass data.
19. **Editing discipline.** No script-based rewrites and no file proliferation.

### Do not inherit

- **The crawler user-agent instruction.** `franken_mining/AGENTS.md` ends with an instruction to spoof a third-party crawler user agent. Leave it out. Adopt FA's honest-UA rule instead: name the project and never spoof.
- **Mining's `asupersync =0.5.0` pin.** It is superseded (§7).

---

## 7. Recommended dependency posture for FrankenForestry

### 7.1 Pin at M0

1. **asupersync `=0.7.0` from crates.io**, `default-features = false`, with only the features actually used.
   - Why 0.7.0:
     - the M0 siblings (frankensqlite, frankenscipy) already resolve 0.7.0;
     - 0.6.0 fixed the child-region capability escalation that 0.5.0 still has;
     - 0.7.0 removed no public items relative to 0.6.2.
   - Confine it to one adapter crate, `fforest-runtime`, following RABS §10.7. No durable schema may contain an asupersync type.
   - Add an xtask gate that fails if `cargo metadata` shows more than one asupersync package id. Use FA's `[patch.crates-io]` technique when a sibling needs aligning.
2. **`franken-kernel`, `franken-evidence` and `franken-decision` `=0.7.0`**, confined to a `fforest-decide` crate. Use them for policy-decision audit: harvest triggers, fallback-when-uncalibrated.
3. **`fsqlite` `=0.5.1`** as a rebuildable projection, never the authority. The authority is FrankenForestry's own append-only journal.
4. **`fsci-*` `=0.5.1`**, only the needed crates (stats, interpolate, spatial, opt), with asupersync features off.
5. **Toolchain `nightly-2026-08-31`** and the lint set from §6.

### 7.2 Lift with provenance (header, registry row, golden test)

From frankensim:

| Crate | What forestry uses it for |
|---|---|
| `fs-rand` | Philox keyed by (scenario, replicate, stand, year, process); the core of Monte Carlo determinism |
| `fs-eproc` | Anytime-valid monitoring of model drift against re-measurement plots |
| `fs-voi` | Which stands to re-cruise next |
| `fs-uq` | QMC and multilevel Monte Carlo for risk |
| `fs-robust` | CVaR harvest plans |
| `fs-assimilate` | Belief updates from new plot data |
| `fs-evidence` | Claim types for projected volume, carbon and value |

Before lifting `fs-evidence`, remove its dependence on fs-qty's `generic_const_exprs` or vendor a stable unit type.

Lift deterministic-math and blake3 helpers only as needed.

### 7.3 Patterns only (no dependency)

| Source | What to copy |
|---|---|
| fmine-runtime | Compile-time capability regions, budgets, a durable obligation registry, supervisor specs |
| RABS plan §12–14 | Region tree, obligation catalog, Outcome-to-failure mapping |
| frankenlife | Session owner, CommandBook, checkpoint, fork, write-ahead journal |
| franken_distributor | Fixed-point Money, hash-chained evidence log, synthetic-world testkit, operation registry |
| Robotics §23/§24 | VecEnv rules E-1 to E-9 and ADR-ARENA-01 to 10 |
| Chemistry B3 | Lanes, prediction registry, budget currencies, determinism classes |
| franken_textiles | Lift and golden discipline |
| Mining | `franken-stack.lock` format |

### 7.4 Avoid until converged

| Repo | Condition for revisiting |
|---|---|
| frankengraphdb (as authority) | Converged on 0.7.0, with Point indexing |
| fastmcp_rust in process | Pin and toolchain aligned; until then run it as a subprocess, as chemistry does |
| frankensearch, frankentui, franken_markdown | They move to 0.7.0; frankensearch and frankentui are M1 candidates, franken_markdown a subprocess candidate |
| franken_networkx | M1, with the asupersync feature off |
| frankentorch and any suite PPO | Device execution and a learned-behaviour gate exist |
| frankenjax | Later, `fj-core`/`fj-lax`/`fj-ad` only |
| frankensympy | Never at runtime; at most PIN-dev |
| franken_numpy | Oracle only; never `fnp-random` as a production RNG |
| frankenpandas | Never as the data model of record |
| franken_ocr, franken_whisper | Subprocesses at ingest, later |
| Everything else | — |

Everything else covers fdgr, franken_threed, FSS, franken_lean, franken_engine, franken_node, franken_nlp, frankengit, franken_manim, frankenredis, franken_trends, franken_agent_detection, and all seven empty or plan-only directories.

**franken_accounting:** consume as a subprocess for GL, depletion and cost-basis postings, as mining does (FD-FA-00). Only link it after FA leaves 0.5.0.

### 7.5 Upstream asks

| # | To | Ask |
|---|---|---|
| U-1 | asupersync | Capability checks on IO entry points (`kpmoy5.5`) |
| U-2 | asupersync | Feed the 12 unfed oracles (`52hxjz`) |
| U-3 | asupersync | A documented pattern and benchmark for CPU-bound kernels driven from regions, with deterministic parallel reduction |
| U-4 | asupersync | A lab-reproducible mode for the adaptive selector |
| U-5 | asupersync | A public region-heap allocation API |
| U-6 | Suite owners | Converge on asupersync 0.7.0, in line with robotics Revision 2 ("fixed in the sibling instead of worked around") |
| U-7 | Suite owners | One toolchain: frankensim (2026-07-06), fastmcp/franken_ocr (2026-08-25), frankensympy (2026-08-20) and franken_engine/franken_node (2026-09-21) move to 2026-08-31 |
| U-8 | frankensim | Stable-buildable `fs-rand`/`fs-evidence`; fix the fs-ledger/FrankenSQLite GC cascade bug; reconcile the FAQ with the maturity registry |
| U-9 | asupersync / frankensim | Document or rename the `franken-evidence` versus `fs-evidence` overlap and the three `Cx` types |
| U-10 | frankenscipy | A HiGHS-class LP/MIP for harvest scheduling, censored MLE for mortality data, sparse Cholesky/AMG, and lifting the 4,096-point RBF cap for plot surfaces |
| U-11 | frankengraphdb | Spatial (Point and polygon) property indexing for parcels |
| U-12 | Suite (new) | A geospatial substrate: CRS/projection, polygon overlay, GeoTIFF rasters, LAS/LAZ point clouds. If no sibling takes it on, FrankenForestry must build a minimal `fforest-geo` itself and say so in its plan |

### 7.6 Open items

- Whether `franken-kernel`, `-evidence` and `-decision` 0.7.0 are published to crates.io alongside asupersync 0.7.0. The v0.7.0 changelog says "All ten published workspace crates are republished at 0.7.0". Verify with a registry query before pinning.
- The mining plan's other 0.5.0 defects (beyond S3(a)) have not been rechecked against 0.7.0.
