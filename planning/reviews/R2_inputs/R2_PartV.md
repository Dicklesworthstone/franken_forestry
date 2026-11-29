<!-- Extract of the assembled plan for review round 2: Part V (§30–§34) and Appendices E–F. -->

# PART V — SUBSTRATE, SUITE, FRANKENSIM AND DATA

## 30. Substrate postures, closures, pins and the one `Cx`

### 30.1 What it owns and decisions served

This section owns how each sibling and third-party dependency enters FrankenForestry: posture, closure (Cargo
graph), pin, licence ruling, and the route to the one asupersync runtime. It answers: may this line enter a
`Cargo.toml`; which build produces this artifact; does a sibling release force work here. It guards losses 4
(a rewrite forced by an unconverged sibling) and 6 (duplicated suite capability).

| Base fact (FACT; sibling repositories read 2026-11-27/28) | Anchor |
|---|---|
| asupersync 0.7.0 is the latest tag (2026-11-21); HEAD `9c64d5d89` is 197 commits on | `Cargo.toml:24`; E101 |
| Lockfiles resolve asupersync 0.7.0 (8 repos, incl. frankensqlite, frankenscipy, franken_networkx), 0.6.2 (fastmcp_rust, frankensearch, frankenlife, franken_mining), 0.5.0 (FA) | X-B1-1 (B1 §3.1); C003 |
| Mining (`1ea859e7`; HEAD `a99a6ecc`) pins `=0.6.2`, patched to git rev `a5d23e8`: one id only because that target is 0.6.2 | `franken_mining:Cargo.toml:76,85–86`; C003 |
| No `[patch]` folds fsqlite 0.5.1 onto 0.7.0 (it applies only within `^0.6.2`; `=0.6.1` fails to resolve). Collapse needs fsqlite on ^0.7 from crates.io, or by git rev at or after `2fd94f0f7` | C004; C090 |
| crates.io fsqlite tops out at 0.5.1 on asupersync 0.6.2; untagged HEAD `9433883bb` declares 0.7.0 with `Cx` in public APIs | `v0.5.1:Cargo.toml:216`; HEAD `:207–216` |
| fastmcp-rust 0.14.0 pins `=0.6.2` on nightly-2026-08-25 | `fastmcp_rust/Cargo.toml:18,43–44` |
| FrankenSim (`f2cc89fb85`; HEAD `40fe38f418`) is path-only on nightly-2026-07-06; its committed lock has one asupersync (path, 0.6.2); asupersync and frankensqlite are relative paths, so its build is unpinned | `rust-toolchain.toml:15`; `Cargo.lock:117–118`; `Cargo.toml:201`; C001 |
| asupersync 0.7.0 has 31 non-optional direct dependencies plus 7 non-wasm, 1 unix, 1 windows (39 on unix, 3 franken-*); a lock-based upper-bound walk reaches ≈ 150 third-party packages on unix (175 on all targets) | `v0.7.0:Cargo.toml:537–539`; C091 |
| fsci-opt, -stats, -spatial, -interpolate take no asupersync (the workspace's 0.7.0 enters via fsci-conformance); fsci needs `portable_simd` | `fsci-conformance/Cargo.toml:43`; `fsci-linalg/src/lib.rs:1`; X-B1-7 |
| FA links asupersync 0.5.0 (git `78b64636`) | `franken_accounting/Cargo.lock:122–123` |
| asupersync spawn + join costs 4.4–10.7 µs p50 on 4 workers, 12–23× tokio | E113 |

### 30.2 Verdicts on method

| Candidate | Verdict | Role |
|---|---|---|
| Mining's posture: 0.6.2 + `[patch]`, fsqlite in the main graph, LOC envelope (H-B1-A) | DOWNGRADE (X2 UPHOLD) | Pattern: stack lock, lifts, `deny.toml`, FA by subprocess |
| Become a FrankenSim domain: path deps, its nightly, new fs-* crates (H-B1-B) | KILL for M0–M3 (X2 UPHOLD) | graduation path (§32.9) |
| One runtime id per closure, kernels free of `Cx`, extra closures with exits (H-B1-C) | SURVIVE, amended (ADJ X2) | core posture; rider OPEN, UA-FSCI-1, Ed25519 row |
| Collapse ingest into main through an fsqlite git rev (X2 E-03) | PARTIAL (ADJ X2) | only when GATE-INT-FSQL-01 passes |
| External pure-Rust geo crates as dependencies (H-B1-D) | KILL, narrowed (ADJ X2) | GIS tools as Oracle; `tiff` in ingest is P3A's OPEN-GEO-TIFF |
| MCP server in process (H-B7-E) | KILL (X5 UPHOLD) | sidecar in its own closure |
| Robotics path airlock (P00-OBS-3) | Pattern | shape of a later `fforest-simbridge` |
| One async task per stand-year | KILL (arithmetic in INV-CX-3) | one region task per replicate or tile |

### 30.3 Decisions

- **ADR-SUB-01 — Six postures, chosen per dependency and per closure (§30.4).** Why: with three asupersync versions
  and three toolchains in the suite, the unit of consumption is a closure with one runtime id (H-B1-C).
- **ADR-SUB-02 — Main closure: `nightly-2026-08-31`, exactly one asupersync `=0.7.0`, owned by
  `fforest-runtime` (INV-P7).** Why: fsci needs `portable_simd`, so stable is out; 0.7.0 is the numeric suite's line
  and removed no public item against 0.6.2 (`asupersync/CHANGELOG.md:255–258`); fsqlite HEAD has left 0.6.2.
- **ADR-SUB-03 — The ingest closure stays separate by default.** Why: crates.io fsqlite is 0.5.1 on 0.6.2; collapse
  needs a release or a git-rev row that passes GATE-INT-FSQL-01 (ADJ X2).
- **ADR-SUB-04 — FrankenSim physics runs in a `worker-fsim` workspace on `nightly-2026-07-06`.** Why: every physics
  carrier reaches `fs-exec`, asupersync and nightly `fs-qty` (X-B1-6); its outputs are reduced surfaces fitted
  offline (D7, E134), so the boundary costs O(10²) runs per pin, never an inner-loop call.
- **ADR-SUB-05 — The MCP sidecar has its own closure.** Why: fastmcp 0.14.0 pins `=0.6.2` on another nightly; MCP
  only projects the CLI (§29; ADJ X5 ruling 7).
- **ADR-SUB-06 — franken_accounting only by subprocess `fa … --json` (P3C ADR-ACCT-01; pin in §34).** Why: FA links
  asupersync 0.5.0 and was RED at its last verified tip (E078); a process boundary removes the runtime-id coupling.
- **ADR-SUB-07 — Pin policy P-1…P-9 (§30.6).** Why: mining's pins moved twice in one day (E053 vs P00-OBS-1); exact
  pins, recorded transitive effects and an append-only drift record show a sibling's move before it breaks a build.
- **ADR-SUB-08 — franken-kernel, -evidence and -decision are Pattern at M0–M1.** Why: their schemas beside
  `fforest-claim` and `fforest-ledger` would make two ledgers (ADJ X2); `franken-decision` at M2 needs a use that
  persists none of its types.
- **ADR-SUB-09 — The licence rider is an owner decision due at M0 (OPEN-SUB-RIDER, D-14), with a safe default
  (§30.7) that lets M0 exit (R-08).** Why: every sibling carries the rider and its "use" covers evaluation harnesses
  and automated pipelines; how it applies here is the owner's to state.
- **ADR-SUB-10 — Kernels never see a `Cx`; they take `KernelCtl` (§30.8; INV-P5).** Why: determinism comes from
  keyed streams and fixed-order reductions; the suite has five `Cx` types (X-B1-5), and naming one pins a release.

### 30.4 The six postures

| Posture | Meaning | Coupling | Admission |
|---|---|---|---|
| **Consume** | crates.io crate in one closure's graph | exact `=x.y.z` | stack-lock row; `admitted` only with its `Cargo.lock` line cited (E067) |
| **Lift** | file-level copy from the origin repository | provenance header + `lifts.toml` row + golden | GATE-LIFT-01 at the origin pin |
| **Data** | FrankenSim matdb source bundles (TSV) read at a pinned commit | git blob ids in a pin manifest | GATE-CARD-01a; landed bundles only (§32.5) |
| **Worker** | separate process, own build: our `worker-fsim` or `mcp` workspace, or a sibling binary (`fa`) | artifacts or JSON over a pipe | GATE-WORKER-01, GATE-FA-01 |
| **Oracle** | dev, lab and ingest tool (FF-ORA rows) | hashed outputs, labelled `Transferred` | version + binary digest; never linked; fixtures never regenerated from our output (E042) |
| **Pattern** | design copied, no code | none | cited in the consuming CONTRACT.md |

Mining's "Subprocess" posture (E034) is the Worker posture applied to a sibling binary.

### 30.5 Closures

| Closure | Workspace | Toolchain | asupersync | Members | Consumes | Exit condition |
|---|---|---|---|---|---|---|
| **main** | `/` | nightly-2026-08-31 | one, `=0.7.0`, `fforest-runtime` only | every `fforest-*` not below | fsci-* `=0.5.1`; fnx-algorithms `=0.4.1` (M2) | permanent |
| **ingest** | `ingest/` | nightly-2026-08-31 | one, fsqlite's (0.6.2 today), never named | `fforest-geo`, `fforest-ingest` | fsqlite `=0.5.1` via `fsqlite::blocking` | GATE-INT-FSQL-01 |
| **worker-fsim** | `worker-fsim/` | nightly-2026-07-06 | FrankenSim's one (path, 0.6.2 at the read) | `fforest-fsim-worker` (M2) | frankensim, asupersync, frankensqlite as `git archive` exports at FF-SIM-00 revs, in `vendor/` | GATE-FSIM-01 |
| **mcp** | `mcp/` | nightly-2026-08-25 | one, `=0.6.2` | `fforest-mcp` (M2) | fastmcp-rust `=0.14.0` | UA-FMCP-1; stays out of process |
| **FA** | none | FA's | none in any forestry graph | `fforest-fa-bridge` (M4) calls `fa` | FA binary at FF-FA-00 (§34.2) | none; linking needs a new ADR |

- **Workspace layout.** The root `Cargo.toml` declares `[workspace] exclude = ["ingest", "worker-fsim", "mcp"]`;
  each excluded directory is its own workspace with its own `Cargo.lock` and `rust-toolchain.toml`.
- **Never in main:** any FrankenSim, fsqlite, fastmcp or FA crate, external geo crates, PROJ/GDAL/PDAL FFI. **Never
  named:** `franken_kernel::Cx`, `franken_evidence`, `franken_decision` (in main only as asupersync dependencies),
  `fs_exec::Cx`, `fsqlite_types::cx::Cx`.
- **Own path dependencies across workspaces** reach only asupersync-free `fforest-*` crates (`fforest-core`,
  `fforest-claim`, the format modules of `fforest-landbase`), never `fforest-ledger` or `fforest-runtime`;
  `xtask check-runtime-ids` runs per workspace.
- **INV-SUB-1.** Exactly these cross a closure boundary, each with a frozen format and a golden-tested reader:

| Crossing | Direction | Format | Owner |
|---|---|---|---|
| sealed Landbase | ingest → main | FMT-LB-1 | P3A §13 |
| compiled corpus bundle (manifest, source records, quarantine reports, compiled tables) | ingest → main | FMT-CORPUS-1, embedding FMT-DATASRC-1 | P5B §33 |
| resolver snapshots | ingest → main | FMT-SNAP-1 | P2 §12 |
| worker reduced surfaces | worker-fsim → main | FMT-SURF-1 | §32.8 |
| FA intent, plan and reply JSON | main ↔ `fa` process | FMT-FAINTENT-1; FA's CLI JSON at FF-FA-00 | P3C §25 |
| CLI envelope | mcp ↔ main | FMT-ENV-1 | P4 §29 |

Files cross as FMT-CAS-1 objects under `exchange/<format-id>/<blake3>/`, written under a non-agent account (P5B
INV-DATA-9), read-only to agents, digest re-derived on open (P2 FFOREST-REF-218); pipe bytes are recorded to CAS
by the caller. Nothing else crosses (`xtask check-crossings`, GATE-SUB-01). Cost: four workspaces, three
toolchains; when fsqlite and fastmcp release on 0.7.x, only the worker closure remains (B1 §4).

### 30.6 Stack lock, allowlist and pin policy

`franken-stack.lock` (FMT-STACK-1, mining format, E054) has one row per foundation. Every row starts `candidate`
and becomes `admitted` only with its `Cargo.lock` line or binary digest recorded (DESIGN):

| Row | Repo | Posture | Closure | Pin | Confined to | Admitted |
|---|---|---|---|---|---|---|
| FF-AS-00 | asupersync | Consume | main | `=0.7.0`, defaults off, `slim-runtime-profile` (`Cargo.toml:199`: no http or child processes; narrows every consumer, `:196–198`) | `fforest-runtime` | M0 WP-00 |
| FF-SCI-00 | frankenscipy | Consume | main, ingest | `=0.5.1`, per crate imported; transitive effects recorded (P-7) | named modules | first use |
| FF-NX-00 | franken_networkx | Consume | main | fnx-algorithms `=0.4.1`; fnx-runtime's `asupersync-integration` off (asupersync `<0.7`, `fnx-runtime/Cargo.toml:19`) | `fforest-market::woodflow` | M2 |
| FF-FK-00 | franken-kernel/-evidence/-decision | Pattern (transitive via FF-AS-00) | main | `=0.7.0`, asupersync's | named by no forestry crate | OPEN-SUB-FK |
| FF-SQL-00 | frankensqlite | Consume | ingest | `=0.5.1` | `fforest-ingest::{gpkg,sources}` | M0 |
| FF-SIM-00 | frankensim | Lift + Data + Worker | main, worker-fsim | one rev for lifts, CardPin and worker (read `f2cc89fb85`), plus the asupersync and frankensqlite revs it exports [U: a triple that builds `--locked`] | §31.7 targets; `cards`; worker | M0 / M2 |
| FF-MCP-00 | fastmcp_rust | Consume | mcp | `=0.14.0` | `fforest-mcp` | M2 |
| FF-FA-00 | FA | Worker (binary) | FA | git rev + binary digest + exit-table digest (§34.2; plan read `b91345bc`) | `fforest-fa-bridge` | M4 |
| FF-ORA-* | GDAL/PROJ/PDAL [U], FVS by release tag (`2027.1.1`, C009), HiGHS, sqlite3 [U], `curl`, `bsdtar`, `pdftotext` | Oracle | none | version + binary digest | fixtures; ingest runners | per fixture |
| FF-PAT-* | mining lock, lifts, `deny.toml`, regions; robotics airlock | Pattern | none | commit read | CONTRACT.md | — |

Third-party allowlist (licence row and `deny.toml` check each), per closure. **main:** the packages FF-AS-00 pulls,
listed from its `Cargo.lock` at admission and importable by no forestry crate; serde and serde_json for envelope and
registries only (§29; E040); one signature crate for `HumanRoot` (OPEN-SUB-ED25519). **ingest:** fsqlite's closure;
`tiff` only if P3A's OPEN-GEO-TIFF admits it. Other M0 needs have std-only homes (DESIGN):

| Need (M0 consumer) | Posture | Home | Known answer |
|---|---|---|---|
| TOML registries | own subset parser (tables, arrays of tables, strings, integers, booleans) | `fforest-core::registry` | round trip of every registry file |
| SHA-256 for external bytes (P2 ADR-LEDGER-02; P2 OPEN-LEDGER-1) | own code, not an edit of lift L-01 | `fforest-core::sha256` | FIPS 180-4 vectors; 10⁴ inputs vs Oracle `shasum` |
| HTTP(S) fetch | Oracle `curl`; argv, headers, body digest in the `MirrorReceipt` | `fforest-ingest::mirror` | planted 404 → P5B FFOREST-REF-268, recorded |
| zip archives | Oracle `bsdtar`; member list and digests recorded | `fforest-ingest::mirror` | member digests equal the publisher's |
| CSV | own RFC 4180 reader | `fforest-ingest::dialects` | quarantine round trip, `rows_dropped == 0` |
| PDF text (TTPT, LDAF, BCTS) | Oracle `pdftotext -layout`, output untrusted | `fforest-ingest::quarantine` | one pinned issue per source parses |
| wall clock for receipts | the one ingest module allowed `SystemTime::now` | `fforest-ingest::clock` | `check-caps --closure ingest` lists only it |

A tool off its FF-ORA row is refused (FFOREST-REF-526); its outputs enter quarantine as `Transferred`. Every home
is reachable from ingest, which never links `fforest-ledger`.

Pin policy (DESIGN, B1 §6.2, kept by ADJ X2):

- **P-1.** Suite dependencies are exact crates.io pins. A git rev needs a stack-lock row naming its tag (or
  "untagged") and a fallback. Suite path dependencies exist only inside `worker-fsim`, and only into its
  `git archive` exports; no build reads a sibling's working tree.
- **P-2.** One asupersync package id per closure: `xtask check-runtime-ids` parses `cargo metadata` per workspace
  (GATE-SUB-01); `deny.toml` sets `multiple-versions = "deny"`, skips justified pair by pair
  (`franken_mining:deny.toml:227–243`).
- **P-3.** `asupersync =0.7.0`, defaults off, every feature named; nightly-only `nightly-outcome-try` (a default,
  `Cargo.toml:143`) stays off. A re-pin records the CHANGELOG breaking list (e.g. `CHANGELOG.md:774–783`).
- **P-4.** No persisted format holds a type from asupersync, FrankenSim, fsqlite, fastmcp or FA; durable formats
  live in S0/K crates (§31.5), so they never depend on a runtime version (E031).
- **P-5.** Forestry crates contain zero `#![feature]` (`xtask check-features`); when the suite leaves nightly,
  main changes one line.
- **P-6.** A quarterly drift record (GATE-SUB-02) re-runs the substrate probe (`b1_substrate_probe.py`), lists
  sibling moves since the last record, re-derives the CardPin blob ids (§32.5) and decides re-pin or no-op.
  Records are append-only.
- **P-7. Admission records transitive effects:** (a) features forced on crates forestry uses (fsci's `serde_json`
  `preserve_order` and `float_roundtrip`, `frankenscipy@v0.5.1:Cargo.toml:59`); (b) thread pools (rayon in
  fsci-sparse, fnx-algorithms); (c) each duplicate version with a `deny.toml` skip. asupersync 0.7.0 alone brings
  the nine pairs mining skips, eight via nkeys 0.4 → ed25519-dalek 2 (sha2 0.10.9 beside 0.11.1, digest, ...) plus
  syn 2/3; fsci-sparse and fnx-runtime only add users of sha2 0.10.9.
- **P-8.** Canonical JSON (claim ids, envelopes, briefs) comes from `fforest-core::canonical` (keys sorted
  bytewise, one shortest-round-trip float form), never from `serde_json::Map` order, which `preserve_order` changes.
- **P-9.** Each fsci or fnx entry point a kernel calls has a `kernels.toml` row (P2 OPEN-DET-1) naming its rayon
  use [U]; unless its replay digest is equal at 1 and 4 threads, the row carries a weaker class (P2 220).

### 30.7 The licence rider (ruling D-14)

- **FACT.** Nine siblings carry "MIT License (with OpenAI/Anthropic Rider)" in byte-identical 73-line `LICENSE`
  files (sha256 `32a82e0a5754…`): the seven consumed (asupersync, frankensqlite, frankenscipy, frankensim,
  franken_networkx, franken_accounting, fastmcp_rust), frankentui and franken_mining (2026-11-28; D-14; C094).
  asupersync and its in-repo franken_{kernel,evidence,decision} declare `LicenseRef-MIT-OpenAI-Anthropic-Rider`
  (`Cargo.toml:26`, `:5`), but those three published 0.7.0 crates and fsci-opt 0.5.1 ship no `LICENSE`.
- **FACT.** The rider (`asupersync/LICENSE:12–62`) defines "Restricted Parties" (`:18–22`); defines "use" to include
  executing, benchmarking, testing and incorporation into an "evaluation harness, or pipeline for machine learning
  or other automated systems" (`:34–39`); requires any distribution to include the rider unmodified (`:41–44`); and
  sets termination, remedies and "Affiliate" (`:46–62`).
- **FACT.** frankenscipy declares `license = "MIT"` (`Cargo.toml:29`) over a rider `LICENSE` (UA-FSCI-3);
  frankensqlite says "NOT permissive MIT" (`Cargo.toml:36–41`). An SPDX-only check under-reports the rider; mining
  admits rider crates by name only (`franken_mining:deny.toml:20`).
- **Owner decision (OPEN-SUB-RIDER), due M0, not gating M0 exit** (`fforest doctor` reports it open; R-08). Default:
  ship under the suite's licence with the rider unmodified; distribute only to allowlisted targets (none yet); the
  owner states how the rider applies to the agent-operated gym (CLI or MCP agents, gym runs, published results). The
  plan gives no legal analysis of the rider.
- **G-RIDER (DESIGN).** `xtask check-licences` reads `LICENSE` text, not SPDX, with a licence row per rider crate
  (asupersync's franken-* crates included); a crate published without one is checked against its repository's
  `LICENSE` at the tag. FrankenForestry's `LICENSE` and every release artifact contain `LICENSE:12–62` byte-equal.
  Targets come from `registries/distribution_targets.toml` (FMT-DISTTGT-1), owner-signed and empty by default. A
  release that omits or alters the rider, or names an unlisted target, is refused with P5B's FFOREST-REF-269
  RiderConditionUnmet (exit 7).

### 30.8 One `Cx`: KernelCtl and INV-CX-1…5

```rust
// fforest-core::kernelctl (S0; DESIGN). No asupersync type appears here.
pub trait CancelProbe { fn requested(&self) -> bool; }        // polled between stand-years or tiles
#[derive(Clone, Copy)] pub struct WorkBudget { pub stand_years: u64, pub solver_iters: u64 }
pub struct KernelCtl<'a> { pub seed: PhiloxKey, pub now: ForestTime, pub budget: WorkBudget,
                           pub determinism: DeterminismClass,   // P2 §12.4: the class the run was admitted at
                           pub cancel: &'a dyn CancelProbe }
// fforest-runtime (S1; DESIGN). The only crate that names asupersync.
pub struct ReplicatePlan { pub replicates: Vec<ReplicateId>, pub seed_root: PhiloxKey, pub budget_each: WorkBudget }
pub fn run_replicates<K: Kernel>(rt: &Runtime, plan: &ReplicatePlan, k: &K, inp: &K::Input)
    -> Result<Vec<(ReplicateId, K::Out)>, RuntimeRefusal>;    // sorted by ReplicateId
```

- **INV-CX-1.** Only `fforest-runtime` names `asupersync::` paths. `xtask check-caps` bans them elsewhere, with
  `SystemTime::now`, `Instant::now`, `thread::spawn`, runtime randomness and `open_child_region` (the mining S3(a)
  defect class, E032). Per closure, the exemptions are `fforest-runtime` in main and `fforest-ingest::clock` (wall
  clock) in ingest; `std::process::Command` is allowed only in ingest's FF-ORA runners, `fforest-fa-bridge`,
  `fforest-mcp`'s CLI dispatch, `fforest-verify::testpit` and `xtask`.
- **INV-CX-2.** Kernels take `KernelCtl` and nothing else from the runtime; `determinism` picks the math path (above
  the kernel's `kernels.toml` row, P2 FFOREST-REF-220). Budget exhaustion returns a partial result with its reason
  (exit 4), never a silent truncation. Stream keys derive from linked event ids, process family and member, entity
  and occurrence (ADJ X1 ruling 8).
- **INV-CX-3.** One region task per Monte Carlo replicate or spatial tile; synchronous struct-of-arrays inside;
  reductions in fixed replicate order. DERIVATION (inputs ASSUMED, FS-1: 2,500 stands × 30 years × 100 replicates
  = 7.5M stand-years; cost E113): a task per stand-year costs 7.5M × 4.4–10.7 µs = 33–80 s of spawn overhead and an
  unordered result; a task per replicate costs 100 × ≤ 10.7 µs ≈ 1.1 ms.
- **INV-CX-4.** No forestry crate names `franken_kernel::Cx` (`franken_kernel/src/lib.rs:528`, via FF-AS-00) or
  `fs_exec::Cx` (absent from main). `fsqlite_types::cx::Cx` appears only in ingest, behind `fsqlite::blocking` (a
  current-thread runtime owned by the calling thread, `frankensqlite/crates/fsqlite/src/blocking.rs:14–17`).
- **INV-CX-5.** LabRuntime tests cover protocols (cancel mid-replicate, region quiescence, checkpoint commit,
  supervisor restart), not compute; compute determinism is tested by replay digests (INV-P5; §12).

```rust
// xtask (DESIGN). FMT-STACK-1 is the TOML form of FoundationRow.
pub enum Posture { Consume, Lift, Data, Worker, Oracle, Pattern }
pub enum ClosureId { Main, Ingest, WorkerFsim, Mcp, ExternalFa }
pub enum Pin { CratesIo { exact: String }, GitRev { rev: String, tag: Option<String>, fallback: String },
               Export { revs: Vec<(String, String)> } /* worker-fsim: git archive per sibling */,
               Binary { rev: String, digest: Digest32, exit_table: Digest32 }, Tool { ver: String, sum: Digest32 } }
pub struct FoundationRow { pub id: String, pub repo: String, pub posture: Posture, pub closure: ClosureId,
    pub pin: Pin, pub features: Vec<String>, pub confined_to: Vec<String>, pub licence_text_header: String,
    pub licence_ruling: OpenId, pub admitted: Option<(LockLine, GateRecordId)>, pub exit_condition: String }
pub struct DriftRecord { pub at: String, pub probe: Digest32, pub moves: Vec<SiblingMove>, pub decision: String }
```

### 30.9 Refusals

5xx sub-ranges (spine §S10; P5A's also cover build discipline): 501–514 P3C §25 (FA bridge, incl. transport
outcomes 504–507); 515–529 §30–§31 (substrate, pins, Oracle tools, scope, layers, contracts); 530–549 §32 (cards,
surfaces, worker); 550–559 P5B (553 only); 560–569 FA link (563; 560–562 retired into P3C 505/506); 570–579 MCP
transport (cited by P4 §29.9); 580–599 reserved. Retired numbers are never reissued; 521 is now P5B's 269.

| Code | Name | Fires when | Exit | Fix named in the refusal |
|---|---|---|---|---|
| FFOREST-REF-515 | SecondRuntimeId | main, ingest or mcp resolves more than one asupersync package id | 8 | amend the stack-lock row, or move the crate to another closure |
| FFOREST-REF-516 | CxOutsideRuntime | asupersync path, wall clock, thread or process spawn, or runtime RNG outside its exempt crate or module (INV-CX-1) | 8 | take `KernelCtl`; submit a `ReplicatePlan`; spawn tools from an FF-ORA runner |
| FFOREST-REF-517 | FeatureGateInForestry | `#![feature]` in a forestry crate | 8 | remove it |
| FFOREST-REF-518 | UnpinnedDependency | suite dependency without an exact pin, or git rev without a row | 8 | `=x.y.z`, or add the row with tag and fallback |
| FFOREST-REF-519 | LiftDrift | lifted file's blob id or golden differs from its `lifts.toml` row | 8 | re-lift at the pin, or record the change |
| FFOREST-REF-520 | SiblingTypeInFormat | persisted format names an asupersync, FrankenSim, fsqlite, fastmcp or FA type | 8 | define the type in an S0/K crate |
| FFOREST-REF-522 | ClosureCrossing | a main crate depends on an ingest, worker or mcp crate; a banned crate enters main outside FF-AS-00's recorded set; a never-named path is named; or a crossing is off the INV-SUB-1 table (FA crates: 563) | 8 | exchange an INV-SUB-1 artifact |
| FFOREST-REF-526 | OracleToolUnpinned | an Oracle tool's version or binary digest differs from its FF-ORA row | 6 | install the pinned tool, or amend the row by drift record |
| FFOREST-REF-563 | FaLinkRefused | a package `fa` or `fa-*`, or one from the FA repository, in any forestry `Cargo.lock` (P3C GATE-FA-02) | 8 | use `fforest-fa-bridge` |
| FFOREST-REF-570 | McpCliMismatch | the sidecar's pinned `fforest` binary or verb-registry digest differs from the CLI's | 6 | rebuild the sidecar at the CLI's pin |
| FFOREST-REF-571 | McpEnvelopeLost | the CLI's FMT-ENV-1 reply did not reach the sidecar intact | 5; 9 after an `execute` verb | re-run a read verb; after `execute`, `fforest effect status <digest>` first (P4 §28) |

### 30.10 Verbs and what an agent sees

| Verb | Milestone, kind | Flags | Returns |
|---|---|---|---|
| `fforest substrate status` | M0, read | `--closure <id>`, `--json` | toolchain, asupersync ids, stack-lock rows and admission, licence rulings, days since last drift record |
| `fforest substrate drift` | M0, read (`--record`: prepare) | `--record`, `--since <date>` | sibling moves since the last record, each with the rows it touches |
| `fforest lift list` / `verify` | M0, read | `--id L-03` | lift and analogue rows, origin pin, golden status |

An agent may run these and prepare a stack-lock amendment (`--prepare` writes `docs/delivery/STACK-AMEND-*.md`); a
pin change merges only after human review, because it moves every downstream digest. FFOREST-REF-516 returns
`KernelCtl` and `run_replicates` as `next_actions`. No agent may add a dependency off the allowlist, edit a lifted
file, or name asupersync outside `fforest-runtime`. Every §30–§32 verb runs as the agent; none is an effect. Beyond
P4 §29.4's list, this part defines `registries/distribution_targets.toml` (FMT-DISTTGT-1) and `franken-stack.lock`.

### 30.11 Gates, bets and kills

| Gate | Check | Pass criterion | When |
|---|---|---|---|
| GATE-SUB-01 | per-workspace `cargo metadata`; `xtask check-runtime-ids`, `-caps`, `-features`, `-licences`, `-crossings` | main: 1 asupersync id, `=0.7.0`, lock line present; ingest, mcp ≤ 1; 0 `#![feature]`; 0 INV-CX-1 hits; a licence row per rider crate; only INV-SUB-1 crossings; skips = recorded pairs; P-7 probes; one LabRuntime protocol test | M0 (WP-00), every PR |
| GATE-SUB-02 | quarterly drift record | a record with a decision exists for the quarter | quarterly from M0 |
| GATE-INT-FSQL-02 | `fsqlite::blocking` reads the mirrored FIADB SQLite for TX and LA and one GeoPackage | per table, row count and canonical row hash equal a pinned `sqlite3` export [U: version]; per state file ≤ 30 min and ≤ 8 GiB peak RSS (ASSUMED; size in the `MirrorReceipt`) | M0 |
| GATE-INT-FSQL-01 | ingest joins main | crates.io fsqlite on asupersync ^0.7, or an admitted git-rev row at or after `2fd94f0f7`, and GATE-SUB-01 still shows 1 id | any time |

- **Arithmetic.** Deterministic checks. Planted negatives that must fail CI: fsqlite in main; `#![feature]` in
  `fforest-growth`; `use asupersync::Cx` in `fforest-market`; a rider crate without a row; a release without the
  rider; an `exchange/` file of an unlisted format; an unskipped duplicate; `SystemTime::now` in
  `fforest-ingest::sources`. P-7 probes: canonical-JSON goldens byte-equal with and without fsci in the graph;
  replay digests equal at 1 and 4 threads. Mining recorded PASS with no external crate in its graph (E067).
- **BET-B1-2.** One asupersync 0.7.0 id in main blocks no M0–M2 deliverable. Falsifier: a needed crate requires
  asupersync < 0.7 in process.
- **KILL-SUB-RUNTIME.** BET-B1-2 fires. Fallback: that crate moves behind a process boundary (Worker posture).
- **KILL-SUB-FSQL.** GATE-INT-FSQL-02 fails, or breaches its budget on two runs. Fallback: an Oracle-posture tool
  converts those sources to CSV/NDJSON outside every Cargo graph, hashed and labelled `Transferred` (C005/C006 b).
- **KILL-SUB-CLOSURES.** By M2, a crossing the INV-SUB-1 table lacks, or CI cost > 2× a single-graph build (B1 §4).
  Fallback: collapse each closure whose cause has resolved into main by a release on asupersync ^0.7 or an admitted
  git-rev row; a `[patch]` cannot unify `^0.6.2` with 0.7.0 (C004).

### 30.12 OPEN and what it does not claim

| OPEN | Question | Owner | Deadline | Fail-closed default |
|---|---|---|---|---|
| OPEN-SUB-RIDER | How the rider (`LICENSE:12–62`) applies here, in particular the agent-operated gym (D-14) | owner (`LICENSE:3` [U: same person]) | M0; not an exit gate (R-08) | §30.7 default; `doctor` reports it open |
| OPEN-SUB-ED25519 | Which pure-Rust signature crate carries `HumanRoot` (OPEN-B7-1); ed25519-dalek 2.2.0 is already in main via nkeys | lead + §28 owner | M2 | no `Real` releases |
| OPEN-SUB-FK | Admit `franken-decision =0.7.0` for decision-contract evaluation | §26 owner | M2 | Pattern only |

OPEN-GEO-TIFF (`tiff` inside ingest) is P3A §13's; this part enforces its answer in the ingest allowlist.
It does not claim asupersync is production-ready ("Experimental, pre-1.0", E105), that LabRuntime covers every
interleaving (E112), that the closure split is free, or any reading of any licence.

## 31. Crate atlas, layers and scope control

### 31.1 What it owns and decisions served

This section owns which crates and modules exist at each milestone, their layer, their contract and the lift
registry. It serves the costliest early mistake in the model project: breadth before one trusted loop (mining
planned 59 crates and a 1.18M-LOC envelope, then built 42 with phase-A crates missing and M0 open; E037, E057,
E058), and LOC budgets that became standing allowances (17 BUDGET-AMEND files, E059).

### 31.2 Verdicts on method

| Candidate | Verdict | Role |
|---|---|---|
| LOC ceilings as the control (mining E037; B1 SCOPE-3) | KILL as a control (X2 E-02; ADJ X2) | reported by `fforest scope status` |
| ≤ 8 open crates as the control (B1 SCOPE-1) | AMEND to an alarm (M0 needs 11 crates open) | WIP alarm after M1 |
| Milestone-locked crate and verb allowlists (B5 GATE-FF-WEDGE-LOCK, -SURFACE-LOCK) | SURVIVE (ADJ X2 SCOPE) | GATE-SCOPE-01 |
| B1's 14 phase-A crates | AMEND: modules (spine §S9) | crates when earned |
| Phase-gated creation (B1 SCOPE-2) | SURVIVE | a crate needs its milestone open and its first gate test |

### 31.3 Decisions

- **ADR-SCOPE-01 — Modules first, crates when earned; the atlas is spine §S9.** Why: a module written with its
  future boundary splits mechanically at its unlock; a crate created early stays open until its neighbours close
  (X2 E-02).
- **ADR-SCOPE-02 — Milestone-locked crate and verb allowlists are the control; main ≤ 12 crates through M1; a WIP
  alarm at > 8 active crates after M1.** Why: mining's constraint was closure, not typing speed (≈ 19.3k lines/day,
  X-B1-10).
- **ADR-SCOPE-03 — LOC is reported, never a control.** Why: the owner wrote "I don't care at all about LoC budgets,
  they are dumb" (`franken_mining:docs/delivery/BUDGET-AMEND-017-fmine-cli.md:33`); mining's amendments recreated the
  ceremony RULE 0.1 bans (E061, E064).
- **ADR-SCOPE-04 — Every crate and boundary module has an xtask-checked contract.** Why: a fresh agent must use a
  capability from `robot-docs` and its contract alone (§0.4 criteria 2 and 7).
- **ADR-LIFT-01 — Lifts copy files from the FrankenSim origin, never from mining's copies.** Why: one provenance
  chain per file; mining's adapted versions are Pattern only (B1 §6.1).
- **ADR-LIFT-02 — The fs-atmo lift is killed; canopy wind is downstream.** Why: `fs-atmo` caps z0 at `MAX_Z0_M =
  1.0` m (`frankensim/crates/fs-atmo/src/lib.rs:49`, enforced `:108–112`) and d at 1 m (`:118–123`), so a lift
  refuses every forest canopy (ADJ X2); `fforest-hazard` (M2, §21) writes the log law with d, z0 > 1 m.
- **ADR-LIFT-03 — fs-evidence colour algebra is an analogue.** Why: `fs-evidence/src/color.rs:19` imports four
  types from a 68 kB `lib.rs` whose `ValidityDomain` holds `fs_qty::QuantitySpec` (`lib.rs:472–475`), so a lift
  would be a rewrite; `fforest-claim` owns the persisted evidence classes (ADJ X2).

### 31.4 The atlas (spine §S9; ruled)

Control is ADR-SCOPE-02, enforced by `xtask check-allowlist` (GATE-SCOPE-01). A "module" below is a `mod` inside
the named M0–M1 crate, written with its future boundary (own CONTRACT section, no back-edges) so the split at its
unlock is mechanical.

| Workspace | Crate (M0–M1) | Modules at M0–M1 → later crates (unlock) | Owns |
|---|---|---|---|
| main | `xtask` | — | allowlist, lifts, caps, registry generation, gate records |
| main | `fforest-core` | `ids`, `units`, `time`, `money`, `refusal`, `kernelctl`, `authz` (→ `fforest-authz` M2), `lift`, `sha256`, `canonical`, `registry`, `data_contract` | ids, `Qty` and bases, `ForestTime`, money basis, refusal registry types, KernelCtl, WorldKind/action-class/mandate types, lifted kernels, canonical JSON, registry reader, data-contract types (§33.4) |
| main | `fforest-claim` | `claim`, `measurand`, `absence`, `uu`, `guards` | Claim, evidence classes, knowledge states, World/Contract/Counterfactual, A0–A4, UU forms, NL rules |
| main | `fforest-ledger` | `cas`, `ledger`, `witness`, `replay`, `forecast_registry` | append-only ledger, CAS, author segmentation, register-before-resolve |
| main | `fforest-runtime` | — | sole asupersync `=0.7.0` owner; regions, budgets, cancellation; kernels never see `Cx` |
| main | `fforest-landbase` | `manifest`, `coverage`, `terrain`, `network`, `amend` | sealed coordinate-free Landbase (30 m grid + exact polygon coverage + terrain + network) |
| main | `fforest-growth` | `state`, `families`, `inventory` (→ `fforest-belief` M2), `regen`, `fit`, `cards` (→ `fforest-cards` M2) | forest state, growth/mortality/regeneration families, inventory belief, card corpus reader |
| main | `fforest-market` | `woodflow` (→ M2), `value` (→ M2), `market`, `contracts`, `regime` | bucking/merchandising, haul, sale/contract forms, wood-basket market, LEV/DCF/continuation |
| main | `fforest-gym` | `gen`, `env`, `policy`, `baselines`, `arena` (→ split M2) | sealed worlds, env kernel, policy artifacts on a frozen interpreter, baselines, confirmation requests |
| main | `fforest-verify` | `testpit`, `scores`, `monitors`, `gates`, `forecast` | known answers, oracles, planted exploits, proper scores, e-processes, gate records |
| main | `fforest-cli` | `verbs` (generated from `registries/verbs.toml`), `envelope`, `robot_docs` | binary `fforest` |
| main (bin) | `fforest-sealer` | bin target of `fforest-gym`, not a separate crate | separate-OS-user process holding sealed worlds, seeds and scorer secrets (INV-P1; C015) |
| ingest | `fforest-geo` | `crs`, `vector`, `raster`, `cog`, `gpkg`, `shp`, `las` | CRS subset and formats (ingest closure only) |
| ingest | `fforest-ingest` | `mirror`, `sources`, `licence`, `confidentiality`, `quarantine`, `dialects`, `compile` | mirrors, licence tiers, confidentiality, quarantine → compiled Landbase + corpora |
| M2 unlock | `fforest-schedule`, `fforest-belief`, `fforest-mill`, `fforest-hazard` (event set, damage, contrast lane, survey/absence, insurance module), `fforest-obligations`, `fforest-authz`, `fforest-authd` (bin, separate OS user), `fforest-effects`, `fforest-field`, `fforest-mcp` (own closure), `fforest-cards`, `fforest-woodflow`, `fforest-value`, `fforest-score` | | |
| M3 unlock | `fforest-carbon`, `fforest-bench-pnwbc` (spatial PNW/BC lane) | | |
| M4 unlock | `fforest-capital` (acquisition/disposition/HBU), `fforest-fa-bridge` (subprocess `fa --json`), accounting pack | | |
| worker | `fforest-fsim-worker` (separate workspace, nightly-2026-07-06, FrankenSim path deps) | M2+ | kiln, char/pyrolysis, stem-to-board studies → reduced surfaces and cards |

Counts: M0–M1 main has 11 crates and 1 bin target (≤ 12 crates; one slot held, OPEN-SCOPE-1), ingest 2; M2 unlocks
13 main crates plus `fforest-mcp` and the worker, so opening all 13 at once would trip the alarm of 8 (⌈13/8⌉ = 2
waves). Lifts land in `fforest-core::lift::{hash, det, philox, qmc}`, `fforest-verify::monitors::eproc` and
`fforest-geo`.

### 31.5 Layers and dependency law (DESIGN)

| Layer | Crates or modules | May depend on |
|---|---|---|
| S0 core | `fforest-core` (incl. `lift`) | std only |
| K kernels and formats | `fforest-claim`, `-landbase`, `-growth`, `-market`, `-gym::{gen,env,policy,baselines}`, `-verify::{scores,monitors,forecast}` | S0 and K rows above them; never S1 |
| S1 state and runtime | `fforest-ledger`, `fforest-runtime` | K, S0 |
| E orchestration | `fforest-gym::arena`, replicate drivers | S1, K, S0 |
| V ingest (own closure) | `fforest-geo`, `fforest-ingest` | asupersync-free K and S0 |
| U surface | `fforest-cli`; `fforest-mcp` (own closure, through the CLI) | all above; no authority path (§28) |
| T verification | `xtask`, `fforest-verify::{testpit,gates}` | everything; never a production dependency |

Kernels sit below the runtime, so INV-CX-1 is a layer property as well as a grep. `xtask check-layers` reads `use`
paths per module, so the rule holds inside crates that mix layers before their split (GATE-LAYER-01).

### 31.6 Contract requirements

Every crate has `CONTRACT.md`, and each boundary module a section of the same shape. `xtask check-contracts`
(GATE-CONTRACT-01) requires nine headings: (1) purpose, layer, closure, unlock; (2) owns / does not own, with the
owner of each excluded concern; (3) public types and `FMT-*` formats with version and determinism class; (4)
`INV-*` and `G-*`; (5) refusals with exit and fix, each in `refusals.toml`; (6) no-claims; (7) stack-lock rows,
lifts and analogues; (8) verbs and gates; (9) split or retirement condition. The check runs both ways (GATE-REG-01).

### 31.7 The lift registry

`registries/lifts.toml` (FMT-LIFT-1) holds `[[lift]]` and `[[analogue]]` rows with origin git blob ids, so
GATE-LIFT-01 detects drift without a FrankenSim build. Each lifted file opens with
`//! Provenance: frankensim <path> @ <commit>; licence <id>; Changes: <list>; Left out: <list>` (E035).

| Id | Origin (FrankenSim `f2cc89fb85`) | Target | Closure facts | Golden | Gate |
|---|---|---|---|---|---|
| L-01 | `fs-blake3/src/lib.rs` (806 lines); `identity.rs` (6,498 lines) left out and `pub mod identity` (`lib.rs:29`) removed, recorded | `lift::hash` | crate has no dependencies | BLAKE3 vectors; 10⁴ random inputs equal to origin | M0 |
| L-02 | `fs-math/src/{det.rs, det/extended.rs, dd.rs, eft.rs}` (844 + 110 + 269 + 137 lines) | `lift::det` | `det.rs:24` `mod extended;`; `extended.rs:3` uses `crate::dd::Dd`; `dd.rs:15` uses `eft` | fixed-order sums equal on 10⁴ vectors | M0 |
| L-03 | `fs-rand/src/philox.rs` (171 lines, no `use`) | `lift::philox` | stream keys are forestry's (ADJ X1 ruling 8); `Stream`/`StreamKey` not lifted | 10⁴ draws × 16 keys bit-equal | M0 |
| L-04 | `fs-eproc` whole crate (`lib.rs`, `bernoulli.rs`, `hardening.rs`; 1,303 non-blank lines) | `fforest-verify::monitors::eproc` | `lib.rs:32` `use fs_math::det` resolves to L-02 | 10³ e-process paths equal | M0 |
| L-05 | `fs-ivl/src/{expansion.rs, predicates.rs}` (309 + 1,047 non-blank) | `fforest-geo::vector::predicates` | `expansion.rs:27` uses only `fs_math::eft`; `predicates.rs:37` uses `crate::expansion` | origin's degenerate-orientation cases | M1 (with `fforest-geo`) |
| L-06 | `fs-rand/src/qmc.rs` `:30–31` (`MAX_SOBOL_DIM = 10`) and `:47–217` (`JOE_KUO`, `BITS`, `Sobol`, `owen_scramble`); left out: imports `:24–28`, CBC envelope `:33–45`, lattice `:219–` | `lift::qmc` | Owen scrambling (`:199–216`) uses `Stream`, so it is changed to draw from L-03 under forestry keys (recorded) | unscrambled points bit-equal for dims 1–10 on 10⁴ points; origin's stratification tests | M0 |

L-06 has a consumer: `fforest-growth::families` mixes realization members with Sobol/Owen points (P3A ADR-GROW-03).
Active quasi-random dimensions are capped at 10 and other axes take keyed Philox draws (ADJ X7 ruling 3) until
UA-FSIM-13 lands.

| Analogue | Pattern of | Target | Why not a lift |
|---|---|---|---|
| A-01 | `fs-evidence` `color`, `claim_class`, `useful_bound` (Verified / Validated(regime) / Estimated, E132) | `fforest-claim::claim` | fs-qty coupling (ADR-LIFT-03) |
| A-02 | `fs-atmo` `FlatSiteLogLaw` | `fforest-hazard` canopy wind (M2) | z0, d capped at 1 m (ADR-LIFT-02) |
| A-03 | `fs-voi` (decision-changing information ranking) | `fforest-growth::inventory` (→ `fforest-belief`) cruise targeting | reaches fs-qty (X-B1-6) |
| A-04 | `fs-robust` (CVaR) | `fforest-market::value` | reaches fs-qty (X-B1-6) |
| A-05 | `fs-assimilate` EnSRF | not built in phase A (OPEN-B2-7: particle reweighting) | reaches fs-exec (X-B1-6) |

### 31.8 Types and invariants

```rust
pub struct MilestoneAllowlist {                  // FMT-ALLOW-1: registries/allowlist.toml (DESIGN)
    pub milestone: Milestone, pub crates: BTreeMap<ClosureId, Vec<CrateName>>,
    pub bins: Vec<(CrateName, BinName)>,         // M0: fforest-cli/fforest, fforest-gym/fforest-sealer; M2 authd
    pub max_main_crates: Option<u16>,            // Some(12) for M0 and M1
    pub verb_milestone_ceiling: Milestone }      // a verbs.toml row with milestone > this fails
pub struct WipAlarm { pub after: Milestone, pub max_active: u16, pub window_days: u16 } // M1, 8, 14
```

"Under active change" means a commit in the trailing 14 days on a crate that is not Implemented (§0.4).

- **INV-SCOPE-1.** No workspace member, crate directory, bin target or verb exists outside the active allowlist.
- **INV-SCOPE-2.** A boundary module imports only from lower layers and its own submodules; siblings use its API.
- **INV-SCOPE-3.** A lifted file is never edited in place; a change is a new row or an analogue.

### 31.9 Refusals, verbs and what an agent sees

| Code | Name | Fires when | Exit | Fix |
|---|---|---|---|---|
| FFOREST-REF-523 | NotOnAllowlist | build time: a member, crate directory, bin target or `verbs.toml` row belongs to a later milestone (running an absent verb is P4 322) | 8 | wait for the unlock, or draft an allowlist amendment for owner ratification |
| FFOREST-REF-524 | LayerBackEdge | a module imports from a layer above it | 8 | move the type down, or invert through a trait |
| FFOREST-REF-525 | ContractIncomplete | a contract lacks a heading or cites an unknown code, lift or verb | 8 | the missing heading or row is named |

`fforest scope status [--json]` (M0, read) shows the active milestone, allowlists per closure, crates under active
change against the alarm, LOC per crate (reported only), and the next unlock with the gates it waits on. `fforest
crate contract <crate> [--section refusals]` (M0, read) returns the parsed contract with links to verbs and gates.
An agent may draft an allowlist amendment; the owner ratifies. It may not add a later milestone's crate or verb.

### 31.10 Gates, bets and kills

| Gate | Check | Pass criterion | When |
|---|---|---|---|
| GATE-SCOPE-01 | `xtask check-allowlist` on members, `crates/*`, bins and `verbs.toml` | 0 items outside the allowlist; 0 verbs above the active milestone; main ≤ 12 through M1; alarm (not block) above 8 for > 14 days | M0, every PR |
| GATE-LAYER-01 | `xtask check-layers` | 0 back-edges across §31.5 | M0, every PR |
| GATE-CONTRACT-01 | `xtask check-contracts` | nine headings everywhere; 0 dangling citations | M0, every PR |
| GATE-LIFT-01 | lifts against origin blob ids and goldens at the pin | every row whose gate milestone is reached is equal | per row (L-05 M1, others M0); each re-pin |

- **Arithmetic.** Deterministic checks; the record lists planted negatives that must fail: `crates/fforest-carbon`
  at M0; a `fforest-authd` bin at M0; a verb with `milestone = "M3"` at M0; a twelfth main crate at M1; `use
  fforest_runtime` in `fforest-growth::state`; a one-byte edit to a lifted file.
- **BET-B1-4.** The lifted closure is bit-identical to its origin (for L-06, the unscrambled points). Falsifier: a
  golden mismatch at the pin. Fallback: that row becomes an analogue with its own known answers.

### 31.11 OPEN and what it does not claim

| OPEN | Question | Owner | Deadline | Fail-closed default |
|---|---|---|---|---|
| OPEN-SCOPE-1 | Use of the twelfth main slot through M1 (candidate: an early `fforest-gym::arena` split for the confirmation lane) | lead; owner ratifies | M1 | unused |

It does not claim the atlas is the final crate set (unlock rows are not commitments), or that LOC predicts effort.

## 32. FrankenSim and matdb expansion program

### 32.1 What it owns and decisions served

This section owns how FrankenForestry uses and expands FrankenSim's materials database: which cards go upstream or
stay downstream, how matdb data are read, what the worker computes, and when forestry may link FrankenSim. It serves
the owner's requirement to "really leverage and expand on frankensim and frankensim's existing elaborate materials
database" (E002) inside FrankenSim's rules, and decisions that need wood physics: weight-scaled sales and biomass
(basic SG), carbon, windthrow (green MOE, MOR), kilns and recovery, and fire contrasts (char).

| Base fact (FACT) | Anchor |
|---|---|
| 35 clear-wood species packs (33 FPL-GTR-282, 2 GTR-190); all carry bending MOE and SG | E154, E155 |
| A full 12% strength set in 7 of 33 GTR-282 packs (≈ 21%); every MOR row valid only at 12% MC | E156, E158 |
| `WoodMoistureLaw::from_card` reads five claims: bending MOE at 12%, green bending modulus, Mp, `volumetric_shrinkage_green_to_ovendry`, `fiber_saturation_moisture_content` | `frankensim/crates/fs-material/src/wood_moisture.rs:151–176` |
| Loblolly has MOE (`:40`), shrinkage 12.3% (`:16`) and FSP 30% (`:22`) but no green MOE or Mp; coast Douglas-fir and western hemlock also lack both; the law refuses all three | `pine-loblolly-fpl-gtr282/properties.tsv`; `grep -c` 2026-11-28 |
| No shortleaf pine, red alder or Pacific silver fir pack; no soil, fuel, allometry, biomass, bark or char-rate bundle | `ls data/matdb/seed-v1`; E162, E164 |
| `matdb.pack` is frozen at schema 8; a bump needs a migration test and a same-commit policy record | `schema-policy.json:433–439`; `fs-matdb/src/pack.rs:34` |
| Until Component v1 (v0 today) accepted work is the menu (compile repairs, Components, adapters, kernel slices, card data, oracle tests for existing leaf laws); uncompiled source goes as `git format-patch` marked UNCOMPILED | `frankensim/AGENTS.md:262–265,283–293`; `fs-ports/CONTRACT.md:102` |
| 27 registered capabilities: 10 at L1, 17 at L2, none above | `capability-maturity.json`; E136 |
| fs-porous is a 1D multiphase solver with kitchen species and ports; van Genuchten is only its capillary closure | `fs-porous/CONTRACT.md:54,64,71` |

### 32.2 Verdicts on method

| Candidate | Verdict | Role |
|---|---|---|
| Every forestry card upstream, incl. allometry, growth, kiln schedules (H-B1-G) | KILL (X2 UPHOLD) | — |
| Physical-property data + oracle tests upstream; biological, economic, recipe cards downstream; landed packs data-consumed (H-B1-H) | SURVIVE, amended (ADJ X2) | this section |
| Soil van Genuchten upstream (B1 P4) | KILL for now (ADJ X2) | downstream, with fuels |
| One GATE-CARD-01 coupling M0 data checks to the M2 worker | AMEND (ADJ X2) | GATE-CARD-01a (M0), 01b (M2) |
| A FrankenSim CLI with `--json` as subprocess (R3 §11.4) | not adopted: no such surface verified [U] | our worker binary |
| Path airlock as in robotics (P00-OBS-3) | Pattern, graduation only | `fforest-simbridge` after GATE-FSIM-01 |
| Mining's domain data commit `197a837fca` | Pattern for bundle shape; predates the 2026-11-09 rules (E178) | card data and tests only |

### 32.3 Decisions

- **ADR-FSIM-01 — Upstream only physical-property card data plus oracle tests, through FrankenSim's landing
  lane.** Why: both are on the menu (`AGENTS.md:262–265`); behaviour is computed, never put in (Rule 2).
- **ADR-FSIM-02 — Forestry data-consumes seed-v1 bundles at a pinned commit.** Why: a contributed card is read
  back, not hand-copied, so each physical value has one source (H-B1-H amendment).
- **ADR-FSIM-03 — Biological, economic, recipe cards are downstream (`fforest-growth::cards` → `fforest-cards` M2).**
  Why: pack v8 is frozen; allometry and growth are correlations (D6, E133); kiln schedules are recipes.
- **ADR-FSIM-04 — Soil van Genuchten and wildland fuels (models, particle constants) are downstream.** Why: no
  upstream law consumes them; they graduate when FrankenSim owns a soil-hydrology or fire-spread law.
- **ADR-FSIM-05 — Worker studies emit reduced surfaces, each a Claim at most Estimated.** Why: reduced fidelity is
  a lane (D7, E134); validation needs an external `fs-vvreg` corpus (L4, E135) no wood capability has.
- **ADR-FSIM-06 — No direct FrankenSim consumption in M0–M3 (H-B1-B KILL); graduation only through
  GATE-FSIM-01.** Why: Component v0, a path-only build on another nightly, nothing above L2.

### 32.4 The placement table

Upstream packs are numbered by program priority; P4 (soil) is retired to downstream.

| Pack | Content | Upstream consumer | Placement | Needed | Serves |
|---|---|---|---|---|---|
| **P1** | `specific_gravity_basic` (green volume, ovendry mass), page-cited; FS-1 pines first | none (queryable) | upstream, no schema change (UA-FSIM-1) | M1 | green-ton sales (FS-1), biomass, carbon |
| **P2** | carbon mass fraction of dry wood; bark SG, volume fraction, carbon fraction | none (queryable) | upstream (UA-FSIM-2) | M1 | carbon (§22), residues (§18) |
| **P3a** | green bending MOE and Mp for loblolly, coast Douglas-fir, western hemlock | `WoodMoistureLaw` | upstream (UA-FSIM-3) | M1 | windthrow stiffness (§21), lumber (§18) |
| **P3b** | green and 12% strength completion; DERIVATION ≈ 33 × 10 × 2 = 660 − ≈ 50 present ≈ 610 claims (B1 §6.7) | strength laws [U] | upstream (UA-FSIM-4) | M2 | green-MOR breakage (§21), grade yield (§18) |
| **P3c** | new packs: shortleaf pine, red alder, Pacific silver fir | as P3a/P3b | upstream (UA-FSIM-5) | M1–M2 | FS-1/FS-2 species |
| **P5a** | wood-board description, Hailwood–Horrobin EMC adapter, analytical-diffusion oracle on fs-porous | fs-porous | upstream (UA-FSIM-6); schedules are not matdb | M2 | kiln surfaces (§18) |
| **P5b** | wood virgin-to-char card on the fs-thermal pyrolysis slab; HHV; char-rate oracle | fs-thermal slab | upstream (UA-FSIM-7) | M3 | bark and fire contrasts (§21), boiler residues |
| down | allometry, taper, site index, growth, mortality, regeneration, bark-thickness equations, log rules, prices, costs, mill recovery, kiln schedules, pulp fibre, fuels, soil van Genuchten | — | `cards` corpus | as needed | Parts III–IV |
| refused | standards tables (NDS, AWPA, APA, TAPPI) pending OPEN-CARD-STD; spatial observations in any card | — | excluded; spatial data is Landbase and Claims (§9, §13) | — | — |

**Hazard (FACT + [U]).** Loblolly's only pack SG is 0.51 at 12% MC (`properties.tsv:35`; X-B1-12); the handbook's
basic SG for loblolly is 0.47 [U: to be transcribed with page citation]. Reading "specific_gravity" as basic
overstates biomass and carbon by 0.51 / 0.47 − 1 = 8.5%. Hence SG basis is a type (§8) and P1 uses its own name.

### 32.5 The Data posture and the downstream corpus

- **Pin.** `xtask cards sync --pin <rev>` reads bundles with `git show <rev>:<path>` and writes FMT-CARDPIN-1 (path,
  blob id, BLAKE3, rows used) for the never-edited cache `corpus/fsim-seed-v1/<rev>/`. GATE-CARD-01a checks BLAKE3
  offline on every PR; blob ids are re-derived at sync and in each drift record (P-6).
- **Landed only.** A bundle is read only at the pinned commit on FrankenSim `main`; for a pack in review its
  labelled downstream twin is used (INV-CARD-1).
- **Reader.** `fforest-growth::cards` parses `material-tsv-v1` rows (`xtask/src/matdb_pack.rs:123`) into Claims with
  unit, basis, validity box, evidence class and source (pack @ rev, line). It implements the handbook forms
  forestry needs (Eq. 4-9 shrinkage, Eq. 5-3 moisture adjustment) as analogues of fs-material, never linking it.
- **Basis mapping.** A GTR-282 `specific_gravity` maps to `SgBasis::AtMoisture(12%)`; `specific_gravity_basic` to
  `SgBasis::Basic`; a `dimensional` moisture axis maps to dry basis only through an explicit per-pack row. An
  unmapped property is refused (FFOREST-REF-531), never guessed.
- **Downstream corpus.** Format-identical to FrankenSim (`material-tsv-v1`; `constitutive-v1` for allometry, taper,
  growth), so a card that later lands upstream retires by a pin bump. Biological and economic cards are capped at
  Estimated or ModelledCalibrated until a regime holdout exists (D6).

### 32.6 Schema asks S-1…S-5

| Ask | What | FACT basis | Upstream cost | Convention now (fail-closed) |
|---|---|---|---|---|
| S-1 (UA-FSIM-8) | wood packs declare a `moisture-dry-mass` axis; a "green" (above FSP, open-ended) validity convention | grammar maps `moisture-dry-mass` (`matdb_pack.rs:1457–1466`) and `ResolvedWoodMoisture::from_card` accepts it (`wood_moisture.rs:281–293`); no seed-v1 file uses it (Sitka: `dimensional`, `manifest.tsv:10`) | data migration and tests | forestry packs declare it; untagged axes refused |
| S-2 (UA-FSIM-9) | SG-basis naming convention in a guide | precedent `specific_gravity_green_basis` (GTR-190 packs, E157) | documentation | `specific_gravity_basic`, `specific_gravity_ovendry_volume_at_12pct` |
| S-3 (UA-FSIM-10) | population variability distinct from measurement uncertainty | `UncertaintyModel` = `Unstated`, `HalfWidth`, `RelativeHalfWidth` (`fs-matdb/src/lib.rs:946–957`) | pack v8 → v9 | separate `*_cv` / `*_sd` claims; a CV is never an error bar |
| S-4 (UA-FSIM-11) | categorical claims (durability class, grade, fuel model) | no categorical value kind (X-B1-12) | value kind or convention | integer selector axis plus code table (R3 §6.4) |
| S-5 | spatial observations | — | not asked: refused by design | Landbase supports (§9, §13) |

### 32.7 The landing lane

Each pack is a complete bundle: `manifest.tsv`, `properties.tsv`, a page-cited `FORESTRY_*.md` guide and an
`xtask/tests/forestry_*.rs` oracle test through the consuming law (P3a: `WoodMoistureLaw::from_card` succeeds and
Eq. 5-3 reproduces the handbook example; P1/P2: a query test). It goes to FrankenSim's coordinator as `git
format-patch` marked UNCOMPILED, or compiled when the host allows; forestry never pushes (INV-UA-1). Each starts a
12-week clock (BET-B1-3). Card pull requests start in M1 (IW-14); nothing waits on them, because twins carry the same
rows. Whether "card data" covers P1/P2 is the owner's reading (OPEN-FSIM-CARDDATA).

### 32.8 Worker studies and reduced surfaces

The worker (`worker-fsim/`, `fforest-fsim-worker`, M2) is a batch binary built against the FF-SIM-00
exports (§30.5). It runs studies offline; the gym and mill model call surfaces, never the worker (INV-WORKER-1).

| Study | Carrier | Inputs (downstream data) | Output surface | Use |
|---|---|---|---|---|
| WS-KILN | fs-porous + P5a board and EMC adapter | schedules (GTR-57 / AH-188 [U]); species, thickness, MC bin | drying time, final-MC distribution, energy proxy, stress flags | §18, M2 |
| WS-CHAR | fs-thermal pyrolysis slab + P5b card | heat flux × duration; bark and wood cards | char depth vs time and flux; bark insulation | bounded contrasts (§21, ADJ X6), M3 |
| WS-STEM | stem geometry, certified volume (fs-rep-sdf, fs-geocon [U: 256³ cap]; R3 §11.2 C) | log classes, sawing patterns | geometric recovery (ft³, nominal bd ft); grade mix stays downstream | §17/§18 (IW-14), M3 |

- **Budget (DERIVATION, inputs ASSUMED, B1 T-C3).** WS-KILN: 3 species × 4 thicknesses × 5 schedules × 5 MC bins =
  300 runs per pin; at 10 s per run, 3,000 s ≈ 50 min once per pin.
- **Bucking stays downstream** in `fforest-market::woodflow` (DP over stem segments per mill price matrix; R3
  §11.2 D). A kiln case needs a declared sorption closure; GAB is never fitted silently (OPEN-FSIM-EMC; REF-535).

FMT-SURF-1 (DESIGN), written by the worker's own minimal writer and read in main by a golden-tested reader:

```rust
pub struct SurfaceHeader { pub study: StudyId, pub fsim_rev: String, pub worker_digest: Digest32,
    pub toolchain: String, pub inputs: Vec<InputRecord>,  // downstream cards and schedules, with digests
    pub axes: Vec<SurfaceAxis>, pub validity: ValidityBox, pub class: EvidenceClass } // ≤ Estimated
pub struct SurfaceArtifact { pub header: SurfaceHeader, pub values: Vec<f64>, pub digest: Digest32 } // BLAKE3
```

### 32.9 Graduation path

GATE-FSIM-01 opens direct consumption only when FrankenSim resolves main's asupersync version (`cargo metadata` on
both), uses the suite or stable toolchain, versions its sibling dependencies, and has Component v1 (v0 today).
Then an optional `fforest-simbridge` may join main behind feature groups in robotics' airlock shape (P00-OBS-3),
no persisted type naming a FrankenSim type (P-4); earliest review M4.

### 32.10 Types and invariants (DESIGN)

```rust
pub struct CardPin { pub fsim_rev: String, pub bundles: Vec<(String, GitBlobId, Digest32)> } // FMT-CARDPIN-1
pub enum CardSource { Upstream { bundle: String, rev: String, line: u32 },
                      Downstream { card: CardId, twin_of: Option<UpstreamAskId> } }
pub struct CardClaim { pub property: PropertyName, pub value: Qty, pub basis: Basis, pub validity: ValidityBox,
                       pub class: EvidenceClass, pub source: CardSource }
pub struct LawCompleteness { pub law: LawId, pub species: SpeciesId, pub present: Vec<PropertyName>,
                             pub missing: Vec<PropertyName> }   // WoodMoistureLaw, loblolly: 3 present, 2 missing
```

- **INV-CARD-1.** Only bundles landed at the pin are read; a twin used for an unlanded card says so in its source.
- **INV-CARD-2.** Every SG and moisture value carries an explicit basis, from a property name or a typed axis.
- **INV-CARD-3.** A law analogue runs only on a card complete for that law (`LawCompleteness`).
- **INV-WORKER-1.** Surfaces are at most Estimated until an external corpus covers the study's regime; the gym
  calls surfaces, never the worker, inside a step.
- **INV-UA-1.** Forestry never writes to a sibling repository; contributions are patches to its coordinator.

### 32.11 Refusals

| Code | Name | Fires when | Exit | Fix |
|---|---|---|---|---|
| FFOREST-REF-530 | CardPinMismatch | cached bundle's BLAKE3 differs from its CardPin row, or at sync its blob id differs from the pinned commit | 6 | `xtask cards sync --pin <rev>` |
| FFOREST-REF-531 | CardBasisUnmapped | a consumed SG or moisture property has no basis mapping | 3 | add a convention row or use the basis-named property |
| FFOREST-REF-532 | CardIncompleteForLaw | a law analogue meets a card missing a required claim | 3 | names the missing claims and the ask (e.g. UA-FSIM-3) or twin |
| FFOREST-REF-533 | SurfaceOutsideValidity | a surface is queried outside its validity box | 3 | nearest in-box point and the study that would extend it |
| FFOREST-REF-534 | SurfaceProvenanceMismatch | surface's FrankenSim rev or worker digest is not the locked one | 6 | re-run the study at the pin |
| FFOREST-REF-535 | WorkerClosureUndeclared | a kiln case has no declared sorption closure | 3 | declare the EMC adapter or GAB |
| FFOREST-REF-536 | WorkerUnavailable | worker binary for the pin absent, or the exports fail to build `--locked` | 5 | build it, or use the recorded surface |
| FFOREST-REF-537 | UpstreamCardNotLanded | a caller names an upstream card not at the pin | 6 | the labelled downstream twin id |
| FFOREST-REF-538 | SpatialObservationInCard | a card row carries a plot or map-unit location | 3 | load it as a Landbase support or a Claim |

### 32.12 Verbs and what an agent sees

| Verb | Milestone, kind | Flags | Returns |
|---|---|---|---|
| `fforest card show` | M0, read | `<species> --property <name>`, `--json` | value, unit, basis, validity, class, source (bundle @ rev, line), twin status |
| `fforest card explain` | M0, explain | `<species> --law WoodMoistureLaw` | `LawCompleteness` and the asks that would complete it |
| `fforest card verify` | M0, read | `--pin <rev>` | GATE-CARD-01a result |
| `fforest surface show` / `query` | M2, read | `<study> --at axis=value,…` | header and value, or FFOREST-REF-533 with the nearest in-box point |
| `fforest ask list` | M0, read | `--repo frankensim` | ask rows with status and forestry fallback (§34.4) |

An operating agent may read cards and query surfaces. A builder agent may prepare a pack (`fforest card contribute
--prepare <pack>`, M1, prepare, writes a patch under `outbox/upstream/frankensim/`). No agent may push to
FrankenSim, edit the pinned cache, or raise a downstream card's class.

### 32.13 Gates, bets and kills

| Gate | Check | Pass criterion | When |
|---|---|---|---|
| GATE-CARD-01a | offline: BLAKE3 of each cached bundle against CardPin; TSV grammar, units, validity, basis mapping of each consumed row; law-analogue known answers | 0 digest, parse or mapping errors. Eq. 5-3 on Sitka (`properties.tsv:49,61,64`: P12 = 10,800 MPa, Pg = 8,500 MPa, Mp = 27%) gives 10,800.000, 9,813.452, 8,917.023 MPa at 12, 18, 24% MC (DERIVATION, `python3`), rel. error ≤ 10⁻¹². FPL white ash: 103,000 × (103,000 / 66,000)^(4/12) = 119,472.6 kPa vs handbook 119,500, within 50 kPa (origin's test, `wood_moisture.rs:809–815`). Planted negative: loblolly reports 3 of 5 and is refused (REF-532) | M0 |
| GATE-CARD-01b | parity with the worker build at the same pin | every consumed claim equals `fs-matdb-store` (value, unit, validity); Eq. 5-3 and 4-9 analogues equal fs-material on 10³ moisture points per complete species, rel. error ≤ 10⁻¹² | M2 |
| GATE-WORKER-01 | two runs at the pin; FMT-SURF-1 round trip | identical surface digests; main reader golden-equal | M2 |
| GATE-FSIM-01 | simbridge admission | FrankenSim's asupersync version equals main's; suite or stable toolchain; versioned sibling deps; Component v1 | M4 earliest |

- **BET-B1-3.** FrankenSim lands forestry P1/P3a packs. Falsifier: two submitted packs unlanded after 12 weeks each.
- **KILL-SUB-CARDS.** BET-B1-3 fires, or no pack has landed by M2 (BET-7 falsifier). Fallback: an all-downstream,
  format-identical corpus; the asks stay open.
- **KILL-SUB-WORKER.** Two consecutive worker pins fail GATE-WORKER-01. Fallback: kiln and char surfaces fitted
  downstream from handbook data, Estimated.

### 32.14 OPEN and what it does not claim

| OPEN | Question | Owner | Deadline | Fail-closed default |
|---|---|---|---|---|
| OPEN-FSIM-CARDDATA | Does menu "card data" cover properties with no consumer law (P1, P2); will soil or fuels ever be matdb content (AS-04, P00 U6) | FrankenSim owner | M1 | downstream twins |
| OPEN-FSIM-EMC | Can fs-porous take the Hailwood–Horrobin EMC through an adapter without fitting GAB (R3 §11.2 A) | FrankenSim owner + worker builder | M2 | refuse kiln cases without a declared closure |
| OPEN-CARD-STD | Licence posture for NDS, AWPA, APA and TAPPI tables (Appendix F) | owner | M3 | excluded |

No surface is a validated prediction (each is at most Estimated). The plan assumes no pack is accepted, and claims
no physics for growth, mortality, regeneration or allometry.

## 33. Public-data lane: sources, mirrors, licence tiers, confidentiality, validation corpora

### 33.1 What it owns and decisions served

The public-data lane owns ingestion, local mirroring, vintage freezing, licence and confidentiality enforcement,
quarantine parsing, dialect normalization, minimum validation corpus assembly (`MVC-0/1/2`), and prospective
public-resolver snapshotting across US and Canadian forest data (`E003`, `E249–E294`). Code for fetching, parsing,
geoprocessing, and compiling raw external sources lives in `fforest-ingest` and `fforest-geo` inside the isolated
`ingest/` workspace (`PLAN_SPINE §S9`, `INV-P7`). Persisted schema types (`DataSourceRecord`, `LicenseTier`,
`LicenceSet`, `ConfidentialityAxis`, `OutcomeVintageRule`, `ValidationCorpusManifest`) live in the S0 module
`fforest-core::data_contract`, which both closures may path-depend on (`P5A INV-SUB-1`), so main-closure crates read
compiled corpora without linking `fsqlite =0.5.1` (`H-B1-C`, `ADJ X2`).

This subsystem serves four recurring decisions for agents and human principals:

1. **World seeding and analog compilation (`SEED`).** Grounds synthetic timberland worlds (`Analog-SabinePine-01` in
   `M0–M1`, 100k-acre FS-1 in `M2`, PNW/BC FS-2 in `M3`) in TreeMap 2023 (`RDS-2026-0038`, `E255`, `E285`), SSURGO
   `forprod`/operability (`E257`), LF 2025 CONUS Final (`E287`), LCMS v2025-11 (`E258`), 3DEP (`E288`), BC VRI 2024
   R1 + RESULTS (`E259`), and a synthesized mill universe (`E262`, `E274`) without exposing coordinates, owner PII, or
   real-entity identities at runtime (`IW-22`, `H-B1-F`).
2. **Model admission and retrospective validation (`CAL`/`VAL`).** Supplies frozen, hashed FIADB state SQLite
   snapshots with explicit `EVALID`s (`E252–E254`), USFS RDA plantation trials (`R6 §1.4`), TPO wood flows (`E261`),
   BC ground plots and 2026 Appraisal Manuals (`E264`), and MTBS/NBAC/CanLaD disturbance records (`E266`, `E273`) to
   the remeasurement court (`IW-02`) and calibration gates.
3. **Forward-only real-world resolution (`DRV`/`VAL`, `INV-P4`).** Captures tamper-evident, first-publication
   snapshots of public resolvers — East Texas TTPT (`E289`, `C058`), Louisiana LDAF (`E263`, `C100`), WA DNR and BCTS
   public auctions (`E264`, `C062`), FIA annual remeasurement panels (`C052`, `C057`), FRED `WPU0811`
   (`E275`), Federal Register AD/CVD and Section 232 notices (`E268`, `E290–E292`), and LANDFIRE/NBAC disturbance
   releases (`C060`) — for register-before-resolve scoring (`IW-08`, `IW-09`).
4. **Legal, licensing, and epistemic boundary control.** Blocks paid-data taint (`E276–E283`), statutory
   re-identification (`7 U.S.C. § 2276`, `E293`), PII leaks (`E282`), Indigenous non-attribution breaches (`E284`),
   absence-as-zero coercion (`E270–E272`), and silent stand-in fallbacks (`E066`) before any byte reaches a corpus or
   export.

**Verified 2025–2026 base rates shaping the lane (`FACT` / `DIGEST`):**

- **Federal data erosion is active, not hypothetical.** USDA's 2026-03-31 Forest Service restructuring exposes roughly
  one third of FIA staff across ~57 of 77 research facilities (`E269`); 2025 IDS aerial flights covered `< 25%` of
  normal California area and stopped in the Eastern Region in 2023 (`E270`); Suomi-NPP VIIRS active-fire ended
  2026-11-02 with Terra/Aqua MODIS ending in 2027 (`E271`); NHD retired 2023-10-01 and NOAA retired Billion-Dollar
  Disasters in 2025 (`E272`); EPA proposed removing GHGRP Subpart AA (pulp/paper) in September 2025 (`E275`).
- **Two digest vintages are superseded by primary fetches.** LANDFIRE's latest full CONUS suite is **LF 2025 CONUS
  Final Update (2026-10-27)**, superseding `R6`'s LF 2024 freeze list (`E287` vs `E258`); TTPT's newest issue at
  evidence cutoff is **Jul–Aug 2026** describing volume-weighted East Texas stumpage only, without confirmed delivered
  prices (`E289` vs `E263`; delivered status `[U]`).
- **Free public data leaves six explicit calibration ceilings (`Falsifier (b)`, `E256–E283`).** No free primary series
  exists for Southern delivered logs (Forest2Market/TMS paid), private mill capacities/recoveries (Forisk paid; TPO
  mill rows confidential; FRS retains closed mills), intensive loblolly genetics/fertilization outside sparse RDA
  trials (PTAEDA4 paid), private timberland transaction comps (NCREIF/Regrid paid), post-2024 insect damage outside
  flown extents, or counterfactual additionality (`C064`). Each remains capped at `ModelledUncalibrated`,
  `Estimated`, `NotObservable`, or `Indeterminate` unless `MVC-2` private metrology is added.

### 33.2 Verdicts on method

| Candidate | Verdict | Role in FrankenForestry | Anchors |
|---|---|---|---|
| Public REIT 10-K/10-Q filings as primary calibration corpus | **KILL** as primary; **KEEP** sliver | Macro-regional granularity (`PU` coverage 0/5); retained only as `M2+` `REIT-MACRO-CHECK` (`MVC-1`) and candidate facts-only quarterly realized-price stream `[U]`. | `H-B5-A` (`bb-czv`), `X4 §2/§4`, `E265`, `E284` |
| Scrape paid-proxy Southern extension PDFs (MS State, UADA) or use OSM/GEE in production | **KILL** | Repackages licensed Timber Mart-South (`E281`), attaches ODbL share-alike (`E280`), or violates Google Earth Engine commercial terms (`E280`). Hard-refused (`T4`). | `E276–E283`, `R6 §4`, `X4 §2` |
| Dual-clock pooled PNW + Southern `n_eff >= 35` claim inside 12–18 months | **KILL** as pooled claim; **DOWNGRADE** | Pooling WA DNR/BCTS with TTPT/LDAF launders PNW auction data into a Southern claim (`X4 §3.1`); Southern epochs reach `6–8` at M12 (`C100`). WA DNR/BCTS stay as ledger shakedown + PNW fast-clock lane (`≈ 290/yr`, `C062`). | `H-B5-E` (`bb-b3d`), `X4 §3.1`, `ADJ X4 #1–2`, `C059`, `C062` |
| Louisiana LDAF as co-equal Southern stumpage anchor with TTPT | **DOWNGRADE** | Q1/Q2-2026 pine cell suppression hit `6/15 (40%)` and `8/15 (53%)` with a `-28%` prior-quarter revision (`$62.48 -> $44.96/MBF Doyle`, chip-n-saw `-31%`, verified `C100`) and Doyle/cord unit mismatch vs TTPT `$/ton`. Demoted to `VAL` stream with `Redacted` cells and `OutcomeVintageRule`. | `X4 §3.2`, `ADJ X4 #1`, `C100`, `E263` |
| Pure-Rust `fforest-geo` + 3DEP CHM/lidar on M0 critical path | **DOWNGRADE** | M0–M1 wedge spatial content is `20–30` strata × `3–5` mills (`<= 25` haul cells); CHM requires LAS/LAZ processing (`PM-3`). First Landbase compiles via external oracle lane (`Transferred`) by Month 2 (`3DEP` 30 m/10 m DEM stays in `MVC-0`); CHM/lidar move to `MVC-1`; `fforest-geo` matures off the M0 gate in `ingest/`. | `H-B1-F`, `X4 §3.5`, `ADJ X4 #7`, `C097`, `E120–E123` |
| Unversioned live federal URLs + FVS-SN direct in hot gym loop | **KILL** | Exposed to 2026 USFS/GHGRP/Treesearch decay (`E269`, `E275`), retroactive FIADB `MODIFIED_DATE` edits (`C055–C056`), and FVS offline-only bottleneck (`X4 §3.6`). Replaced by M0 Week-1 SHA-256 mirrors, pinned `EVALID` snapshots, and the `M-FVS-SN` Rust lift + offline subprocess Oracle. | `C009`, `C056`, `X4 §3.6`, `ADJ X4 #8`, `E286` |
| Grounded analog worlds + 4-tier licence firewall + per-domain public-resolver tape | **SURVIVE (amended)** | Core public-data architecture: `T1–T4` firewall, statutory/OCAP/PII guards, M0 Week-1 mirror, TTPT + TX FIA primary Southern anchor, per-domain cluster-aware resolution (pooled multi-state `FIA` plot panels + `WA DNR/BCTS` auctions for powered skill; `TTPT`/`LDAF`/`LANDFIRE`/`NBAC` for monitors). | `H-B5-E`, `ADJ X4`, `C052`, `C057`, `C062`, `C100`, `IW-08`, `IW-22` |

### 33.3 Decisions

- **ADR-DATA-01 — Four-tier licence firewall enforced at ingest and export (`DESIGN`; `E276–E283`, `R6 §4`).** Every
  external source enters through a registered `LicenseTier` (`T1PublicDomain`, `T2OpenAttribution`,
  `T3IsolatedOrFactsOnly`, `T4Banned`). `T4` sources are hard-refused at constructor time (`FFOREST-REF-251`); `T2`
  datasets propagate mandatory attribution strings into a machine-generated `NOTICE` bundle on every export; `T3`
  copyleft/copyrighted/policy-bound software and documents remain behind subprocess or facts-only boundaries and are
  never linked into Rust binaries or redistributed verbatim. Derived artifacts carry the full `LicenceSet` union under
  joins (`IW-22`).
- **ADR-DATA-02 — TTPT + TX FIA as sole primary Southern anchor; LDAF as VAL-only (`DESIGN`; `ADJ X4 #1`, `C100`,
  `E289`).** East Texas Timber Price Trends (`TTPT`, bimonthly, `$/ton`) plus Texas FIADB remeasured plots anchor the
  `M0–M1` Southern wedge (`Analog-SabinePine-01`). Louisiana LDAF quarterly reports (`$/MBF Doyle` and `$/standard
  cord`) are ingested strictly as a `VAL`/plausibility stream preserving suppressed cells as `KnowledgeState::Redacted`,
  retaining native Doyle/cord bases without silent conversion (`E234`), and binding `OutcomeVintageRule` up front.
- **ADR-DATA-03 — Per-domain calibration with release-epoch clustering (`DESIGN`; `ADJ X4 #2`, `C052`, `C057`, `C059`,
  `C062`, `C066`).** Calibration and skill scores are reported strictly per `(region, estimand, lane, baseline, window)`
  with release epochs as clusters; regions are never pooled to substantiate a single-region claim. Within 24 months,
  Southern stumpage (`TTPT`, `10–11` periods, `n_eff ≈ 12–55`, `C059`) carries descriptive scores, coverage monitors,
  and e-process paths only — never a powered skill claim (`PM-6`, `C099`). Powered real-world skill gates inside 24
  months run exclusively on high-count lanes: pooled multi-state FIA remeasured plot panels (`C052`, `C057`) and
  `WA DNR` / `BCTS` public auctions (`C062`), with eligibility and power thresholds owned by `P2 §10`.
- **ADR-DATA-04 — M0 Week-1 mirroring and pinned first-publication snapshots (`DESIGN`; `E269–E275`, `C055–C056`,
  `C100`).** At-risk federal series (FIADB state SQLites, EPA GHGRP Subpart AA RY2015–RY2025, Treesearch cost/taper
  PDFs, TPO reports, pre-2025 IDS geodatabases + survey extents, LF 2025 CONUS Final, TreeMap 2023) are mirrored
  locally in M0 Week 1 with `content_sha256`, `terms_sha256`, canonical URL, and retrieval `RecordTime`. Because both
  FIADB (`GA_POP_EVAL` `MODIFIED_DATE` batches `2023-08-11`, `2023-11-03`, `2025-02-12`, `C055`) and Southern price
  series (`TTPT` footnote 4 & re-uploads; `LDAF` `-28%` revision, `C056`, `C100`) retroactively revise published
  values, every forecast lane resolves against a hashed first-publication snapshot and records subsequent revisions as
  separate ledger events.
- **ADR-DATA-05 — Statutory confidentiality and de-fuzzing ban (`DESIGN`; `E253`, `E278`, `E282`, `E293–E294`).**
  Under `7 U.S.C. § 2276` (`FACT`, `E293`; linked via `16 U.S.C. § 1642(e)` `[U]`, `E294`), `fforest-ingest` prohibits
  any join matching public perturbed FIA coordinates to 3DEP lidar, NAIP, or parcel geometry to recover true plot
  locations (`FFOREST-REF-252`). `PLT_CN`-to-TreeMap joins remain strictly internal to `ingest/`; exported gym worlds
  emit anonymized synthetic stands (`Analog-SabinePine-01`, `Analog-SouthREIT-A`) with parcel owner PII stripped prior
  to staging (`FFOREST-REF-265`) and zero synthetic attribution to real public companies or real Indigenous Nations
  (`FFOREST-REF-266`, `E284`).
- **ADR-DATA-06 — Absence-is-not-zero and obs-vs-model typing (`DESIGN`; `E021`, `E255`, `E257`, `E270–E271`).**
  Every `DataSourceRecord` declares `is_observation: bool` so modelled priors (TreeMap, BIGMAP, NIDRM, FSim, NTEMS,
  VDYP) are never silently treated as measured observations (`FFOREST-REF-256`). Coverage holes (post-2024 IDS unflown
  extents, GEDI north of `51.6°N`, missing SSURGO `forprod` rows, retired NHD/Suomi-NPP gaps) emit
  `KnowledgeState::NotObservable` paired with coverage masks — never zero (`FFOREST-REF-254`).
- **ADR-DATA-07 — Oracle-lane Landbase by Month 2; `fforest-geo` off the M0 gate (`DESIGN`; `ADJ X4 #7`, `ADJ X2`,
  `C097`).** First `MVC-0` Landbases compile via an isolated external GIS preprocessing lane (`T3` oracle scripts,
  marked `Transferred`, never gate-eligible for area certification) by Month 2 so the `M0` kernel loop never waits on
  pure-Rust GeoTIFF/polygon readers (`PM-3`). `MVC-0` includes `3DEP` 30 m/10 m DEM terrain (`P3A §13` step 6);
  `fforest-geo` matures in parallel inside `ingest/`, and `3DEP` lidar point clouds / 1 m DEM / CHM defer to `MVC-1`
  (`M2`), with `MVC-0` modelling cruise purchases via a synthetic obs model (`ADJ X4 #7`).
- **ADR-DATA-08 — FVS is an offline Oracle; the Rust lift is the truth member (`DESIGN`; `C009–C010`, `ADJ X7 #5/#9`).**
  `FVS` (US public domain, `license.txt:3–7`; third-party components excepted `:14–20`, tag `2027.1.1` / pin `5315d09e`,
  `C009`) runs strictly as a pinned Linux subprocess Oracle outside every Cargo graph for fixtures and parity
  (`GATE-GROW-ORACLE-01`, `§14`). Inside the sealed gym truth family, the primary action-responsive member is the
  `M-FVS-SN` Rust lift (`§14`); `FVS-SN-Surrogate@digest` enters only if `KILL-GROW-LIFT` fires, carrying its residual
  inside the family. The data lane supplies FVS inputs and archives outputs; it owns no growth gate.
- **ADR-DATA-09 — Quarantine-on-import and dialect registry (`DESIGN`; `B7 §6.7`, `INV-P2`).** All inbound files
  (public PDFs/CSVs/rasters, contractor scale tickets, partner data rooms) pass through `ImportQuarantineRegion` in
  `fforest-ingest` using bounded pure-Rust parsers, an explicit `registries/dialects.toml` row fixing unit, basis,
  support, CRS, and time zone per column (`FMT-DIALECT-1`), length-capped/control-stripped `Untrusted<Text>` wrappers,
  and a zero-silent-drop `QuarantineReport`. Unregistered dialects refuse (`FFOREST-REF-260`).
- **ADR-DATA-10 — Zero silent stand-ins and strict synthetic partition (`DESIGN`; `E066`).** Missing registered files
  return `FFOREST-REF-267` (exit 8) and hash mismatches return `P2 FFOREST-REF-218` (exit 8), naming every affected
  path; no code path silently substitutes synthetic defaults. Every synthetic fixture carries an unremovable
  `synthetic: true` envelope bit that disqualifies it from real-data calibration or reconciliation gates
  (`FFOREST-REF-259`).

### 33.4 Types and interfaces

Persisted S0 data-contract types live in `fforest-core::data_contract` (zero `fsqlite` or `asupersync` types,
`INV-P7`, `B1 P-4`), while mirror execution, firewall enforcement, dialect parsing, and corpus compilation live in
`fforest-ingest` inside the `ingest/` workspace (`PLAN_SPINE §S9`).

```rust
// DESIGN — persisted S0 types in fforest-core::data_contract (FMT-DATASRC-1, FMT-CORPUS-1)
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LicenseTier {
    /// T1: U.S. Federal public domain (17 U.S.C. § 105) or CC0; redistributable verbatim.
    T1PublicDomain,
    /// T2: Open attribution (CC BY 4.0, OGL-Canada 2.0, OGL-BC/AB/ON, StatCan Open, Copernicus).
    /// Export requires machine-generated NOTICE entry and change indication.
    T2OpenAttribution { license_id: String, required_notice: String, change_note_required: bool },
    /// T3: Subprocess-isolated copyleft (GPL), ministry use policy (TIPSY), copyrighted PDFs
    /// (CAR/ACR/Verra/state reports, facts-only), SEC/SEDAR filings, or PII-stripped state parcels.
    T3IsolatedOrFactsOnly { boundary: IsolationBoundary, max_verbatim_bytes: usize },
    /// T4: Permanently banned from ingest, fitting, calibration, and export (FFOREST-REF-251).
    T4Banned { reason: BanReason },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LicenceSet { pub tiers: BTreeSet<LicenseTierKey>, pub notices: Vec<NoticeEntry> } // join = union

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IsolationBoundary { SubprocessOnly, FactsOnlyNoRawExport, OracleLaneTransferred }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BanReason {
    PaidProprietarySeries,     // TMS, Forest2Market, Random Lengths, Forisk, RISI, NCREIF, Regrid, PTAEDA4
    TmsRepublishedExtension,   // MS State, UADA reports containing licensed TMS rows (E281)
    ExchangeMarketDataNoLic,   // CME delayed/historical quotes (E281)
    ShareAlikeDatabaseTaint,   // OSM ODbL inside published road network (E280)
    NonCommercialPlatformTos,  // Google Earth Engine production/commercial export (E280)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ConfidentialityAxis {             // the `statutory` and `ocap` components of Appendix F.3's Label
    PublicUnrestricted,
    FiaTpoProtected,                       // 7 U.S.C. § 2276 / 16 U.S.C. § 1642(e) [U] (E293–E294)
    ParcelPiiStripped,                     // Strip owner names/addresses pre-staging (E282)
    IndigenousOcap { nation: NationId, agreement: Option<AgreementToken>, possession: PossessionMode },
    RealEntityAnalog { analog_alias: String }, // Never brand synthetic outputs as real company/Nation (E284)
    PrivateWalled { tenant_id: String, wall_id: String, nda_deal: Option<String> }, // MVC-2 / §28.11
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OutcomeVintageRule {
    FirstPublicationHashed,                // Default: resolves on first hashed snapshot (C056, C100)
    FinalRevisionAtHorizon { lag_days: u32 }, // Pre-committed lag (e.g., BLS PPI +4 mo, LDAF next-quarter)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MvcTier { Mvc0Wedge, Mvc1DualRegion, Mvc2PrivateMetrology }

#[derive(Clone, Debug)]
pub struct DataSourceRecord {
    pub source_id: String,                 // e.g. "usfs.fiadb.tx.2026q4", "tamu.ttpt.2026_07_08"
    pub canonical_url: String,             // Verified endpoint; never an ad-hoc mirror
    pub retrieved: RecordTime,             // P2 §8 record time of the fetch (E030)
    pub content_sha256: [u8; 32],          // Checked on every open (else P2 FFOREST-REF-218)
    pub terms_url: String,
    pub terms_sha256: [u8; 32],            // Terms-of-Use digest snapshotted at ingest (R6 §4 #15)
    pub vintage_tag: String,               // e.g. "EVALID=482023", "LF2025-CONUS-Final", "RDS-2026-0038"
    pub is_observation: bool,              // true = FIADB/MTBS/TTPT/WA-DNR; false = TreeMap/FSim/VDYP
    pub coverage_mask_ref: Option<[u8; 32]>, // Mandatory for IDS, GEDI, SSURGO forprod, NAIP
    pub license: LicenseTier,              // Exactly one tier per source_id (Appendix E.1)
    pub confidentiality: Vec<ConfidentialityAxis>,
    pub mvc_tier: MvcTier,
    pub dialect_id: String,                // Row in registries/dialects.toml (FMT-DIALECT-1)
}

#[derive(Clone, Debug)]
pub struct ResolverSourceSpec {            // Data side of a P2 §10.4 lane; P2 owns baselines, power & eligibility
    pub stream_id: String,                 // "tx.ttpt.pine_saw" | "ga.fia.plot_grm" | "wa.dnr.auction"
    pub region_domain: String,             // Per-domain reporting key; cross-domain pooling banned
    pub cluster_unit: String,              // "release_epoch" | "county_panel" | "business_area_quarter"
    pub unit_basis: String,                // Explicit Qty basis (e.g. "USD/green_short_ton", "USD/MBF_Doyle")
    pub outcome_vintage_rule: OutcomeVintageRule,
    pub expected_lag_days: (u32, u32),     // Verified min/max lag window (C052, C058, C060)
    pub cadence: Cadence,                  // monthly | bimonthly | quarterly | annual
    pub prior_rho: Option<(f64, f64)>,     // ICC range, ASSUMED until P2 §10 measures ρ̂
}

// DESIGN — ingest-closure compiler & quarantine interfaces (fforest-ingest)
pub struct QuarantineReport {
    pub source_id: String, pub dialect_id: String, pub rows_read: u64,
    pub rows_emitted: u64, pub rows_redacted: u64, pub rows_not_observable: u64,
    pub rows_dropped: u64,                 // MUST equal 0 or quarantine fails (FFOREST-REF-261)
    pub pii_tokens_detected: u64,          // >0 after strip => FFOREST-REF-265
    pub cas_digest: [u8; 32],
}
pub struct ValidationCorpusManifest {      // FMT-CORPUS-1; signed/hashed input to Landbase & gym
    pub corpus_id: String, pub tier: MvcTier, pub synthetic: bool,
    pub sources: Vec<DataSourceRecord>, pub licences: LicenceSet, pub notice_bundle_sha256: [u8; 32],
    pub compiled_landbase_digests: Vec<[u8; 32]>,
}
```

**Persisted format registry (`DESIGN`):** `FMT-DATASRC-1` (`DataSourceRecord` + `MirrorReceipt` JSON/TOML),
`FMT-CORPUS-1` (`ValidationCorpusManifest` with `synthetic` bit and `notice_bundle_sha256`), `FMT-NOTICE-1`
(machine-generated per-export `NOTICE.txt` + JSON attribution map), and `FMT-DIALECT-1` (`registries/dialects.toml`
mapping source columns to typed `Qty` units, moisture/bark/log-rule bases, spatial support, CRS, and time zone).

### 33.5 Invariants and guards

- **INV-DATA-1 (Monotone licence and confidentiality taint).** Every derived dataset, compiled Landbase, calibration
  card, or export inherits the join of all input `LicenseTier`s and `ConfidentialityAxis` labels; `T4Banned` is
  absorbing and un-admissible (`ADR-DATA-01`, `IW-22`).
- **INV-DATA-2 (No FIA de-fuzzing or parcel PII escape).** Public FIA `PLT_CN` coordinates never join to `< 1 km`
  rasters, 3DEP point clouds, NAIP imagery, or parcel polygons in any exportable artifact; parcel owner names and
  mailing addresses are stripped in `ImportQuarantineRegion` before staging (`E253`, `E278`, `E282`, `E293`).
- **INV-DATA-3 (Mandatory attribution and terms digest).** No `T2OpenAttribution` artifact may be exported without a
  valid `FMT-NOTICE-1` bundle containing every required licence string and change indication, and no source enters the
  mirror without `content_sha256` and `terms_sha256` (`E279`, `R6 §4 #15`).
- **INV-DATA-4 (Absence is never zero; priors are never observations).** Unflown IDS areas, GEDI latitudes `> 51.6°N`,
  missing SSURGO `forprod` cells, and LDAF suppressed cells (`*`) carry `NotObservable` or `Redacted` with coverage
  masks; sources with `is_observation == false` (TreeMap, FSim, NIDRM, VDYP) cannot satisfy `Measured` claims (`E255`,
  `E257`, `E270–E271`, `X4 §3.2`).
- **INV-DATA-5 (Pinned EVALID and vintage immutability).** FIADB queries require an explicit `EVALID` and forbid
  summing raw tree rows across evaluations (`E254`); forecast resolution binds `OutcomeVintageRule` at registration
  and resolves against a hashed snapshot (`C056`, `INV-P4`).
- **INV-DATA-6 (Zero silent stand-ins and synthetic disqualification).** Missing or corrupted mirror artifacts always
  refuse (`FFOREST-REF-267` / `P2 FFOREST-REF-218`); any manifest with `synthetic == true` is mechanically rejected by
  real-data calibration and reconciliation gates (`E066`).
- **INV-DATA-7 (Selection-sealed holdouts, `INV-P1`).** The *selection* of held-out units, generator seeds, and
  confirmation-world parameters derived from public corpora reside under `fforest-sealer`, whereas underlying public
  values are integrity-pinned, not secret. A public-data gate is therefore valid only when prospective
  (register-before-resolve, `P2 §10`) or scoring sealed generator worlds with held-out lineage (`ADR-GYM-10`). Network
  egress for confirmation sessions is `OPEN-DATA-9`.
- **INV-DATA-8 (Zero-drop quarantine and text isolation).** `QuarantineReport.rows_dropped` must be `0`, unregistered
  dialects refuse, and imported free text is wrapped in `Untrusted<Text>` (`INV-AUTH-8`).
- **INV-DATA-9 (Non-agent mirror writers, `INV-P4`).** `mirror/`, `exchange/`, and resolver snapshots are written only
  by the `fforest-mirror` role (a human-run job or non-agent OS user). The agent OS account has read-only access so
  agents can never write the outcomes they are scored against (`P2 §10.6`).

| Guard | Condition blocked | Action & refusal |
|---|---|---|
| `G-DATA-LIC` | Ingest of any `T4Banned` source, linking `T3` copyleft code, raw `T3` export, or exporting `T2` without `FMT-NOTICE-1` | Refuse (`FFOREST-REF-251`, `253`, `264`, exit 7) |
| `G-DATA-CONF` | FIA `PLT_CN`-to-pixel/parcel join or TPO/NWOS inversion (`7 U.S.C. § 2276`), unstripped parcel PII token, real-company/Nation synthetic label, or missing OCAP token | Refuse (`FFOREST-REF-252`, `265`, `266`, exit 7); missing OCAP token → `P3C FFOREST-REF-410` (exit 7) |
| `G-DATA-ABS` | Coercing unflown IDS, GEDI `> 51.6°N`, missing `forprod`, or LDAF `*` cells to numeric `0` | Refuse (`FFOREST-REF-254`, exit 3) |
| `G-DATA-OBS` | Treating TreeMap pixel, FSim, NIDRM, or VDYP output as `Measured` observation or single-pixel truth | Refuse (`FFOREST-REF-255` / `256`, exit 3) |
| `G-DATA-VINT` | Summing FIADB tree rows across `EVALID`s, resolving or fitting `FiaPairCorpus` against an unpinned snapshot, or conflicting with `OutcomeVintageRule` | Refuse (`FFOREST-REF-257`, exit 3; `258` / `270`, exit 6) |
| `G-DATA-SYNTH` | Submitting a `synthetic: true` corpus or oracle-lane `Transferred` Landbase to a real-data reconciliation or area-certification gate | Refuse (`FFOREST-REF-259`, exit 8) |
| `G-DATA-QUAR` | Unregistered dialect column or `rows_dropped > 0` (unit/log-rule pooling belongs to `P2 105`/`106`) | Refuse (`FFOREST-REF-260`, exit 3; `261`, exit 8) |

### 33.6 Refusals

Allocated inside spine §S10 block `200–299` (sub-block `250–299`; Part II owns `201–249`), plus one external-oracle
integration code in `5xx` (`553`; `P3C` owns `501–514`, `P5A` owns `515–549` and `560–599`). Retired in favour of
subject owners or renumbered into `2xx`: digest mismatch (`552`) → `P2 218`; lane power (`263`) → `P2 226`; unit or
log-rule pooling → `P2 105`/`106`; `551` → `267`; `554` → `268`. All exit codes strictly match spine §S10.

| Code | Name | Exit | Trigger | Agent `fix` hint |
|---|---|---|---|---|
| `FFOREST-REF-251` | `BannedSourceT4` | 7 | Source matches `T4Banned` (TMS, MS State/UADA, Forest2Market, Random Lengths, Forisk, RISI, NCREIF, Regrid, CME, PTAEDA4, OSM ODbL road export, GEE prod, SK SFVI). | Replace with proxy from `fforest data catalog --proxy-for <source>`. |
| `FFOREST-REF-252` | `StatutoryConfidentialityJoin` | 7 | Join or render that could recover FIA plot locations (perturbed `PLT_CN` to 3DEP/NAIP/parcel/pixel), TPO mill-level values, or NWOS microdata (`7 U.S.C. § 2276`). Non-recovery sub-radius joins are `P2 120`. | Aggregate to analog stand or county; drop the `PLT_CN` join. |
| `FFOREST-REF-253` | `MissingAttributionOrTermsHash` | 7 | `T2` export lacks `FMT-NOTICE-1` attribution/change notice, or ingest record lacks `terms_sha256`. | Run `fforest data notice --corpus <id>` and snapshot source terms URL. |
| `FFOREST-REF-254` | `AbsenceCoercedToZero` | 3 | Missing IDS survey extent, GEDI `> 51.6°N`, missing SSURGO `forprod`, or LDAF `*` coerced to numeric `0`. | Emit `NotObservable` or `Redacted` with coverage mask digest. |
| `FFOREST-REF-255` | `SinglePixelImputationClaim` | 3 | TreeMap 30 m single pixel treated as stand-level observed inventory (`E255`). | Aggregate imputed plots over stand/stratum polygon and tag `Modelled`. |
| `FFOREST-REF-256` | `ModelPriorAsObservation` | 3 | Source with `is_observation = false` (TreeMap, FSim, NIDRM, VDYP, NTEMS) used as `Measured` ground truth. | Re-bind target to `is_observation = true` source (FIADB, MTBS, TTPT, WA DNR). |
| `FFOREST-REF-257` | `FiaEvalidAggregationError` | 3 | FIADB query omits `EVALID` or sums raw tree rows across multiple `EVALID`s (`E254`). | Pin one `EVALID` per evaluation and apply FIADB expansion factors. |
| `FFOREST-REF-258` | `SnapshotUnpinned` | 6 | Resolution target lacks a pinned first-publication `snapshot_sha256` (absorbs retired `P2 227`), or `FiaPairCorpus` construction targets an unpinned `POP_EVAL` snapshot (absorbs retired `P3A 713`). | Request `fforest resolver snapshot --stream <id>` (mirror role) or pin `POP_EVAL` in `sources.toml`. |
| `FFOREST-REF-259` | `SyntheticFixtureInRealGate` | 8 | `synthetic: true` corpus or `Transferred` oracle-lane Landbase passed to real-data reconciliation or area-certification gate. | Pass pinned `MVC-0/1/2` manifest with `synthetic: false` and certified Landbase. |
| `FFOREST-REF-260` | `UnregisteredDialect` | 3 | Inbound CSV/PDF/GeoPackage/LAS file has no matching row in `registries/dialects.toml`. | Register column units, bases, support, CRS, and timezone in `dialects.toml`. |
| `FFOREST-REF-261` | `QuarantineRowDrop` | 8 | Quarantine parser dropped rows (`rows_dropped > 0`). Silent unit or log-rule pooling is `P2 105`/`106`. | Fix the dialect row; re-run `fforest data quarantine`. |
| `FFOREST-REF-262` | `CrossDomainCalibrationPool` | 3 | Calibration gate pools streams from distinct regions/domains (e.g., WA DNR auctions pooled into Southern stumpage claim, `ADJ X4 #2`). | Report per `(region_domain, estimand, lane)` with release-epoch clusters. |
| `FFOREST-REF-264` | `T3BoundaryBreach` | 7 | Attempt to link GPL/TIPSY code in-process or redistribute raw copyrighted `T3` PDF/filing bytes in an export bundle. | Run `T3` model out-of-process or export derived `Claim` facts only. |
| `FFOREST-REF-265` | `ParcelPiiUnstripped` | 7 | Parcel owner name or mailing-address token detected after quarantine (`E282`). | Re-run `fforest data quarantine` with the parcel dialect's strip list. |
| `FFOREST-REF-266` | `RealEntityAttribution` | 7 | Synthetic artifact names or brands a real company or real Indigenous Nation (absorbs retired `P3C 411`, `E284`). | Use a registered `Analog-*` alias. |
| `FFOREST-REF-267` | `MissingRegisteredArtifact` | 8 | Registered mirror file or corpus member absent from CAS/mirror root (blocks silent stand-ins, `E066`). Digest mismatch on open is `P2 218`. | Request `fforest data mirror --source <id>` (mirror role) or restore pinned CAS object. |
| `FFOREST-REF-268` | `ResolverEndpointUnavailable` | 5 | Scheduled public resolver fetch returned HTTP 4xx/5xx or exceeded retry budget. | Record missed-release event; check `KILL-DATA-01/02` trigger window. |
| `FFOREST-REF-269` | `RiderConditionUnmet` | 7 | Release omits or alters `asupersync/LICENSE:12–62`, or names a distribution target off `registries/distribution_targets.toml` (`P5A §30.7 G-RIDER`). | Ship `LICENSE:12–62` unmodified; add owner-signed target entry. |
| `FFOREST-REF-270` | `VintageRevisionConflict` | 6 | Retroactive source revision (e.g., FIADB `MODIFIED_DATE`, TTPT re-upload, LDAF revision, `C056`) conflicts with the stream's bound `OutcomeVintageRule`. | Resolve against the bound `snapshot_sha256`; log revision as a separate event. |
| `FFOREST-REF-553` | `OracleLanePreprocessorFailure` | 5 | External GIS oracle preprocessor (Month 0–2 Landbase lane) or FVS-SN subprocess exited non-zero or timed out. | Inspect stderr digest in `QuarantineReport`; verify pinned container hash. |

### 33.7 Agent surface and verbs

All data-lane commands are registered in `registries/verbs.toml` and emit the canonical `FMT-ENV-1` JSON/NDJSON
envelope (`P4 §29.6`, `P2 §11`; refusals and exits follow `PLAN_SPINE §S10`). Every data-lane envelope carries six
mandatory fields in `epistemic.provenance` alongside the global six hard-wired `false` no-claim flags (`INV-P6`):
`synthetic` (bool), `mvc_tier`, `license_ceiling` (`T1|T2|T3`), `confidentiality_join`, `notice_digest` (required
whenever `license_ceiling == T2`), and `coverage_gaps` (list of `NotObservable`/`Redacted` mask digests). Actionable
`next_actions` guide agents through recovery (e.g., after `FFOREST-REF-253`, emitting `fforest data notice --corpus
<id>`; after `FFOREST-REF-251`, emitting `fforest data catalog --proxy-for <source>`).

| Verb | Milestone | Kind / Runs as | Key flags | What an agent sees / returns |
|---|---|---|---|---|
| `fforest data catalog` | M0 | `read` (agent) | `--region`, `--role`, `--tier`, `--proxy-for <paid>` | Filtered `registries/sources.toml` entries with vintage, `is_observation`, licence tier, paywall proxy mapping, and known gotchas. |
| `fforest data mirror` | M0 | `admin`, `fforest-mirror` (`mcp.excluded`) | `--manifest <toml>`, `--source <id>`, `--verify-only` | Fetches pinned public endpoints (EDGAR `<= 10 req/s` + User-Agent, `E265`), writes CAS blobs, snapshots `terms_sha256`, emits `MirrorReceipt`. |
| `fforest data verify` | M0 | `read` (agent) | `--corpus <id>`, `--perturb-check` | Verifies every `content_sha256`, `terms_sha256`, and live-dependency perturbation control (`FFOREST-REF-267` / `P2 218`). |
| `fforest data license-check` | M0 | `read` (agent) | `--corpus <id>`, `--export-path <p>` | Runs `G-DATA-LIC`, `G-DATA-CONF`, `G-DATA-SYNTH`, and PII/de-fuzz scans; returns pass receipt or typed `FFOREST-REF-251..253`, `264..266`. |
| `fforest data notice` | M0 | `read` (agent) | `--corpus <id>`, `--out <dir>` | Generates deterministic `FMT-NOTICE-1` attribution bundle for all `T2` inputs (`CC BY 4.0`, `OGL-*`, Copernicus). |
| `fforest data quarantine` | M0 | `prepare` (agent) | `--file <p>`, `--dialect <id>`, `--source <id>` | Runs `ImportQuarantineRegion`, strips PII, wraps free text in `Untrusted<Text>`, emits `QuarantineReport` (`rows_dropped == 0`). |
| `fforest corpus build` | M0 | `prepare` (agent) | `--tier mvc0|mvc1|mvc2`, `--out <manifest>` | Compiles pinned sources into `ValidationCorpusManifest` (`FMT-CORPUS-1`) and invokes oracle-lane or `fforest-geo` Landbase build. |
| `fforest corpus audit` | M0 | `read` (agent) | `--manifest <p>`, `--check-evalid`, `--check-gaps` | Audits FIADB `EVALID` isolation, absence masks (`G-DATA-ABS`), observation flags (`G-DATA-OBS`), and `synthetic` bit. |
| `fforest resolver list` | M0 | `read` (agent) | `--domain <region>` | Lists `ResolverSourceSpec` rows (cadence, lag bounds, vintage rule, cluster unit, unit basis). Power, `n_req`, and eligibility live in `P2` `fforest forecast lanes`. |
| `fforest resolver snapshot` | M0 | `admin`, `fforest-mirror` (`mcp.excluded`) | `--stream <id>`, `--anchor <rfc3161|git>` | Captures first-publication public resolver artifact, hashes bytes, appends revision-safe event to `fforest-ledger`. |

Registries this section contributes to `P4 §29.4`: `registries/sources.toml` (`FMT-DATASRC-1` rows; Appendix E is
generated from it, never the reverse), `registries/dialects.toml` (`FMT-DIALECT-1`), `registries/resolvers.toml`
(`ResolverSourceSpec` rows), and `registries/m0_week1_mirror.toml`.

**What an agent may and may not do (`INV-P1`, `INV-P4`, `INV-AUTH-9`, `INV-DATA-9`):**

- **May:** Inspect `catalog`, `resolver list`, `ValidationCorpusManifest`, `QuarantineReport`, and aggregated `Claim`
  outputs; propose new `dialects.toml` rows or quarantined `Assertion` parses; trigger `data verify`, `license-check`,
  and `notice` checks; request a mirror or snapshot run (logged for `fforest-mirror`); run `corpus build` in `Sim` or
  `Replay`.
- **May not:** Run `data mirror` or `resolver snapshot` or write under `mirror/` or `exchange/` (`P4 FFOREST-REF-304`);
  bypass `T4Banned` refusals; run `PLT_CN`-to-pixel/lidar/NAIP joins; access unstripped parcel PII; read held-out
  selections or sealed-world seeds stored under `fforest-sealer` (`INV-P1`); overwrite a pinned vintage snapshot; or
  promote a `synthetic: true` artifact or `Assertion` parse into `Measured`/`ModelledCalibrated` without deterministic
  reconciliation or human adoption.

### 33.8 At-risk mirrors, validation corpora (`MVC-0/1/2`), and paywall proxies

**M0 Week-1 Mandatory Local Mirror Set (`ADR-DATA-04`, `E269–E275`, `E285`, `E287`, `E289`):** Before any model
fitting runs, `fforest data mirror --manifest registries/m0_week1_mirror.toml` archives locally with `content_sha256`
and `terms_sha256` (keeping copyrighted `T3` PDFs outside public git):

1. **FIADB state SQLites** for `TX, LA, AL, MS, GA, OR, WA` + `POP_EVAL` CSVs (mitigating 2026 USFS station closures
   exposing ~1/3 of FIA staff, `E269`, and retroactive `MODIFIED_DATE` edits, `C055–C056`).
2. **EPA GHGRP Subpart AA** (pulp & paper facility CO₂/biogenic CO₂, `RY2015–RY2025`; EPA proposed removal Sept 2025,
   `E275`).
3. **USFS Treesearch** Southern loblolly volume/taper and logging-cost PDFs (site marked `"under review"`, `R6:90`)
   plus **USFS RDA** ≥ 2 public loblolly thinning/spacing trials (`R6 §1.4`) and **TreeMap 2023** (`RDS-2026-0038`,
   `E285`).
4. **USFS TPO** state wood-flow reports (`E261`) and pre-2025 **IDS** geodatabases with mandatory survey-extent layers
   (`E270`).
5. **LANDFIRE LF 2025 CONUS Final Update** (`2026-10-27`, superseding `R6` LF 2024, `E287`) and **LCMS v2025-11**
   (`1985–2025`, `E258`).
6. **East TX TTPT** (`2010–2026 Jul–Aug`, `E289`), **LA LDAF** quarterly & `2026` severance PDFs (`E263`, `X4 §3.2`),
   **WA DNR** monthly trust results (`E264`), **BCTS** per-licence reports (`E264`), and **BC 2026 Interior Appraisal
   Manual** (`iam_2026_master_b.pdf`, `E264`).

**Minimum Validation Corpora (`MVC-0/1/2`, `ADJ X4 #1, #7, #8`):**

| Tier (Milestone) | Pinned Datasets Included | Licence Tiers | Role & Resolution Scope | Epistemic Ceiling / Paywall Replaced |
|---|---|---|---|---|
| **`MVC-0`** *(M0–M1, months 0–6, Wedge 1)* | **FIADB** SQLites (`TX, LA, MS, AL`, pinned `EVALID`, `STDORGCD=1` planted + `0` natural loblolly; `MS/AL` for `GATE-GROW-HOLDOUT-01` at M1); **USFS RDA** ≥ 2 loblolly trials; **TreeMap 2023** (`RDS-2026-0038`); **3DEP DEM** (`1` arc-sec `≈ 30 m` everywhere; `1/3` arc-sec `≈ 10 m` sparse tiles where SMZ/slope rules read them, `P3A §13` step 6); **USFS ECOMAP Subsections 2007** (`S_USA.EcomapSubsections`, `EcoUnitCode` for `M-FVS-SN` `DGCONS`); **SSURGO** `forprod`/operability; **LF 2025 CONUS Final** + **LCMS v2025-11**; **Census TIGER/Line** roads (private land) + **USFS EDW** roads (NFS only); **East TX TTPT** (primary Southern stumpage); **LA LDAF** (`VAL` stream, `Redacted` cells, Doyle/cord basis); **TPO** + **EPA FRS/ECHO/GHGRP** + **EIA-63C** + **CBP** (2025–26 closures applied); **DOE BT23** + **Treesearch** + **BLS QCEW/OEWS** + **EIA weekly retail diesel (PADD 3 Gulf Coast)**; **WA DNR** + **BCTS** auctions (ledger shakedown + PNW fast clock); **BC 2026 IAM** (structural cost oracle); **Daymet V4 R1** + **PRISM 800 m** (`T3`) + **FRED `WPU0811`** + **Census starts**; plus **FPA-FOD** (East-TX frequency check), **Forest ownership 2017** (competitor seeding), **TFS Harvest Trends**, and **TX/LA timber tax-value tables**. *No 3DEP lidar point clouds or CHM (deferred to `MVC-1`; synthetic cruise obs model in `MVC-0`, `ADJ X4 #7`); `M-FVS-SN` Rust lift is primary with offline `FVS` subprocess Oracle (`ADR-DATA-08`).* | `T1`, `T2` (`OGL-BC`), `T3` (`PRISM` pending terms, state PDFs facts-only, oracle-lane Landbase, `FVS` subprocess). **Zero `T4`.** | Retrospective: `C >= 30` TX/LA county clusters + Gulf South (`TX, LA, MS, AL`) holdout + RDA trials. Prospective: per-domain registration starting M0 (`TTPT` descriptive; `WA DNR/BCTS` ledger shakedown + PNW auction skill; multi-state `FIA` panel registration). | Replaces TMS (via TTPT; GA/MS/AR absent), Forest2Market (via bottom-up cut-and-haul, capped `ModelledUncalibrated` `±25%` UU), Forisk (analog mills, `Estimated`), PTAEDA4 (FIA-calibrated `M-FVS-SN` + RDA; unstudied genetics/fert capped `Estimated`). |
| **`MVC-1`** *(built M1→M2, months 6–12, for full FS-1 at M2; PNW/BC FS-2 additions by M3, month 18)* | Adds **3DEP** lidar point clouds (COPC), 1 m DEM, and CHM + lidar metrics (`E288`, `ADJ X4 #7`); **FIADB** (`GA, OR, WA`); **MTBS** (`1984–2026-11`) + **WRC FSim** (`CC BY 4.0`, update early 2027) + **HURDAT2** + **Storm Events** + **US Drought Monitor**; **NTAD** rail/ports; **HLS v2.0** + **Sentinel-1/2** (`T2` Copernicus notice) + **GEDI L2A/L4B** (`<= 51.6°N` mask); **BC VRI 2024 R1 + BEC/SIBEC + RESULTS + Cutblocks + LidarBC** (`OGL-BC`, `OPEN-DATA-4`) + **CanLaD v1.1** + **SCANFI v2** + **NBAC** (`OGL-Canada`) + **BC 2026 Coast Appraisal Manual** (`X4 §3.10`); **BBER** OR/WA mill censuses; **EDGAR/SEDAR+** (`WY, RYN, LP, West Fraser, Canfor, Interfor`, `REIT-MACRO-CHECK`) + **FR** AR7 & Sec 232 (`E290–E292`). | `T1` + `T2` (`OGL-BC/Canada`, `CC BY 4.0`, Copernicus) + `T3` (`r3PG`/`TIPSY` isolated, EDGAR/SEDAR facts-only, Drought Monitor). **Zero `T4`.** | Full FS-1 spatial scale (100k ac), catastrophe backbone calibration (`2–3 yr` common-window `1984–2025` blocks, `ADJ X6`), PNW/BC spatial VRI/RESULTS hindcasts, annual LANDFIRE/NBAC disturbance monitors, `M2+` REIT macro check. | Replaces Random Lengths (`WPU0811` + filings + AB/ON dues), RISI (pulp PPI + filings), NCREIF (sparse SEC deals + state trust sales, appraisal lag flagged `E237`). Honest ceiling remains **L3** integrated workflow (`Estimated` / `ModelledCalibrated`). |
| **`MVC-2`** *(M4, Months 18–24, Contingent Private)* | Optional owner/partner-contributed private cruises, harvester-head/scale-ticket pairs, mill recovery logs, or separately licensed TMS/Forest2Market isolated inside a tenant MNPI wall (`B7 §6.6`). | Private walled (`PrivateWalled`, `G-MNPI`, `G-PUBAUTH`). Never mixed into public repo/exports. | Required **only** to promote intensive genetics, Southern delivered spreads, or sawmill BF recovery from `L3` (`Estimated`) to **`L4` (`Validated`)** (`acquisition-log-v1.tsv` metrology rule). | Closes open-data calibration ceiling only on strata with paired physical metrology; `M0–M4` program succeeds honestly at `L3` if `OPEN-DATA-8` declines `MVC-2`. |

**Paywall Proxy Ledger and Honest Open-Data Calibration Ceilings (`Falsifier (b)`, `E256–E283`, `R6 §3`):**

| Paid / Restricted Source (`T4`) | Free Public Proxy (`MVC-0/1`) | Honest Open-Data Epistemic Cap (`L3` max) |
|---|---|---|
| **Timber Mart-South** (South stumpage) | East TX `TTPT` (primary), LA `LDAF` (`VAL`), FIA/TPO, WY/RYN 10-K check (`M2+`). | `ModelledCalibrated` on TX `TTPT` (descriptive inside 24 mo); `Estimated` outside TX. |
| **Forest2Market** (delivered logs & haul) | Bottom-up: stumpage + `BC IAM` / `BT23` / `Treesearch` / `QCEW` / `EIA` diesel. | `ModelledUncalibrated` (`±25%` UU band); no free Southern delivered-log series. |
| **Random Lengths / FEA / RISI** | `FRED WPU0811`, pulp/panel PPIs, public issuer filings, AB dues / ON residual value. | `ModelledCalibrated` on index; `Estimated` on item-level grade spreads. |
| **Forisk / Fastmarkets Mill DB** | `EPA FRS/ECHO/GHGRP`, `EIA-63C/860/923`, `CBP`, `BBER`, `TPO`, closure news. | `Estimated` / `Assumed` (analog mills only; zero private BF recovery logs). |
| **NCREIF / Regrid** (deals & parcels) | SEC deal proxies, state trust sales, Forest Legacy, PII-stripped state parcels. | `Estimated` / `Indeterminate` on local HBU & transaction comps. |
| **PTAEDA4 & Coop Trials** | FIA-calibrated `M-FVS-SN`, USFS `RDA` trials, `3-PG` (`T3`). | `ModelledCalibrated` inside FIA/RDA box; `Estimated` on unstudied genetics/fert. |
| **Exact FIA / Private Cruises / CME** | Perturbed FIA + TreeMap aggregates; synthetic cruise obs (`MVC-0`) / 3DEP (`MVC-1`). | Aggregate-only; `L4 Validated` strictly deferred to contingent `MVC-2`. |

### 33.9 Resolution-lane cadence and statistical power

Power derivations, fixed-n vs anytime-valid e-process factors, Kish cluster adjustments, and coverage-alarm curves live
in **Appendix D** (`C059`, `C061`, `C063`, `C066`); lane eligibility and claim thresholds are owned by **`P2 §10`**
(`G-FCST-3`, `G-FCST-5`, `FFOREST-REF-226`). Under the audited sequential regime (`C066`), the two-sided normal-mixture
e-process requires `≈ 2.1×` fixed-n (`≈ 1.75×` one-sided) and combined anytime-valid + telescoping α-spending
(`α_i = α / [i(i+1)]`) inflates fixed-n by **`≈ 3.7×` (`i = 5`) to `≈ 4.2×` (`i = 10`)** at `δ = 0.3` (less than the
product). Every lane resolves against a hashed first-publication snapshot with later revisions logged as separate
events (`C056`, `C100`).

| Resolution lane (`C052–C066`, `C099–C100`) | Cadence & verified lag | Strict 24-mo count (`R = Jan 1`) | Effective `n_eff` / MDE (`δ`) | Permitted role in `M0–M4` |
|---|---|---|---|---|
| **Public auctions (`WA DNR`, `BCTS`, `BLM O&C`, `ID IDL`)** (`C062`, `C066`) | Monthly/quarterly; days–weeks lag `[U]`; `30%` BCTS single-bidder (`FACT`) | **`≈ 290`/yr** verified (`BCTS ≈ 177` licences + `≈ 13` no-bid; `WA DNR ≈ 100`; `BLM`/`IDL` `[U]`). `BCTS` FY2024–25 auctioned **`4.62 M m³`** (target `7.50`, not `"up to 13 M"`) | 12-mo MDE **`δ ≈ 0.15`** fixed-n (`≈ 0.21` anytime-valid); `n_req ≈ 325` anytime-valid (`δ = 0.2, α = 0.05`) reached `≈ 13–14 mo` (`P2 GATE-FCST-03`); area×qtr clustering cuts `n_eff` | **Powered skill gate** (PNW/BC timber-bidding only, `δ ≈ 0.15–0.2` by M24) + M0 ledger shakedown (`IW-09`). Zero transfer to Southern prices. |
| **FIA plot remeasurement** (`C052` corrected, `C057`, `C066`) | Annual per state (`INVYR ≠ cal. yr`; GA eval `0.6–4.0 mo` after last plot); `5/10` other Southern states median lag `≤ 9 mo` (`AL -1.7, NC 2.6, AR 4.2, SC 6.8, MS 8.5`; `LA 17.7, TX 29.4` mo) | Strict rule **feasible** in most Southern states: GA `374–1,660`, AL `304–1,065`, SC `311–759`, VA `414–1,253` forested plots by `R + 24` (`TX 7–912`, `TN 0–716`; GA `0` by `R + 12` in `7/10` yrs) | **GA `≈ 960` forested plots/yr** (`894–1,007`, `AL/VA ≈ 600`, `SC ≈ 480`, `TN ≈ 350`). `deff = 2` unsupported: statewide shock (`ρ = 0.01–0.05`) cuts `n_eff` to **`20–90`/state-yr** → pool states & estimate `ρ̂` | **Powered projection-skill gate** for growth engine (`AS-01`, `PU-2`) using pooled multi-state panels (never TX or TN alone). Certifies interval projection, not 30-yr foresight. |
| **East TX `TTPT` stumpage** (`C056`, `C058–C059`, `C099–C100`) | Bimonthly; verified lag **`46–72 d`** (median `50 d`, 7 issues); `5` products (`4–83` sales/avg); **revises prior periods** (fn. 4) & re-posts | `10–11` periods (`4–5` by M12) | `n_eff ≈ 12–55` (`ρ ∈ [0.8, 0]`) → no powered skill for `δ < ≈ 0.35` fixed-n (`≈ 0.51` anytime-valid); `80%` vs `58%` alarm reaches `80%` power only if `ρ ≤ ≈ 0.1` (`n_eff ≥ 34`; `0.74` at `n_eff = 24`) | **Sole Southern calibration anchor**; descriptive scores, coverage monitors, and e-process paths only (`PM-6`, `FirstPublicationHashed`). No powered Southern skill claim inside 24 mo. |
| **LA `LDAF` quarterly stumpage** (`C056`, `C058–C059`, `C100`) | Quarterly; `58–150 d` lag; verified **`6/15 (40%)` & `8/15 (53%)`** pine suppression Q1/Q2-2026 & **`-28%`** Q1 revision (`$62.48 -> $44.96/MBF`) | `6–7` quarters (`2–3` by M12) | `n_eff ≈ 7–35` (`ρ ∈ [0.8, 0]`) → MDE `δ ≈ 0.45–0.93` fixed-n | **`VAL` / plausibility monitor only** with `Redacted` cells, native Doyle/cord basis, and `FirstPublicationHashed`. |
| **BLS PPI `WPU0811` & Census starts** (`P02`, `E275`) | Monthly; `~2–3 wk` lag, `+4 mo` rev `[U]` | `23` months | `n = 23` → MDE `δ ≈ 0.52` fixed-n | Exogenous macro driver (`DRV`) and calibration monitor. |
| **`LANDFIRE` Dist & `NBAC`** (`C060`, `C100`, `E287`) | Annual; LF `~9 mo` (`21 mo` post-`R`), `NBAC` verified **`4–6 mo`** (`2022–2025` releases, `16–18 mo` post-`R`) | `1` region-year (`NBAC` fits inside `24 mo`) | `1` outcome/region-yr | Annual disturbance coverage/rate monitor; never a skill gate. |
| **`MTBS` whole fire years** (`C060`) | Quarterly releases; `~21–33 mo` to finish a year (FY2026 completion unconfirmed) | `0` whole years | `0` whole years (per-fire severity mapping order non-random `[U]`) | Retrospective `CAL`/`VAL` backbone only; not a 24-mo strict resolver. |
| **FIA state GRM totals** (`C053–C054`) | Annual; GA window widened `5 -> 10 yr` due to `53` delayed locations (`51` from `2020`); effective **`k ≈ 5`** | `1` state-yr | At `k ≈ 5, σ = 5%`: surprise SD **`≈ 2.2%`**, `5%` shift moves total **`1.0%`** (SNR `≈ 0.45`) | State-level sanity/calibration monitor only; never a skill gate. |
| **Mill closures, SEC/SEDAR, catastrophe tails, LEV/additionality** (`C061`, `C063–C064`) | `O(10^1)/yr` `[U]` / quarterly / decadal / never | `0–7` clusters; `0` counterfactuals | Rate ratio `2` at `1%/yr` needs `900–1,010` indep. unit-yrs (`4,500–5,050` at `0.2%/yr`, `C061`); binary mill events `92–2,745+` questions (`C063`) | Monitors or `ModelledUncalibrated`+`UuTerm`; LEV and additionality live exclusively in sealed synthetic worlds (`C064`, `H-B6-E`). |

### 33.10 Gates, kills, bets, and pre-mortem hooks

| ID | Type | Threshold / trigger & pre-computed arithmetic | Fallback / disposition | Milestone |
|---|---|---|---|---|
| `GATE-DATA-01` | Gate (Compliance) | `0` `T4Banned` ingests; `0` unattributed `T2` exports; `0` `PLT_CN`-to-pixel joins or parcel PII tokens; `100%` pass on planted negative controls (seeded TMS row, seeded PII token, unflown IDS coerced to `0`, missing `FMT-NOTICE-1`, `1`-byte file flip triggering `P2 FFOREST-REF-218`). Deterministic (`0%` false pass). | Blocks `M0` exit until `100%` clean. | M0 (every PR) |
| `GATE-DATA-02` | Gate (Provenance) | `100%` of M0 Week-1 at-risk federal sources mirrored by `fforest-mirror` with verified `content_sha256`, `terms_sha256`, `vintage_tag`, and zero silent stand-ins (`FFOREST-REF-267` / `P2 218` on perturbation). Deterministic. | Blocks `M0` calibration start. | M0 Week 2 |
| `GATE-DATA-03` | Gate (Corpus) | `MVC-0` builds cleanly with `rows_dropped == 0`, `EVALID` single-evaluation checks passing, `OutcomeVintageRule` bound on all streams, every M0–M1 consumer's source present (incl. `3DEP` DEM, `FIADB TX/LA/MS/AL`, `ECOMAP 2007`, `TIGER/Line`, `EIA` diesel), and oracle-lane Landbase compiled (`ADJ X4 #7`). FVS parity is `P3A GATE-GROW-ORACLE-01`. | Fix failing source or dialect; never substitute. | Landbase: month 2 (inside M0). Full `MVC-0`: M1 (month 6). |
| `GATE-DATA-04` | Gate (Resolution supply) | Every `MVC-0/1` resolver source captured on its cadence by `fforest-mirror` with hashed first-publication snapshots (`C056`) and external anchor; `0` cross-domain pools (`FFOREST-REF-262`); missed releases logged (`FFOREST-REF-268`). Power thresholds and eligibility are `P2`'s (`G-FCST-3`, `GATE-FCST-03`, anytime-valid `n_req`). | Any lane below `n_req` stays `Uncalibrated` (`P2 226`). | M2 (month 12) / M4 (month 24) |
| `KILL-DATA-01` | Kill (`ADJ X4 #9`) | TX planted loblolly (`STDORGCD=1`, `FORTYPCD=161`) fails `OPEN-DATA-1` (`< 20` counties or `< 200` valid remeasured plot pairs), OR **TTPT** suspends or suppresses `> 50%` cells for `2` consecutive bimonthly issues (re-keyed on TTPT alone; LDAF cannot kill the wedge). | Primary fallback: **East-Texas-only** (drop W. LA). If TX planted FIA itself fails `OPEN-DATA-1`: fit growth on **pooled Gulf South planted loblolly** (`TX, LA, MS, AL` FIADB, already mirrored), keep `TTPT` as price anchor, and tag claims `Transferred`. Any region-class change goes to the lead. | M0 week 3 / M1 |
| `KILL-DATA-02` | Kill (Erosion) | USFS restructuring (`E269`) halts FIADB releases or stretches state publication lag beyond `24 mo` across `>= 3` wedge states (`OPEN-DATA-7`). | Freeze mirrored `M0` FIADB snapshots as baseline; switch FIA plot lane to availability-time cohorts + archived panel cross-validation; cap growth claims at `ModelledUncalibrated` beyond frozen vintage. | M2 (month 12) |
| `KILL-DATA-03` | Kill (Legal) | Post-ingest licence change reclassifies a `T1/T2` source to `T4`, or a confidentiality audit detects a re-identification vector in any published world. | Immediately quarantine and tombstone affected `DataSourceRecord`; scrub derived exports; fall back to anonymized marginal-matched synthetic world generator. | Continuous |

- **Bets (`HYPOTHESIS`):**
  - `BET-DATA-1` (tested at `M1`, month 6): `MVC-0` free public data (`TTPT` + `TX/LA/MS/AL FIADB` + `TreeMap 2023` +
    `3DEP` DEM + `ECOMAP 2007` + `SSURGO` + `LF 2025` + `TPO/FRS/BT23`) grounds `Analog-SabinePine-01` with zero `T4`
    taint and passes `GATE-DATA-01..03` without pure-Rust raster infrastructure blocking `M0` (`Falsifier`:
    `KILL-DATA-01` or `GATE-DATA-01/03` fail).
  - `BET-DATA-2` (tested at `M2/M4`, months 12–24): High-count public resolvers (pooled multi-state `FIA` remeasured
    plot panels and `WA DNR`/`BCTS` auctions at `≈ 290/yr`) achieve powered real-world prospective resolution inside 24
    months while Southern stumpage (`TTPT`) operates honestly as a descriptive/coverage monitor without laundering
    regions (`Falsifier`: `KILL-DATA-02` or `< 100` resolved auctions/plots per active lane).
- **Pre-mortem hooks:** `PM-4` (*Federal data erosion, paywall laundering, or 7 U.S.C. § 2276 breach*; earliest signal
  M0–M1: unmirrored 404, missing `terms_sha256`, or silent fallback — mitigated by M0 Week-1 mirror +
  `GATE-DATA-01/02`) and `PM-6` (*Southern clock never powers*, `ADJ X4 #3`, `C100`; earliest signal M0–M2: slippage
  against the verified bimonthly calendar, e.g. a `TTPT` issue `> 88` days late or `< 5` `TTPT` epochs at M12 —
  mitigated by per-domain reporting, `FFOREST-REF-262` / `P2 226`, pooled `FIA` plot-panel registration, and the
  `WA DNR`/`BCTS` auction lane).

### 33.11 OPEN items

| ID | Question | Owner | Deadline | Deciding evidence | Fail-closed default |
|---|---|---|---|---|---|
| `OPEN-DATA-1` | Confirm East TX + W. LA `FIADB` planted-loblolly (`STDORGCD=1`, `FORTYPCD=161`) county cluster count `C` and valid `2015–2025` remeasured plot-pair count (`OPEN-B5-1`). | Data Lead | M0 Week 3 | Executed SQLite query log + SHA-256 manifest in `docs/delivery/`. | Trigger `KILL-DATA-01` (East-TX-only first; pooled Gulf South FIA if TX FIA fails). |
| `OPEN-DATA-2` | **Closed as `FACT` (`C009`):** `USDAForestService/ForestVegetationSimulator` `license.txt:3–7` is US public domain (`5315d09e`), third-party carve-out `:14–20`, tagged releases (`2027.1.1`, `FS2026.3`) verified. Linux build receipt and `volume/NVEL` + third-party audit are `P3A OPEN-GROW-13`. | — | — | `C009`, `license.txt` SHA-256 `ccc0c1df…` | — |
| `OPEN-DATA-3` | Fetch 2026-11-18 amended AR7 CVD rate, Section 232 HTS stacking table, and EPA GHGRP Subpart AA final rule (`E268`, `E275`, `E290–E292`, `OPEN-B5-3`). | Market/Data Lead | M1 (month 6) | Federal Register API v1 JSON receipts. | Use verified `2026-10-19` AR7 rates (`24.75%` all-others) + `10%` Sec 232 scenario range; rely on M0 GHGRP mirror. |
| `OPEN-DATA-4` | Verify `LidarBC` licence text, `VRI 2025 R1` status, `ECOMAP 2025↔2007` crosswalk, `TreeMap 2026-1` provenance, `SSURGO 2026` refresh, and `SIBEC` working URL (`E255`, `E259–E260`, `R6 §7`). | Data Lead | M2 (before `MVC-1`) | Official portal licence/metadata snapshots + `terms_sha256`. | Hold `LidarBC`/`SIBEC` out of `T2`; pin `ECOMAP 2007`, `VRI 2024 R1`, `TreeMap 2023`, `SSURGO 2025`, and `NBAC 2025` (`C060`). |
| `OPEN-DATA-5` | Fetch verbatim text of `16 U.S.C. § 1642(e)` to confirm statutory FIA link from `7 U.S.C. § 2276(d)(10)` (`E293–E294`, `X4 L12`). | Data Lead | M0 Week 2 | Verified US Code snapshot + SHA-256. | Enforce `FiaTpoProtected` (`G-DATA-CONF`) unconditionally as if confirmed. |
| `OPEN-DATA-6` | Confirm `TTPT` delivered-price presence (`5` stumpage products and `4–83` sales/avg already verified, `C058`), working `WA DNR` monthly trust-sale URL (`404`, `X4:11`), and `BLM O&C` / `ID IDL` annual sale counts (`BCTS ≈ 190/yr` & `WA DNR ≈ 100/yr` verified, `C062`). | Data Lead | M0 Week 3 | Quarantined PDF parse logs + dialect rows in `registries/dialects.toml`. | Treat `TTPT` as stumpage-only (`ModelledUncalibrated` delivered proxy); size auction lane at `≈ 290/yr` (`C062`). |
| `OPEN-DATA-7` | Fetch `{ST}_POP_EVAL.csv` for `OR, WA` (Southern lags and GA `53`-delayed-plot 5-subcycle structure verified, `C052–C053`) and estimate empirical cross-plot `ρ̂` / `deff` from first pooled-state FIA residuals (`C057`). | Stats/Data Lead | M0 Week 4 / M1 | Parsed `POP_EVAL` table + residual ICC estimate. | Pool Gulf/SE states under strict rule (`C052`); assume conservative `deff` until `ρ̂` is measured (`C057`). |
| `OPEN-DATA-8` | Decide whether contingent `MVC-2` private partner data (cruises, scale tickets, or separately licensed TMS/Forest2Market) is funded for `L4` promotion (`OPEN-B5-5`). | Owner | M2 (month 12) | Written budget/agreement + walled MNPI plan (`§28.11`). | Remain honestly capped at **L3** integrated workflow on free `MVC-0/1` corpus. |
| `OPEN-DATA-9` | Define network-egress confinement for sealed confirmation sessions so agents cannot fetch underlying public corpora during scoring (`INV-DATA-7`). | `§27/§28` Lead | M1 (month 6) | Container/sandbox policy + `GATE-SEAL-01` check. | No network egress during confirmation sessions. |

### 33.12 What it does not claim

- **No legal or licensing advice.** `LicenseTier` and Appendix F encode conservative engineering guardrails;
  commercial redistribution, `OPEN-SUB-RIDER`, and antitrust aggregation thresholds (`OPEN-AUTH-6`) require
  owner/counsel sign-off.
- **No paid market-data parity.** Free proxies (`TTPT`, `WPU0811`, bottom-up cut-and-haul, synthesized FRS/EIA mills)
  do not replicate Timber Mart-South, Forest2Market, Random Lengths, Forisk, or NCREIF; gaps remain explicitly
  `ModelledUncalibrated`, `Estimated`, or `Indeterminate`.
- **No single-pixel inventory truth or FIA de-fuzzing.** TreeMap 2023 is an aggregate imputation (`E255`); public FIA
  coordinates remain perturbed/swapped (`E253`).
- **No powered Southern stumpage calibration inside 24 months.** `TTPT` and `LDAF` cannot certify small skill margins
  within program time (`C059`, `C099`, `ADJ X4 #2`); real-world skill gates inside 24 months apply strictly to pooled
  FIA remeasured plot panels and PNW/BC public auctions.
- **No zero-from-absence and no L4 from open data alone.** Missing coverage is `NotObservable` (`E270–E271`);
  `L4 Validated` status requires raw physical metrology (`MVC-2`).

---

## 34. The franken_accounting pin and the upstream-ask register

### 34.1 What it owns

P3C §25 is the one definition of the FA bridge: `FaIntent`, `SlotState`, `FaPin`, the slot key FMT-FAKEY-1 sent as
FA's `idempotency_key`, the call protocol (ADR-ACCT-10), exit translation, codes 501–512, verbs and GATE-FA-02/-03.
This section owns which FA build the bridge may call and how that pin moves (§34.2), the acceptance record at a pin
(§34.3), and the register of asks to every sibling (§34.4). The link ban is FFOREST-REF-563 (§30.9).

### 34.2 The FA pin and release cadence

- **ADR-FA-05 — The bridge calls one FA build, which moves only by drift record.** FF-FA-00 holds FA's revision
  (read `b91345bc`, 2026-11-27; HEAD `47a8b993`), the digest of the `fa` binary built from its `git archive`, and the
  digest of FA's exit table (`registries/exit_codes.toml:30–34`; §25.4 translates it). Why: FA was RED at its last
  verified tip (`README.md:16`; E078), and its exits and JSON are the contract a silent upgrade would change.
- **Every call** checks both digests first; a mismatch is P3C's FFOREST-REF-505 (exit 8).
- **Re-pin** only by a GATE-SUB-02 drift record, considered quarterly and when an FA ask lands: GATE-FA-01 green at
  the new pin before any call, and no slot `Sent` or `Unknown` at the old one (INV-ACCT-3).
- **Before M4** the bridge makes no FA calls; §25's outbox and Workpapers carry the intents.

### 34.3 Gates, kills and OPEN

| Gate | Check | Pass criterion | When |
|---|---|---|---|
| GATE-FA-01 | one record at the FA pin: mining's FA-ACC-01…13 pattern (R4 §9) and §25.7's content cases; GATE-FA-03 runs at the same pin | digests equal FF-FA-00; every content case passes; a lost acknowledgement leaves one `Unknown` slot, reconciled with 0 duplicates (506); a unit leg is refused | M4; each re-pin |

- **KILL-FA-BRIDGE.** GATE-FA-01 fails at two consecutive FA pins: the bridge does not ship, and forking FA or
  building a GL is never the answer. Fallback (§25.7): the signed outbox plus Workpapers, FS-3 scored from the local
  exact ledger labelled "not booked"; the asks stay open.

| OPEN | Question | Owner | Deadline | Fail-closed default |
|---|---|---|---|---|
| OPEN-FA-1 | Which FA revision to pin at M4; daemon (`fad`) or CLI only | §25 owner + lead | M4 | CLI only, pinned build, no FA calls before M4 |

Nothing here makes an accounting, tax or GAAP judgment (E075), and no consolidated statements are claimed for FS-3
while FA's consolidation is "not available yet (fa-76hy)" (`README.md:2397,2901`).

### 34.4 The upstream-ask register

**ADR-UA-01 — Every ask carries a fail-closed local path and a needed-by milestone,** so no milestone waits on a
sibling. Why: an ask without a fallback is a hidden dependency. The lead routes asks, with the owner's approval,
into each target's channel; forestry never edits a sibling (INV-UA-1). Rows are drafted, not sent (2026-11-28), in
`registries/upstream_asks.toml` (FMT-ASK-1).

| Ask | To | What | Why (anchor) | Forestry until it lands | Needed |
|---|---|---|---|---|---|
| UA-FSIM-1 | frankensim | P1 basic SG cards, page-cited | 8.5% carbon hazard; FS-1 green-ton sales | twin; ambiguous SG refused (REF-531) | M1 |
| UA-FSIM-2 | frankensim | P2 carbon fraction; bark SG, volume fraction, carbon | §22, §18 | twin | M1 |
| UA-FSIM-3 | frankensim | P3a green MOE + Mp: loblolly, Douglas-fir, western hemlock | the law refuses them (§32.1) | twin; REF-532 on incomplete cards | M1 |
| UA-FSIM-4 | frankensim | P3b strength completion (≈ 610 claims) | green MOR, grade yield | twin; strength contrasts refused | M2 |
| UA-FSIM-5 | frankensim | P3c shortleaf pine, red alder, Pacific silver fir | absent from seed-v1 | downstream packs | M1–M2 |
| UA-FSIM-6 | frankensim | P5a board description, EMC adapter, diffusion oracle | WS-KILN | handbook-fitted surfaces | M2 |
| UA-FSIM-7 | frankensim | P5b wood char card, HHV, char-rate oracle | WS-CHAR, residues | no char contrast; HHV downstream | M3 |
| UA-FSIM-8 | frankensim | S-1 dry-mass moisture axis; green validity convention | grammar supports it (§32.6) | convention rows | M1 |
| UA-FSIM-9 | frankensim | S-2 SG-basis naming guide | E157 precedent | basis-named properties | M1 |
| UA-FSIM-10 | frankensim | S-3 population variability (pack v9) | `fs-matdb/src/lib.rs:946–957` | `*_cv` / `*_sd` claims | M2 |
| UA-FSIM-11 | frankensim | S-4 categorical-claim convention | grades, durability, fuel models | selector axis + code table | M2 |
| UA-FSIM-12 | frankensim | reconvergence: the suite's asupersync version, suite toolchain, versioned sibling deps, Component v1 | `Cargo.toml:201`; toolchain; `fs-ports/CONTRACT.md:102` | worker closure and lifts | M4 |
| UA-FSIM-13 | frankensim | Sobol direction numbers beyond 10 dims (ADJ X7's UA-FSIM-QMC) | `qmc.rs:22,31` | ≤ 10 QMC dims, rest keyed Philox | M2 |
| UA-FSCI-1 | frankenscipy | sparse LP/MILP (CSC/CSR), warm-started B&B, MILP dual bounds, tagged | dense rows (`linprog.rs:208–216`), m×m basis (`:769–781`); `mip_dual_bound` 0 at v0.5.1, 8 at HEAD; 1,000 × 120,000 × 8 B = 0.96 GB (B4:267–270) | small exact instances; HiGHS test Oracle; B4-SOLVE M9–M12 (ADJ X3) | M2–M3 |
| UA-FSCI-2 | frankenscipy | raise or tile `MAX_RBF_POINTS = 4096` | `fsci-interpolate/src/lib.rs:6227` (v0.5.1) | tiled local interpolation; refuse above cap | low |
| UA-FSCI-3 | frankenscipy | manifest licence matching its rider `LICENSE` (`license-file`), shipped in each crate | `Cargo.toml:29` says `"MIT"`; fsci-opt 0.5.1 ships none | G-RIDER reads repo `LICENSE` text | M0 |
| UA-FSQL-1 | frankensqlite | crates.io release on asupersync ^0.7 | HEAD `Cargo.toml:216`; crates.io 0.5.1 | separate ingest (ADR-SUB-03) | M2 |
| UA-FMCP-1 | fastmcp_rust | release on asupersync 0.7.x and the suite toolchain | `Cargo.toml:44` | MCP closure | M2 |
| UA-ASUP-1 | asupersync | reconcile IO-capability docs (`README.md:55` vs `:340–343`, ASUP-E009) at a tag | MOR Part B | IO only in runtime and V layer | M1 |
| UA-ASUP-2 | asupersync | feed the unfed LabRuntime oracles (12 of 24 per report) | E111 | own protocol oracles (INV-CX-5) | M1 |
| UA-ASUP-3 | asupersync | CPU-bound kernel pattern; spawn cost re-measured on 0.7.x | E113 at `791a2e356` | task per replicate; own benchmark | M1 |
| UA-ASUP-4 | asupersync | a tagged 0.7.x patch when HEAD fixes are needed | 197 commits past v0.7.0 | pin `=0.7.0`, no git rev | as needed |
| UA-FA-1 | FA | units: short ton, tonne, MBF, m³, cord, CCF, acre, hectare, tCO2e | E077; R4 §10 P0 | money legs + memo (ADR-ACCT-04) | M4 |
| UA-FA-2 | FA | custom dimension kinds (tax blocks vs GAAP pools; income-test class) | `ids.rs:444` | §25 mapping; chart-leaf encoding | M4 |
| UA-FA-3 | FA | consolidation: translation, CTA, unrealized-profit elimination (fa-76hy) | E080 | per-entity statements, gap reported | M4 |
| UA-FA-4 | FA | authenticated segregation of duties | E081 (V19) | release via `fforest-authd` (§28) | M4 |
| UA-FA-5 | FA | close-run cap above 16, or generated tasks | `limits.rs:105` | two close runs | M4 |
| UA-FA-6 | FA | depletion / units-of-production schedule; schedule supersession | R4 §10 P1 | computed in §25, posted as money | M4 |
| UA-FA-7 | FA | fair-value remeasurement; non-currency `Rate` documents | R4 §10 P1 (IAS 41) | marks computed in the pack | after M4 |
| UA-FA-8 | FA | forestry document kinds (cruise, scale ticket, appraisal, deed, permit) | R4 §10 P1 | generic kind + forestry tag | M4 |
| UA-SUITE-1 | suite owners | one toolchain (2026-07-06 and 2026-08-25 → 2026-08-31) | X-B1-7; R5 §7.5 U-7 | a closure per toolchain | — |
| UA-SUITE-2 | owner | suite geospatial crate from `fforest-geo` and `fmine-crs`; one CRS registry | C005/C006 | local `fforest-geo` | M3 |

Not raised: censored maximum likelihood in fsci-stats exists at the pinned release
(`frankenscipy@v0.5.1:crates/fsci-stats/src/censored.rs`), so R5's ask is met.



## Appendix E · Public-data catalog

### E.1 Catalog conventions, status codes, and digest corrections

This catalog consolidates the US and Canadian free public forest-data universe (`R6`, `MOR_CASE` `E249–E294`, `P02`,
`X4`, `ADJ X4`). Status tags follow `R6` updated by primary re-fetches through `2026-11-28`: **`V`** verified from an
official page, API, or dated release; **`P`** partly verified (endpoint live, minor version/licence/current year
unconfirmed); **`U`** unverified (`[U]`, must be checked before reliance); **`B`** banned (`T4Banned`, listed solely
to prevent accidental ingest). Role tags: **`SEED`** world initialization, **`CAL`** parameter calibration, **`VAL`**
held-out validation, **`DRV`** exogenous driver, **`CON`** regulatory/physical constraint. `Obs?` distinguishes
observations (`Yes`) from modelled priors (`No`, `G-DATA-OBS`).

**Binding tier rules on `registries/sources.toml` (`FMT-DATASRC-1`):** (1) One `source_id`, one `LicenseTier` (a
catalog row naming multiple publishers expands to separate `source_id`s). (2) Status `B` ⇒ `T4Banned`. (3) Status `U`
or any unverified licence/terms ⇒ `T3IsolatedOrFactsOnly { FactsOnlyNoRawExport }` until a `terms_sha256` snapshot
proves otherwise. (4) A US federal work is `T1` (`17 U.S.C. § 105`) only if its terms page names no third-party
restriction (`E279`: never infer from `.gov`). (5) Derived artifacts carry the `LicenceSet` union of input tiers and
notices, never their maximum alone.

**Mandatory corrections superseding `R6` (`MOR_CASE:547–552`, `C009`, `C052–C060`, `C100`):**
1. **LANDFIRE (`E287` vs `E258`):** Latest vintage is **LF 2025 CONUS Final Update (`2026-10-27`)**, not LF 2024;
   historical disturbance products retired `2026-01-28`.
2. **East TX TTPT (`E289`, `C056`, `C058` vs `E263`):** Latest issue at cutoff is **`2026 Jul–Aug`** (`datePublished
   2026-10-20`, verified lag `46–72 d`, median `50 d`, `5` products); footnote 4 states prior periods are revised and
   issues are re-posted (`FirstPublicationHashed` mandatory); delivered-price coverage remains `[U]`.
3. **LA LDAF (`C100`, `X4 §3.2` vs `E263`):** Q1/Q2-2026 quarterly PDFs verified at source with `6/15 (40%)` and
   `8/15 (53%)` pine cell suppression, `-28%` Q1 pine sawtimber revision (`$62.48 -> $44.96/MBF`, chip-n-saw `-31%`),
   and `$/MBF Doyle` / `$/standard cord` units; demoted from co-anchor to `VAL` stream.
4. **FVS (`C009` vs `E286`):** GitHub `license.txt` declares US public domain (`:3–7`) with a third-party carve-out
   (`:14–20`, `5315d09e`) and tagged releases (`2027.1.1`, `FS2026.3`); `volume/NVEL` + third-party audit and Linux
   build live in `P3A OPEN-GROW-13`.
5. **Resolution lags (`C052–C054`, `C060`):** FIA `INVYR ≠ calendar year` so the strict 24-mo rule IS feasible in most
   Southern states (GA `374–1,660` forested plots/yr; `5/10` other Southern states median lag `≤ 9 mo`); GA's `5 -> 10
   yr` window reflects `53` delayed locations so effective `k ≈ 5`; `NBAC` publishes in `4–6 mo` (`2025` posted
   `2026-05-22`); `MTBS` whole fire years require `~21–33 mo`.

### E.2 US Forest Service inventory, management, disturbance, and science archives

| Source (Owner) | Coverage, Resolution, Vintage | Licence / Tier | Status | Obs? | Roles & MVC | Key Gotchas / Anchors |
|---|---|---|---|---|---|---|
| **FIADB** (USFS FIA) | All US; `~1 plot / 6,000 ac`; tree/plot/cond/DWM; East/South `5–7 yr` (GA eff. `k ≈ 5`, `C053`), West `~10 yr`; CSV & SQLite | Public domain (`T1`) | **P** (9.x unconfirmed; lags `V` `C052`) | Yes | `SEED, CAL, VAL` (`MVC-0/1`) | Perturbed `0.5–1 mi`, `~20%` private swapped (`7 U.S.C. § 2276`, `E253`, `E293`); never sum across `EVALID` (`E254`); retroactive `MODIFIED_DATE` (`C055–C056`); 2026 restructuring (`E269`). |
| **EVALIDator / FIADB-API / DATIM** (USFS FIA) | State/county design-based totals + SEs; REST JSON (`v2.1.7`, `2026-07-30`, `P02:29`) | Public domain (`T1`) | **P** | Yes | `VAL, CAL` (`MVC-0/1`) | Rate-limit calls; store `EVALID` with every result; moving windows dilute state GRM annual signal (`C054`). |
| **rFIA / FIESTA** (Stanke et al. / USFS) | R packages for offline design-based FIADB estimators | GPL (`T3`) | **U** | N/A | Offline `VAL` oracle (`MVC-0`) | Copyleft (`T3` subprocess only); `rFIA` maintenance intermittent (`R6:53`). |
| **TPO / NRUM** (USFS FIA) | County-of-origin mill roundwood receipts & residues (e.g., AL 2024) | Public domain (`T1`) | **V** | Yes | `CAL, VAL` (`MVC-0/1`) | Individual mills confidential (`E261`, `E278`); cycles differ by state; residue-only mills excluded. |
| **NWOS** (USFS FIA) | Private owner holding sizes, objectives, harvest intentions (`2013, 2018, 2023`) | Public domain (`T1`) | **V** | Yes | `SEED` (`MVC-1`) | Stated intentions; microdata restricted (`E278`); survey weights mandatory (`R6:55`). |
| **Forest ownership circa 2017** (USFS NRS, `RDS-2020-0044`) | CONUS `250 m`, eight ownership types incl. corporate, TIMO/REIT, family | `T3` until `terms_sha256` confirms federal `T1` | **P** (URL 200) | No | `SEED` (`MVC-0`, `§19`/`§27`) | Modelled from FIA and parcels (`is_observation = false`); never a per-parcel owner claim. |
| **RPA Assessment** (USFS) | `2020–2070` regional/national timber & land-use scenarios (`GTR WO-102`) | Public domain (`T1`) | **V** | No | `DRV, VAL` (`MVC-1`) | Coarse scenarios, not forecasts; 2030 edition pending (`R6:56`). |
| **TreeMap 2023** (USFS GTAC / Fire Lab) | CONUS `30 m` imputed FIA plot/tree lists (`RDS-2026-0038`, pub. `2026`) | Public domain (`T1`, cite) | **V** (`E285`) | No | `SEED` (`MVC-0`) | Aggregate use only (`FFOREST-REF-255`); inherits FIA fuzzing (`E255`); check EE `2026-1` (`OPEN-DATA-4`). |
| **BIGMAP** (USFS FIA) | CONUS `30 m` AGB for `327` species (`~2014–2018`) | Public domain (`T1`) | **P** | No | `SEED` prior | Static vintage; superseded by TreeMap (`R6:58`). |
| **FIA Carbon / Res. Bull. WO-103** (USFS) | National forest GHG flux `1990–2024` (pub. `2026-07`) | Public domain (`T1`) | **V** | No | `CAL, VAL` (`MVC-1`) | Do not splice across editions; authoritative US flux source ambiguous vs EPA (`R6:59, 192`). |
| **FACTS / EDW Harvest & Roads** (USFS) | NFS harvest/silviculture polygons (`EDW_TimberHarvest_01`), NFS road lines, Roadless Areas | Public domain (`T1`) | **V/P** | Yes | `SEED, CAL, CON` (`MVC-0/1`) | Polygons incomplete & mix planned/accomplished (`SUID` join); Roadless rescission proposed `2026-08-20` (`91 FR 53827`, not final, `R6:70`). |
| **USFS ECOMAP Ecological Subsections 2007** (`S_USA.EcomapSubsections`, Cleland et al., GTR WO-76) | CONUS polygons (`1,233` features, NAD83 `EPSG:4269`); `ECOMAP07` (`2007-01-01`, EDW rel. `2017-05-04`, `26.1 MiB` shapefile ZIP); refresh: `"As needed"`; EDW also lists `Ecomap 2025` | Public domain (`T1`, constraints `"None"`) | **V** (HTTP 200 `2026-11-28`) | No | `SEED, CON` (`MVC-0/1`, `§13`/`§14`) | Pin **2007** (`FVS-SN sn/dgf.f` maps 1995/2007 `EcoUnitCode`s; `2025` crosswalk in `OPEN-DATA-4`); unknown subsection → `Unknown` (`P3A §13` step 8). CONUS-only; 4 URLs verified `200 OK` in E.7. |
| **USFS Cut & Sold / Forest Sale PDFs** | Quarterly/annual federal volume & bid PDFs (FY2025 cut `2.52 BBF`) | Public domain (`T1`) | **V/P** | Yes | `DRV, CAL` (`MVC-1`) | Firewood added to "sold" in FY2023 (series break); decentralized forest PDFs (`R6:67–68`). |
| **SILVIS WUI Maps** (UW / USFS) | CONUS census-block WUI `1990–2020` (`RDS-2015-0012`) | `T3` until verified (`U`) | **U** | No | `CON` (`MVC-1`) | 2020 vintage; census-block geometry (`R6:71`). |
| **IDS Aerial Survey** (USFS FHP + states) | Annual sketch-mapped insect/disease polygons + survey extents | Public domain (`T1`) | **V** | Yes | `CAL, DRV` (`MVC-1`) | **2025 collapsed** (`<25%` CA, East stopped `2023`, `E270`); always require survey-extent mask (`FFOREST-REF-254`); `2019` DMSM shift (`R6:77`). |
| **NIDRM** (USFS FHP) | CONUS `2024–2038` `>25%` BA-loss risk (`2012` GIS `CC BY 4.0`) | `CC BY 4.0` (`T2`, `2012`) | **V** (`2024` raster `P`) | No | `CAL` prior (`MVC-1`) | Modelled prior, not observation; 2024 raw raster download unconfirmed (`E279`, `R6:78`). |
| **LANDFIRE** (USGS / USFS) | US `30 m` EVT/EVC/EVH, BpS, FBFM40, canopy fuels, annual dist (**LF 2025 CONUS Final `2026-10-27`**) | Public domain (`T1`) | **V** (`E287`) | No | `SEED, CAL, CON` (`MVC-0/1`) | Overrides `R6` LF 2024 (`E287`); historical dist retired `2026-01-28`; `~9 mo` dist lag (`C060`); fuels are calibrated priors. |
| **Wildfire Risk to Communities (FSim)** (USFS) | US burn probability & conditional flame length (`270 m` FSim upsampled `30 m`, `2020` fuels) | **`CC BY 4.0`** (`T2`, `E279`) | **V** | No | `CAL, VAL` (`MVC-1`) | Annual mean only (no extreme-year portfolio tail, `B6`); hazard update slated early `2027` (`E266`). |
| **MTBS** (USGS EROS / USFS) | Fires `>= 1,000 ac` W / `>= 500 ac` E since `1984` (rel. `2026-11-05`, `~31k` fires) | Public domain (`T1`) | **V** (`C060`) | Yes | `CAL, VAL` (`MVC-1`) | Spectral dNBR (map to mortality via FIA/RAVG); small fires omitted; whole-year lag `21–33 mo` (`C060`). |
| **FPA-FOD 6th ed.** (USFS RMRS, `RDS-2013-0009.6`) | US wildfire records `1992–2020`, all sizes (point, size, cause, dates) | `T3` until `terms_sha256` confirms federal `T1` | **P** (URL 200; newer ed. `[U]`) | Yes | `CAL` (`MVC-0` E. TX check; `MVC-1`, `§21`) | Points, not perimeters; reporting completeness varies by agency/year; join to MTBS by fire id where both exist. |
| **RAVG** (USFS) | Post-fire BA/canopy loss on NFS lands within weeks | Public domain (`T1`) | **V** | Yes | `CAL` salvage (`MVC-1`) | NFS lands only (`R6:82`). |
| **LCMS v2025-11** (USFS GTAC) | US `30 m` annual change/cover/use `1985–2025` | Public domain (`T1`) | **V** | No | `SEED, VAL` (`MVC-0/1`) | Fast/slow loss classes, not explicit harvest cause; CONUS ends Sep of final year (`E258`, `R6:83`). |
| **USFS RDA, Treesearch & FPL** | DOI datasets (`RDA`), GTR/cost/taper PDFs (`Treesearch`), Wood Handbook `FPL-GTR-282` (`2021`), Market Review (`2022–2026`) | Public domain (`T1`; cite; FPL review cites paid data → `T3` facts-only) | **V** (`GTR-282` `U`) | Mixed | `CAL, VAL` (`MVC-0/1`) | Treesearch `"under review"` → mirror M0 Week 1 (`R6:90`); never redistribute Random Lengths/CME tables quoted in FPL Market Review (`E281`). |

### E.3 US geospatial, satellite, climate, soils, and regulatory datasets

| Source (Owner) | Coverage, Resolution, Vintage | Licence / Tier | Status | Obs? | Roles & MVC | Key Gotchas / Anchors |
|---|---|---|---|---|---|---|
| **3DEP Lidar & DEMs** (USGS) | US baseline complete `2026-09-30` (`>= QL2`, `2+ pts/m²`, `1 m`/`10 m`/`30 m` DEMs, `2008–2026`); AWS/PC COPC | Public domain (`T1`, `E288`) | **V** (`E288`) | Yes | `SEED, CON`: `1` & `1/3` arc-sec DEM in `MVC-0`; point clouds, `1 m` DEM & CHM in `MVC-1` | `<= 15 yr` vintage spread, mixed leaf-on/off (`E260`); lidar/CHM deferred to `MVC-1` (`ADJ X4 #7`); never join to fuzzed FIA `PLT_CN`. |
| **Census TIGER/Line Roads** (US Census Bureau) | All US; annual vintages; `PRIMARYROADS`/`ROADS` per county | Public domain (`T1`) | **V** (URL 200) | Yes | `SEED` (`MVC-0`, `§13`/`§17`) | Private-land haul geometry (`MTFCC` class only, no weight limits or surface class); pair with state DOT inventories in `MVC-1`. |
| **NTAD** (USDOT BTS) | US rail lines, ports, intermodal terminals | `T3` until `terms_sha256` confirms federal `T1` | **P** (URL 200) | Yes | `SEED` (`MVC-1`, `§17`) | Network geometry only; no tariffs or capacity schedules. |
| **Annual NLCD Coll. 1.1** (USGS EROS) | CONUS `30 m` `1985–2024` (rel. `2025-06-25`); supersedes retired **LCMAP** (`1985–2021`) | Public domain (`T1`) | **V** | No | `SEED, CAL` (`MVC-1`) | Clearcuts appear as shrub/grass (not deforestation); never mix with retired LCMAP (`E272`, `R6:99–100`). |
| **NHD / NHDPlus HR / 3DHP** (USGS) | Streams/catchments (`NHD` retired `2023-10-01`; `NHDPlus HR` Rel. 2 static; `3DHP` rolling out) | Public domain (`T1`) | **V** | Yes | `CON` (`MVC-0/1`) | `3DHP` takes years for national completion (`E272`); state forest-practice stream types override NHD (`R6:101`). |
| **PAD-US 4.1 & NCED** (USGS / partners) | Public fee lands, GAP codes, easements (`v4.1`, `2025-03`) | Public domain (`T1`; NGO mix check) | **V** | Yes | `SEED, CON` (`MVC-0/1`) | Easement coverage incomplete; mixes NGO partner data (`E279`, `R6:102`). |
| **Landsat C2, HLS v2.0 & NAIP** (USGS / NASA / USDA FSA) | `30 m` Landsat 8/9 (`1972–pres`), `30 m` HLS `~1.6 d` revisit (`2013–pres`), `30/60 cm` NAIP (`2025` done, `2026` partial) | Public domain (`T1`) | **V/P** | Yes | `DRV, VAL` (`MVC-1`) | Pull from DAAC/AWS/Planetary Computer, never GEE prod (`E280`); L7 SLC gap; NAIP uneven state years (`R6:103, 114–115`). |
| **GEDI L2A/L4A/L4B & ICESat-2 ATL08** (NASA) | GEDI `51.6°N–51.6°S` (`L2A V003` active after `2023-03..2024-04` gap; `L4B v2.1` `1 km`); ATL08 global | Public domain (`T1`) | **V/P** | Yes | `CAL, VAL` (`MVC-1`) | GEDI misses northern BC (`> 51.6°N` → `NotObservable`, `E271`); use ATL08 north of `51.6°N` (`R6:109–110`). |
| **NISAR & Sentinel-1/2** (NASA–ISRO / ESA Copernicus) | NISAR L-band SAR (public `2026-07-20`, `~12 d`); Sentinel-1C/1D (`2026-04-17`) & S2 `10–20 m` | NISAR free (`T1`); Copernicus (`T2` notice) | **V/P** | Yes | `DRV` (`MVC-1`) | Copernicus derivatives MUST state `"contains modified Copernicus Sentinel data [year]"` (`E279`). **ESA BIOMASS** `[U]` does not acquire over NA (`R6:112`). |
| **Hansen GFC v1.13 & Meta/WRI 1 m CHM** | Global `30 m` tree-cover loss `2001–2025` (`v1.13`); global `1 m` CHM (`2009–2020` Maxar, `2024` rel.) | **`CC BY 4.0`** (`T2`, `E279`) | **V** | No | `CAL, SEED` (`MVC-1`) | GFC loss includes rotation harvest, pre/post-2011 break; Meta CHM `2.8 m` MAE, saturates in tall PNW conifers (`R6:116–117`). |
| **NOAA Storm Events & HURDAT2** (NCEI / NHC) | County storm events `1950–pres` (new URL `2026-08-25`); Atlantic tracks `1851–2025` (`2026-02-27`) | Public domain (`T1`) | **V** | Yes | `DRV, CAL` (`MVC-1`) | Billion-Dollar Disasters retired `2025` (`E272`); HURDAT2 is track-only (`E267`, derive wind swath); align to `1984–2025` common window for joint draws (`ADJ X6`). |
| **Daymet V4 R1, PRISM 800 m, gridMET & FIRMS** | Daymet `1 km` NA `1980–2025` (`1950–2025` incl. PR `[U]`); PRISM `800 m` CONUS (free since `2025-03`); gridMET `4 km` CONUS; FIRMS VIIRS `375 m` | Daymet/FIRMS (`T1`); PRISM (`T3` pending raw-redistribution terms); gridMET (`T3`, `U`) | **V** (`PRISM` terms, `gridMET` `U`) | Mixed | `DRV, VAL` (`MVC-0/1`) | Separate `source_id`s per publisher; check PRISM raw redistribution terms (`R6:120`); FIRMS Suomi-NPP stopped `2026-11-02`, MODIS ends `2027` → pin NOAA-20/21 VIIRS (`E271`). |
| **US Drought Monitor** (NDMC/UNL, USDA, NOAA) | Weekly county drought classes `D0–D4`, `2000–present` | `T3` until `terms_sha256` snapshot | **P** (URL 200) | Yes (expert-blended) | `DRV` (`MVC-1`, `§21`) | Categorical expert-blended covariate (drought→beetle→salvage lags); never a continuous moisture measurement. |
| **EIA Gasoline & Diesel Fuel Update** (EIA) | Weekly retail on-highway diesel by PADD (`PADD 3` Gulf Coast) | Public domain (`T1`) | **V** (URL 200) | Yes | `DRV` (`MVC-0`, `§17`) | Weekly and revised; resolves under `FirstPublicationHashed`. |
| **SSURGO / gSSURGO / gNATSGO** (NRCS) | US `1:12k–1:24k` & `10 m` raster; `forprod` SI & forestry operability; Oct 1 annual refresh (`2025` `V`, `2026` `U`) | Public domain (`T1`) | **V** (`2025`) | Mixed | `SEED, CAL, CON` (`MVC-0`) | Component-level `1960–1990` values; varying base ages (`25`/`50 yr`); missing `forprod` → `NotObservable` (`E257`). |
| **EPA ECHO/FRS, TRI/NEI & GHGRP AA** | NAICS `321/322` facility register, permits, pulp biogenic CO₂ (`RY2025` due `2026-10-30`) | Public domain (`T1`) | **V** (`GHGRP`), **U** (`ECHO`) | Yes | `SEED, CON` (`MVC-0`) | Closed mills linger in FRS (`E262`); GHGRP Subpart AA removal proposed Sept `2025` → mirror M0 Week 1 (`E275`). |
| **USFWS ECOS/NWI, USACE 404/RIBITS, OSHA/FMCSA & State BMPs** | T&E habitat (RCW, NSO, murrelet, NLEB), wetlands, `404(f)` permits, logging safety/trucks, state BMP audits (GA `96.76%`, E. TX `88.2%`) | Public domain (`T1`; state PDFs `T3` facts-only) | **U** (`BMPs` `V`) | Yes | `CON, CAL` (`MVC-0/1`) | Ranges `!=` occupancy; NWI vintages `1970s–2020s`; `404(f)` silviculture exemption conditional on BMPs (`R6:201–206`). |

### E.4 US state stumpage, trust auctions, parcels, macro, trade, and carbon registries

| Source (Owner) | Coverage, Resolution, Vintage | Licence / Tier | Status | Obs? | Roles & MVC | Key Gotchas / Anchors |
|---|---|---|---|---|---|---|
| **East TX TTPT** (Texas A&M Forest Service) | East TX bimonthly + annual volume-weighted stumpage (`<= 60` cooperators, `5` products, `4–83` sales/avg; latest `2026 Jul–Aug`) | Free PDF (`T3` facts-only) | **V** (`E289`, `C058`) | Yes | **Primary South `CAL/DRV`** (`MVC-0`) | Thin samples; `$/ton`; prior periods revised (fn. 4, `C056`); delivered-price presence `[U]`; sole primary Southern anchor (`ADJ X4 #1`, `C100`). |
| **TX A&M Forest Service Harvest Trends** | Annual Texas timber removals and delivered value by county and product | State PDF (`T3` facts-only) | **P** (URL 200) | Yes | `CAL, VAL` (`MVC-0`, `§19`) | Annual TPO cross-check; audit for TMS-derived tables before ingest; separate volume and value dialect rows. |
| **LA LDAF Quarterly & Severance** (LA Dept. Ag & Forestry) | Quarterly bid/negotiated stumpage (5 areas × 8 products) + annual `2026` severance | Free PDF (`T3` facts-only) | **V** (`C058`, `C100`) | Yes | **`VAL` only** (`MVC-0`) | Verified `6/15 (40%)` & `8/15 (53%)` pine suppression Q1/Q2-2026, `-28%` Q1 revision, `$/MBF Doyle` & `$/cord` (`C100`); requires `Redacted` + `OutcomeVintageRule`. |
| **TX Comptroller & LA Tax Commission Timber Values** | Annual per-acre timberland productivity/use tax values by region & soil/site class (two `source_id`s) | State public (`T3` facts-only) | **U** (portals 200) | Yes | `DRV` (`MVC-0`, `§20`/`§25`) | Property-tax bases for carry cost, not market prices; millage is per taxing unit; pin statute edition. |
| **MS State & UADA Extension Timber Reports** | Quarterly MS/AR summaries (Q2/Q3 `2026`) | **Licensed TMS (`T4Banned`)** | **B** (`E281`) | Yes | **Banned** (`FFOREST-REF-251`) | Republishes Timber Mart-South (`E281`); never ingest, fit, or ship. GA has no free official series (`E263`). |
| **NC, OK, PA, OH, MI, WI, MN, ME State Reports** | Regional stumpage/processor reports (`PA` Q2 `2026`, `OH` Jan `2026`, `MI/WI` `2026`, `ME` `2024/2023`) | State PDFs/tables (`T3` facts-only) | **V/P** | Yes | Non-South `CAL/VAL` (`MVC-1`) | Check NC/OK for TMS taint before ingest; thin samples (`PA` red oak `n = 4`, `R6:162`); Doyle/tax smoothing caveats. |
| **WA DNR Trust Sales & FPARS; WA DOR** | Monthly Board trust bids (`99/100` FY26, `403,744 MBF`, `C062`), nightly FPARS permits, semiannual DOR tables (`WSR 26-14-025`) | Separate `source_id`s: `T3` (sales PDFs, DOR); `T2` only if FPARS states open licence | **V** (`URL 404` `X4:11`) | Yes | **PNW fast `CAL/VAL`**, `CON` (`MVC-0/1`) | Verify working trust-sale URL (`OPEN-DATA-6`); DOR tables tax-smoothed; FPARS approval `!=` harvest (`R6:140–142`). |
| **BLM O&C, ODF FERNS/BBER, CAL FIRE/CDTFA, ID IDL, MT DNRC** | Western OR auctions (`FY25` `241 MMBF`, `Q1/Q3 2026`), OR harvest/mill census (`BBER`), CA THPs/yield tax, ID monthly endowment sales | Separate `source_id`s: `BLM` (`T1`); State PDFs/GIS (`T3`) | **V/P** (`MT` `U`) | Yes | PNW/West `CAL/VAL/CON` (`MVC-1`) | FERNS/CalTREES approvals `!=` harvests; NTMP metadata advises against redistribution (`R6:136–146`). |
| **Statewide Parcels & Severance Taxes** | Free statewide layers (TX StratMap, NC, FL, MT, WA) + current-use & severance tax rolls | One `source_id` per state; default `T3` + `ParcelPiiStripped` | **P/V** | Yes | `SEED, DRV` (`MVC-0/1`) | Strip owner names/addresses pre-staging (`FFOREST-REF-265`, `E282`); no free national layer (Regrid `T4`). |
| **Census Starts, CBP & AIES; BLS PPI/QCEW/OEWS; EIA-63C/860/923; FRED** | Housing starts, county NAICS `1133/321/322`, `2024` AIES (`2026-09-03`), `WPU0811` (`270.307` Feb `2026`), pellet prices (`74` plants Jul `2026`) | Public domain (`T1`; verify FRED series terms) | **V/U** | Yes | `SEED, CAL, DRV` (`MVC-0/1`) | CBP cells suppressed (`Redacted`); AIES `!=` ASM; BLS dropped `~350` PPIs Jul `2025` (`WPU0811` continues); EIA-63C `>= 10k t/yr` only (`E275`, `R6:170–177`). |
| **USITC DataWeb & Federal Register AD/CVD + Sec 232** | Monthly HS `4401–4412/47xx` trade; AR7 finals `2026-10-19` (`24.75%` all-others: CVD `14.11%` + AD `10.64%`, `E290–E292`); `10%` Sec 232 (`Proc. 10976/11000`) | Public domain (`T1`) | **V** (`E290–E291`) | Yes | `DRV` (`MVC-1`) | DataWeb API needs Login.gov; `2026-11-18` CVD amendment & Sec 232 HTS stack in `OPEN-DATA-3`; cabinet tariff `50%` `2027-01-01` (`E268`). |
| **SEC EDGAR & SEDAR+** | `10-K/10-Q/40-F` XBRL (`WY, RYN` post-`2026-01-30` PCH merger, `LP, BCC, UFPI, IP, SW, PKG, MERC, WFG, CFP, IFP`) | Public (`T3` facts-only; `<= 10 req/s`) | **V** (`E265`, `E274`) | Yes | `VAL` (`REIT-MACRO-CHECK`, `MVC-1`) | Declare User-Agent; M&A segment restatements; anonymized analog labels only (`E284`). |
| **CARB, WA Ecology, CAR, ACR, Verra, FSC & SFI** | Compliance offset issuances (Q1–Q3 `2026`); **WA Ecology Ch. 173-446 WAC** (adopted `2026-06-16`, eff. `2026-07-17`, `C098`); **CAR v5.1 (`2023-07-20`)** (`C098`); Verra registry (`2026-07-27`) | CARB/WA WAC (`T1`/`T3` state); CAR/ACR/Verra/FSC/SFI (`T3` facts-only) | **V/P/U** | Yes | `CAL, CON` (`M3` carbon) | CAR v5.1 PDF copyrighted (SHA-256 `a852c03d…`, `C098`); FSC/SFI/Verra restrict bulk commercial reuse & trademarks (`E282`); never mirror raw PDFs publicly. |
| **DOE BT23 & State Hurricane Assessments** | BT23 harvest/chipping costs (`BioenergyKDF`); AL Isaias (`2026`, `2.5M t`), NC/TN Helene (`2024`), GA Idalia (`2023`) | BT23 `T1`/`CC0`; state assessments `T3` | **V** | Mixed | `CAL` (`MVC-0/1`) | BT23 is modelled supply/cost (`is_observation = false`); state storm figures are agency estimates (`R6:272–273`). |
| **Paid Series (TMS, F2M, Random Lengths, Forisk, RISI, NCREIF, Regrid, CME, HMR, Argus)** | Commercial price, mill, parcel, return, and futures datasets | **Proprietary (`T4Banned`)** | **B** (`E276–E281`) | Yes | **Banned** (`FFOREST-REF-251`) | Excluded from public lane; CME delayed quotes cannot be stored/redistributed (`E281`). |

### E.5 Canadian federal and provincial forest datasets

| Source (Owner) | Coverage, Resolution, Vintage | Licence / Tier | Status | Obs? | Roles & MVC | Key Gotchas / Anchors |
|---|---|---|---|---|---|---|
| **Canada NFI** (CFS + provinces) | `2×2 km` photo grid + `1,100+` ground plots (`T0`, `T1`, `T2` in progress; listing `2026-04-17`) | `OGL-Canada` (`T2`; plot request) | **V** | Yes | `CAL, VAL` (`MVC-1`) | **Plot locations confidential** (`R6:212`); sparse in managed BC vs VRI. |
| **SCANFI v2 & NTEMS** (CFS) | Canada `30 m`: SCANFI `v2` (`~2020`, rel. `2026-01`); NTEMS annual change `1985+`, species `1984–2022`, structure `2022` | `OGL-Canada` (`T2`) | **V/P** | No | `SEED, CAL` (`MVC-1`) | Modelled Landsat/photo-plot products (`is_observation = false`, `R6:213–214`). |
| **CanLaD v1.1** (CFS Laurentian) | Canada `30 m` fire/harvest/insect/wind `1985–2025` (readme `2026-05-08`; pre-1985 to `1965`) | `OGL-Canada` (`T2`) | **V** (`E273`) | No | `SEED, CAL` (`MVC-1`) | Partial harvest missed; v1.1 adds Sentinel-2 filter for noisy defoliation (`R6:215`). |
| **NFD, StatCan 16-10-0017 & CanElevation** | Provincial harvest/silviculture (`Zenodo` `2026-04-17`), monthly lumber (`3.87M m³` May `2026`), HRDEM/lidar | `OGL-Canada` / `StatCan Open` (`T2`) | **V/P** | Yes | `SEED, DRV, VAL` (`MVC-1`) | NFD `~14 mo` lag; StatCan metric/unadjusted; CanElevation patchy/mixed vintages (`R6:216–220`). |
| **CWFIS: NFDB & NBAC** (CFS) | Fire perimeters `1950s+`, NBAC `1972–2025` (`2025` rel. `2026-05-13`, `4–6 mo` lag, `C060`) | `OGL-Canada` (`T2`) | **V/P** (`C060`) | Yes | `CAL, DRV` (`MVC-1`) | `NBAC` fits inside 24-mo monitor window (`C060`); CWFIS web pages intermittent (`R6:219`). |
| **BC VRI R1, RESULTS, Cutblocks & FTEN** (BC Gov) | Province photo-interpreted stand polygons (`VRI 2024 R1`, stds `2025-10-28`), silviculture `~1987+`, cutblocks `~1900+` | **`OGL-BC`** (`T2`) | **V/U** | Mixed | `SEED, CAL, CON` (`MVC-1`, `M3`) | Vintages `1960s–2020s` projected by VDYP (not remeasured, `E259`); enforce `IndigenousOcap` on Nations' tenures (`E284`). |
| **BC BEC Map & SIBEC** (BC Gov) | Biogeoclimatic zones/subzones/variants (`BEC`); site index by site series (`SIBEC`) | Separate `source_id`s: `BEC` `OGL-BC` (`T2`); `SIBEC` `T3` (`U`) | **V/U** (BEC 200; SIBEC 404) | No | `SEED, CAL` (`MVC-1`, `§14`/FS-2) | Pin `BEC` version to `TIPSY`/`VDYP` expectation; `SIBEC` values are modelled estimates (`OPEN-DATA-4`). |
| **BC HBS, BCTS, Appraisal Manuals 2026, TSR/AAC, Ground Plots & LidarBC** | Scale billing (`HBS` `P`), `BCTS` per-licence bids (`FY24-25` `4.62 M m³`, `≈ 190/yr`, `C062`), Interior & Coast `2026` manuals (`iam_2026_master_b.pdf`), plots, LAZ/DEM | `OGL-BC` (`T2`; `LidarBC` `T3` pending `OPEN-DATA-4`) | **V/P/U** | Yes | `CAL, DRV, CON` (`MVC-0/1`) | IAM `!=` Coast manual (`X4 §3.10`); BCTS upset censors no-bids & `30%` single-bidder (`C062`); HBS public query unverified (`E264`). |
| **AB AVI & Dues; SK FRI/SFVI; MB Dues; ON eFRI/Charges; QC Carte/BMMB; NB/NS** | AB dues (`$8.26/m³` Jun `2026`); ON SPL lidar (`25+ pts/m²`, `2025-06-03`) & stumpage; QC `11.9 GB` GeoPackage (`2026-06-19`); NS Registry of Buyers (`2026`) | `OGL-AB/ON` (`T2`); QC **`CC BY 4.0`** (`T2`); SK **SFVI `T4Banned` until licensed** | **V/P** | Mixed | Regional `SEED/CAL/VAL` (`M3+`) | SK older `SFVI` restricted (`T4Banned`, as F.2, `R6:238`); QC French schema (`R6:242`); NS Registry of Buyers is rare full buyer census (`R6:245`). |

### E.6 Public growth, landscape, fire, and carbon models

| Model (Owner) | Scope | Access & Licence Tier | Status | Role in FrankenForestry & Gotchas |
|---|---|---|---|---|
| **FVS** (`SN, PN, WC, ORGANON OC/OP, ...`; USFS) | Individual-tree, distance-independent growth + FFE | GitHub `USDAForestService/ForestVegetationSimulator`; **US public domain (`T1`, `license.txt:3–7`, `C009`)**, third-party/`NVEL` unaudited (`P3A OPEN-GROW-13`); posture Oracle subprocess | **V** (`C009`) | Offline Linux subprocess Oracle for parity (`GATE-GROW-ORACLE-01`); truth member is the `M-FVS-SN` Rust lift (`ADR-DATA-08`), surrogate only under `KILL-GROW-LIFT`; `FVS-SN` weak on intensive loblolly; `FVS-BC/ON` unmaintained (`E256`). |
| **ORGANON & CONIFERS** (OSU / USFS PSW) | PNW Douglas-fir/mixed conifer; young-plantation competition | Free (`T3` subprocess) | **U** | PNW growth comparison; watch drift vs FVS-embedded OC/OP (`R6:252–253`). |
| **PTAEDA4** (VT FMRC) | Intensive Southern loblolly plantation model | **Proprietary (~$295, `T4Banned`)** | **B** (`E283`) | Permanently excluded; replace with FIA-calibrated `M-FVS-SN` + published equations + 3-PG. |
| **3-PG / `r3PG` & iLand** | Process-based climate stand model (`r3PG`); individual landscape (`iLand`) | **GPL (`T3` subprocess only)** | **U** | Climate-sensitivity truth-family member / comparison; never linked into Rust (`E283`). |
| **BC TIPSY 4.7, TASS & VDYP7/8** (BC Gov) | Managed (`TIPSY`, `2025-04-30`) & natural (`VDYP7`, `bcgov/nr-vdyp`) yield | Free under ministry use policy (`T3` subprocess) | **V** | BC `M3` yield oracle consistent with VRI; software redistribution restricted (`E283`, `R6:257`). |
| **Artémis-2014 / Natura-2014** (MRNF QC) | Eastern boreal/mixedwood growth (`v4.3.0`, Capsis) | Free download, no explicit OSS licence (`T3`) | **V** | Reference only (`M3+`, `R6:259`). |
| **LANDIS-II, Cell2Fire, FlamMap/BehavePlus, FSim, Prometheus/W.I.S.E./FireSTARR** | Landscape succession & fire spread/probability | `LANDIS-II`/`Cell2Fire`/`W.I.S.E.`/`FireSTARR` (`T3` subprocess until verified); `FSim` research-only; `Prometheus` **EOL** (`2026-04`) | **V/U** | Consume published `FSim/WRC` outputs (not binary); verify `Cell2Fire`/`W.I.S.E.`/`FireSTARR` licences before any `M2+` use; `"SiMBOL"` **not found** (`R6:256, 260–264`). |
| **CBM-CFS3 / `libcbm`** (NRCan) | Canadian managed-forest carbon pools | Open source (`T3` subprocess until licence pinned `[U]`) | **U** | Canadian carbon `VAL` reference (`M3`, `R6:265`). |

### E.7 Authoritative endpoint index

Every URL below is copied verbatim from `R6 §6`, `MOR_CASE` (`E249–E293`), or primary `2026-11-28` fetches (`80/89`
baseline URLs returned `200`; the `9` marked *"not re-fetched 2026-11-28 (bot-blocked or timeout)"* failed automated
check). Never fetch production inputs from unverified third-party mirrors or Google Earth Engine (`ADR-DATA-01`).

- **USFS Inventory & Science:** FIA DataMart `https://apps.fs.usda.gov/fia/datamart/datamart.html` · FIADB-API
  `https://apps.fs.usda.gov/fiadb-api/` · NRUM/TPO `https://research.fs.usda.gov/programs/nrum` · TPO fact sheets
  `https://research.fs.usda.gov/products/dataandtools/timber-products-output-tpo-one-click-factsheets` · NWOS
  `https://research.fs.usda.gov/products/dataandtools/national-woodland-owner-survey-dashboard` · Forest ownership 2017
  `https://www.fs.usda.gov/rds/archive/catalog/RDS-2020-0044` · RPA `https://research.fs.usda.gov/inventory/rpaa` ·
  TreeMap `https://data.fs.usda.gov/geodata/rastergateway/treemap` *(not re-fetched 2026-11-28: bot-blocked or
  timeout)* · TreeMap 2023 `https://www.fs.usda.gov/rds/archive/catalog/RDS-2026-0038`
  (`https://doi.org/10.2737/RDS-2026-0038`) · FPA-FOD `https://www.fs.usda.gov/rds/archive/catalog/RDS-2013-0009.6` ·
  LCMS `https://data.fs.usda.gov/geodata/rastergateway/LCMS/` · RAVG
  `https://data.fs.usda.gov/geodata/rastergateway/ravg/index.php` · FVS `https://www.fs.usda.gov/fvs/software` · FVS
  source `https://github.com/USDAForestService/ForestVegetationSimulator` · EDW Harvest
  `https://apps.fs.usda.gov/arcx/rest/services/EDW/EDW_TimberHarvest_01/MapServer` · USFS ECOMAP Ecological Subsections
  2007 (`S_USA.EcomapSubsections`, verified `200 OK` `2026-11-28`): shapefile ZIP
  `https://data.fs.usda.gov/geodata/edw/edw_resources/shp/S_USA.EcomapSubsections.zip`, metadata XML
  `https://data.fs.usda.gov/geodata/edw/edw_resources/meta/S_USA.EcomapSubsections.xml`, EDW Ecological catalog
  `https://data.fs.usda.gov/geodata/edw/datasets.php?group=Ecological`, and REST MapServer (layer `3`)
  `https://apps.fs.usda.gov/arcx/rest/services/EDW/EDW_EcomapSections_01/MapServer` · Cut & Sold
  `https://www.fs.usda.gov/managing-land/forest-management/reports` · RDA `https://www.fs.usda.gov/rds/archive/` ·
  NIDRM
  `https://fs.usda.gov/science-technology/data-tools-products/fhp-mapping-reporting/national-insect-disease-risk-and-hazard-mapping`
- **Fire, Terrain, Climate, Soils & Remote Sensing:** LANDFIRE `https://landfire.gov` · WRC
  `https://wildfirerisk.org/download/` · MTBS `https://www.mtbs.gov` · Burn Severity Portal
  `https://burnseverity.cr.usgs.gov` · 3DEP `https://www.usgs.gov/3d-elevation-program` · TIGER/Line
  `https://www.census.gov/geographies/mapping-files/time-series/geo/tiger-line-file.html` · NTAD
  `https://geodata.bts.gov/` · Annual NLCD `https://www.usgs.gov/centers/eros/science/annual-nlcd-data-access` *(not
  re-fetched 2026-11-28: bot-blocked or timeout)* · 3DHP
  `https://www.usgs.gov/3d-hydrography-program/access-3dhp-data-products` · PAD-US
  `https://www.usgs.gov/programs/gap-analysis-project/science/pad-us-data-download` · GEDI L4B v2.1
  `https://daac.ornl.gov/cgi-bin/dsviewer.pl?ds_id=2299` · NISAR
  `https://nisar-docs.asf.alaska.edu/availability-overview/` · HLS `https://hls.gsfc.nasa.gov/hls-data` · NAIP Hub
  `https://naip-usdaonline.hub.arcgis.com/` · Meta CHM
  `https://ai.meta.com/ai-for-good/datasets/canopy-height-maps/` · PRISM `https://prism.oregonstate.edu` · Daymet V4
  R1 `https://daac.ornl.gov/cgi-bin/dsviewer.pl?ds_id=2129` · US Drought Monitor
  `https://droughtmonitor.unl.edu/DmData/DataDownload.aspx` · EIA Diesel `https://www.eia.gov/petroleum/gasdiesel/` ·
  Storm Events `https://www.ncei.noaa.gov/stormevents/` · HURDAT2 `https://www.nhc.noaa.gov/data/` · FIRMS
  `https://firms.modaps.eosdis.nasa.gov` · NRCS Soils Refresh
  `https://www.nrcs.usda.gov/conservation-basics/natural-resource-concerns/soil/annual-soils-refresh` *(not re-fetched
  2026-11-28: bot-blocked or timeout)* · Soil Data Access `https://sdmdataaccess.nrcs.usda.gov`
- **US States, Markets, Trade, Carbon & Law:** East TX TTPT `https://tfsweb.tamu.edu/TimberPriceTrends/` · TFS Harvest
  Trends `https://tfsweb.tamu.edu/harvest-trends/` · TX Comptroller `https://comptroller.texas.gov/taxes/property-tax/`
  · LA Tax Commission `https://www.latax.state.la.us/` · LA LDAF
  `https://www.ldaf.la.gov/land/forestry/forestry-reports` · BLM Western OR
  `https://www.blm.gov/programs/natural-resources/forestry-and-woodlands/timber-sales/western-oregon` · ODF FERNS
  `https://gis.odf.oregon.gov/ags1/rest/services/Public/FERNSNotifications/MapServer` · BBER OR Harvest
  `https://bber.umt.edu/FIR/HarvestOR.aspx` · WA DNR FPARS GIS
  `https://dnr.wa.gov/forest-practices/providing-gis-data-forest-practices-activities-throughout-washington` (note: WA
  DNR trust-sale URL returned `404` on `2026-11-27`, `X4:11`, `[U]` in `OPEN-DATA-6`) · WA DOR
  `https://dor.wa.gov/taxes-rates/other-taxes/forest-tax/stumpage-value-determination-tables` · CAL FIRE GIS
  `https://www.fire.ca.gov/what-we-do/natural-resource-management/forest-practice/forest-practice-gis` *(not re-fetched
  2026-11-28: bot-blocked or timeout)* · CDTFA
  `https://cdtfa.ca.gov/taxes-and-fees/timber-yield-tax/harvest-value-and-statistics.htm` · MI DNR
  `https://www2.dnr.state.mi.us/ftp/forestry/tsreports/StumpagePriceReports/` · WI DNR
  `https://dnr.wisconsin.gov/topic/ForestLandowners/taxRates.html` · ME Forest Service
  `https://www.maine.gov/dacf/mfs/publications/annual_reports.html` · PA Timber Market
  `https://extension.psu.edu/forests-and-wildlife/forestry-business-and-economics/timber-market-report` · OH Timber
  Price `https://woodlandstewards.osu.edu/ohio-timber-price-report` · Census AIES `https://www.census.gov/aies` · USITC
  DataWeb `https://www.usitc.gov/applications/dataweb/faqs` *(not re-fetched 2026-11-28: bot-blocked or timeout)* · FR
  CVD AR7 API `https://www.federalregister.gov/api/v1/documents/2026-21286.json` · FR AD AR7 text
  `https://www.federalregister.gov/documents/full_text/text/2026/10/19/2026-21296.txt` · Proc. 11000
  `https://www.federalregister.gov/documents/full_text/html/2026/01/09/2026-00327.html` · EIA Biomass
  `https://www.eia.gov/biofuels/biomass/` · FRED `WPU0811` `https://fred.stlouisfed.org/series/WPU0811` *(not
  re-fetched 2026-11-28: bot-blocked or timeout)* · BLS PPI Notice
  `https://www.bls.gov/ppi/notices/2025/bls-to-discontinue-selected-ppis.htm` *(not re-fetched 2026-11-28: bot-blocked
  or timeout)* · EPA GHGRP Reconsideration
  `https://www.federalregister.gov/documents/2025/09/16/2025-17923/reconsideration-of-the-greenhouse-gas-reporting-program`
  · Roadless Proposal
  `https://www.federalregister.gov/documents/2026/08/20/2026-16965/special-areas-roadless-area-conservation` · CARB
  Offsets `https://ww2.arb.ca.gov/our-work/programs/compliance-offset-program/arb-offset-credit-issuance` · CAR v5.1
  `https://climateactionreserve.org/wp-content/uploads/2023/07/Final_Forest_Protocol_V5.1_7.14.2023.pdf` (`C098`) · Verra
  `https://verra.org/verra-registry-transition/` · FSC `https://connect.fsc.org/fsc-public-certificate-search` · DOE
  BT23 `https://bioenergykdf.ornl.gov/bt23-forestry-download` · `7 U.S.C. § 2276`
  `https://www.law.cornell.edu/uscode/text/7/2276`
- **Canada (Federal & Provincial):** NFI `https://nfi.nfis.org` · SCANFI
  `https://open.canada.ca/data/en/dataset/18e6a919-53fd-41ce-b4e2-44a9707c52dc` · CanLaD v1.1
  `https://download-telecharger.services.geo.ca/pub/nrcan_rncan/Forests_Foret/canlad_including_insect_defoliation/v1.1/_readme.txt`
  · NTEMS `https://opendata.nfis.org/mapserver/nfis-change_eng.html` *(not re-fetched 2026-11-28: bot-blocked or
  timeout)* · CanElevation `https://open.canada.ca/data/en/dataset/7069387e-9986-4297-9f55-0288e9676947` · BC VRI
  `https://www2.gov.bc.ca/gov/content/industry/forestry/managing-our-forest-resources/forest-inventory/data-management-and-access`
  · BC BEC `https://catalogue.data.gov.bc.ca/dataset/bec-map` · BC RESULTS
  `https://www2.gov.bc.ca/gov/content/industry/forestry/managing-our-forest-resources/silviculture/surveys-data-reporting`
  · BC HBS
  `https://www2.gov.bc.ca/gov/content/industry/forestry/competitive-forest-industry/timber-pricing/harvest-billing-system`
  · BCTS `https://www2.gov.bc.ca/gov/content/industry/forestry/bc-timber-sales` · BC IAM 2026
  `https://www2.gov.bc.ca/assets/gov/farming-natural-resources-and-industry/forestry/timber-pricing/interior-timber-pricing/interior-appraisal-manual/iam_2026_master_b.pdf`
  · LidarBC `https://www2.gov.bc.ca/gov/content/data/geographic-data-services/topographic-data/lidarbc` · BC Software
  `https://www2.gov.bc.ca/gov/content/industry/forestry/managing-our-forest-resources/forest-inventory/field-forms-and-software/software-download`
  · AB AVI `https://open.canada.ca/data/dataset/64b0e73a-da5f-4f7f-bca1-b656b6e86c94` · AB Dues
  `https://www.alberta.ca/timber-dues-rates-coniferous-pulpwood-and-roundwood` · ON Lidar
  `https://data.ontario.ca/dataset/forest-resources-inventory-leaf-on-lidar` · ON Charges
  `https://data.ontario.ca/dataset/crown-timber-charges-for-forestry-companies` · QC Carte
  `https://www.donneesquebec.ca/recherche/dataset/carte-ecoforestiere-avec-perturbations` · QC BMMB
  `https://bmmb.gouv.qc.ca` *(not re-fetched 2026-11-28: bot-blocked or timeout)* · Artémis
  `https://donneesquebec.ca/recherche/showcase/simulateur-de-croissance-forestiere-artemis-2014` · NB Royalties
  `https://www.gnb.ca/en/topic/environment-resources/forestry-conservation/forest-products/timber-royalty-rates-25-26.html`
  · NS Inventory `https://novascotia.ca/natr/forestry/gis/forest-inventory.asp` · NS Buyers 2026
  `https://novascotia.ca/natr/forestry/registry/docs/registry-of-buyers-annual-report-2026.pdf`

---

## Appendix F · Licensing and confidentiality register

### F.1 Software, crate, model, and standard licence register

Primary inspection of sibling repository `Cargo.toml` and `LICENSE` headers (`2026-11-27`, `C094`) establishes that
consumed Franken-suite repositories carry the `MIT License (with OpenAI/Anthropic Rider)` (`asupersync/LICENSE:12–62`,
byte-identical across the suite; `Copyright (c) 2026 Jeffrey Emanuel`). Distribution posture is governed by
`OPEN-SUB-RIDER` (`D-14`, `P5A §30.7`): **default = ship under the suite's licence with `LICENSE:12–62` unmodified;
distribution only to targets on the owner-signed `registries/distribution_targets.toml` allowlist (empty until the
owner decides); `fforest doctor` reports status and never blocks `M0` exit.**

| Component / Group | Version / Pin | Verified Licence (`FACT` unless `[U]`) | Posture & Boundary Rule | Open / Anchor |
|---|---|---|---|---|
| `asupersync` (`FF-AS-00`), `franken-{kernel,evidence,decision}` (`FF-FK-00`) | `=0.7.0` (`slim-runtime-profile`) | `LicenseRef-MIT-OpenAI-Anthropic-Rider` (`asupersync/Cargo.toml:26`, `LICENSE:12–62`, `C094`) | `asupersync` in `fforest-runtime` only (`≈ 40` transitive crates recorded, `C091`); `franken-{kernel,evidence,decision}` are Pattern-only for design (present transitively via `asupersync`, never named by forestry crates, `P5A ADR-SUB-08`). | `D-14`, `C091`, `OPEN-SUB-RIDER` |
| `frankensqlite` (`fsqlite`) | `=0.5.1` | `license-file = "LICENSE"` (`frankensqlite/Cargo.toml:36–41`, non-SPDX rider, `C094`) | Confined to `ingest/` closure via `fsqlite::blocking` until `GATE-INT-FSQL-01`. | `C004`, `OPEN-SUB-RIDER` |
| `frankenscipy` (`fsci-*`) | `=0.5.1` | Root `LICENSE:12–62` carries rider (published `Cargo.toml:29` / `fsci-opt` says `"MIT"`, `C094`) | Record licence evidence from `LICENSE` text, never SPDX alone (`G-RIDER`); report metadata mismatch (`UA-FSCI-3`). | `C094`, `UA-FSCI-3` |
| `frankensim` (worker + lifts + `matdb/seed-v1`) | `P5A FF-SIM-00` (pinned at WP-00; read `f2cc89fb85`) | `license-file = "LICENSE"` (`MIT + OpenAI/Anthropic Rider`, `frankensim/Cargo.toml:191`, `C094`) | File-level lifts with provenance header (`registries/lifts.toml`); worker in separate nightly workspace; `seed-v1` Data-consumed. | `P5A §32`, `OPEN-SUB-RIDER` |
| `franken_networkx`, `fastmcp_rust`, `franken_accounting` | `=0.4.1` / `=0.14.0` / subprocess (`M4`) | `license-file = "LICENSE"` (`MIT + OpenAI/Anthropic Rider`, `LICENSE:12–62`) | `fnx-algorithms` in main (`ADJ X3 #8`); `fastmcp_rust` in separate `mcp` closure (`C091`); `fa` subprocess only (`§25`/`§34`); optional `frankentui` read-only console (`P4 §29.9`, not in M0–M1 lock). | `C091`, `ADJ X3 #8` |
| Third-party Rust allowlist (`tiff`, Ed25519, `deny.toml`) | Exact pins (`deny.toml` `multiple-versions = "deny"`) | Standard OSI licences (`MIT`/`Apache-2.0`) verified at admission | `tiff` in `ingest/` only pending `OPEN-GEO-TIFF` (default: own minimal COG reader); Ed25519 allowlist row for `fforest-authd` (`OPEN-AUTH-1`, `ADJ X2`). | `OPEN-AUTH-1`, `P5A §30.6` |
| **FVS** (`USDAForestService/ForestVegetationSimulator`) | Tag `2027.1.1` / `5315d09e` (`C009`) | **US public domain (`T1`, `license.txt:3–7`)**; third-party carve-out (`:14–20`, `C009`) | Offline Linux subprocess Oracle only; never linked (`ADR-DATA-08`); lifted `M-FVS-SN` equations carry provenance headers (`§14`). | `C009–C010`, `P3A OPEN-GROW-13` |
| **GPL models** (`r3PG`, `iLand`, `rFIA`, `FIESTA`) | Pinned CRAN/GitHub tag | GPL-2 / GPL-3 (`E283`, `R6:53, 255, 261`) | `T3` subprocess/IPC isolation only; zero Rust linking; SBOM entry mandatory (`FFOREST-REF-264`). | `E283`, `R6 §4 #12` |
| **BC TIPSY 4.7 / Artémis-2014 / HiGHS** | `v4.7` / `v4.3.0` / test oracle | TIPSY ministry use policy (`E283`); Artémis unconfirmed OSS (`R6:259`); **HiGHS MIT** (`LICENSE.txt` verified `2026-11-28`) | TIPSY & Artémis `T3` subprocess (no software redistribution); HiGHS external test-only Oracle (`ADJ X3 #1`, never linked). | `ADJ X3 #1`, `E283` |
| **PTAEDA4 & FSim executable** | Commercial / USFS research | Proprietary (`~$295`, `E283`); `FSim` research-only (`R6:262`) | PTAEDA4 `T4Banned`; FSim binary never ingested (consume published WRC outputs under `CC BY 4.0`). | `E283`, `R6:262` |
| **CAR Protocol v5.1 & industry standards (`NDS/AWPA/APA/TAPPI`)** | CAR `v5.1` (`2023-07-20`, SHA-256 `a852c03d…`, `C098`); WA Ch. 173-446 WAC (`2026-06-16`) | Copyrighted protocol/standards documents (`E282`, `C098`, `OPEN-CARD-STD`) | Pin CAR `v5.1` by URL + SHA-256 (`T3` equations/facts only, no PDF redistribution); `NDS/AWPA/APA/TAPPI` excluded until `OPEN-CARD-STD`. | `C098`, `OPEN-CARD-STD` |

### F.2 Data licence tier matrix and NOTICE requirements

Every dataset in Appendix E maps to one `LicenseTier` per `source_id` enforced by `G-DATA-LIC` and `GATE-DATA-01`.
Never infer public domain from a `.gov` hostname (`E279`). Every ingest snapshots `terms_url` and `terms_sha256`
(`R6 §4 #15`).

| Tier | Representative Datasets | Redistribution & Export Rule | Mandatory `FMT-NOTICE-1` / Isolation Control |
|---|---|---|---|
| **`T1PublicDomain`** | US federal works (`17 U.S.C. § 105`) & `CC0`: FIADB, EVALIDator, TPO, NWOS, RPA, TreeMap 2023 (`RDS-2026-0038`), ECOMAP 2007, LANDFIRE LF 2025, LCMS v2025-11, MTBS, RAVG, IDS, 3DEP, TIGER/Line, Annual NLCD 1.1, 3DHP, PAD-US (federal rows), GEDI, ICESat-2, NISAR, HLS, NAIP, Storm Events, HURDAT2, Daymet, FIRMS, EIA diesel, SSURGO, EPA FRS/ECHO/GHGRP, Census/BLS/EIA/USITC/FR, DOE BT23 (`CC0` subsets), CARB tables, `FVS` core code (`C009`). | Redistributable verbatim subject to `ConfidentialityAxis` guards (e.g., no FIA de-fuzzing, no TPO mill inversion). Citation string preserved where requested (`TreeMap 2023`, `RDA`). | Record `source_id`, `vintage_tag`, `content_sha256`, `terms_sha256`; still checked by `G-DATA-CONF`. |
| **`T2OpenAttribution`** | `CC BY 4.0`: **NIDRM 2012**, **Wildfire Risk to Communities burn probability**, **Hansen GFC v1.13**, **Meta/WRI 1 m CHM**, **Québec** (`carte écoforestière`), H.J. Andrews LTER. `OGL-Canada 2.0`: NFI, SCANFI v2, NTEMS, CanLaD v1.1, NBAC/NFDB, CanElevation. `OGL-BC/AB/ON`: BC VRI/BEC/RESULTS/Cutblocks/FTEN/Appraisal Manuals/ground plots, AB AVI/dues, ON eFRI/lidar/charges. `StatCan Open`: `16-10-0017`. `Copernicus`: Sentinel-1/2. *(PRISM moved to `T3` pending raw-redistribution terms snapshot.)* | Redistributable **only** with machine-generated `FMT-NOTICE-1` bundle containing verbatim attribution, licence link, and change indication across the full `LicenceSet`. Excludes personal info, third-party rights, official crests/logos, and implied endorsement (`E279`). | Export refused (`FFOREST-REF-253`, exit 7) if `notice_bundle_sha256` missing or stale. Copernicus derivatives MUST emit `"contains modified Copernicus Sentinel data [year]"`. `LidarBC`/`SIBEC` stay blocked from `T2` export until `OPEN-DATA-4`. |
| **`T3IsolatedOrFactsOnly`** | State stumpage/auction/tax PDFs (`TTPT`, `TFS Harvest Trends`, `LDAF`, `TX/LA` tax values, `WA DNR` sales/DOR, `BCTS` PDFs, `ID IDL`, `PA/OH/MI/WI/ME`); `PRISM`, `gridMET`, `SILVIS WUI`, `US Drought Monitor`, `FPA-FOD`, `Forest ownership 2017`, `NTAD` pending verified `terms_sha256`; `SEC EDGAR` / `SEDAR+`; copyrighted registry PDFs (`CAR`, `ACR`, `Verra`, `FSC`/`SFI`); statewide parcel geometry (PII stripped); `Treesearch`/FPL review facts; `FVS`, `r3PG`, `iLand`, `TIPSY` subprocess runs; `M0–M2` external GIS oracle lane. | Never redistribute raw `T3` PDFs, unverified raw grids, bulk registry exports, or linked copyleft code (`FFOREST-REF-264`). Export derived numeric `Claim`s, citations, and anonymized analog parameters only (`max_verbatim_bytes` capped). | `SubprocessOnly`, `FactsOnlyNoRawExport`, or `OracleLaneTransferred` enforced in `DataSourceRecord`; EDGAR throttled `<= 10 req/s` with declared User-Agent (`E265`). |
| **`T4Banned`** | **Timber Mart-South**; **MS State & UADA** extension reports (republished TMS, `E281`); **Forest2Market**; **Random Lengths / FEA**; **Forisk**; **Fastmarkets RISI**; **NCREIF**; **Regrid / LightBox**; **Hardwood Market Report**; **Argus**; **CME** delayed/historical quotes (`E281`); **PTAEDA4** (`E283`); **OpenStreetMap ODbL** inside published road databases (`E280`); **Google Earth Engine** production/commercial exports (`E280`); **Saskatchewan SFVI** (restricted, `R6:238`). | **Zero ingest, zero calibration/fitting, zero redistribution.** Human-read sanity bounds only outside repository and code. | Hard-refused at constructor (`FFOREST-REF-251`, exit 7); planted negative controls in `GATE-DATA-01`. |

### F.3 Confidentiality product lattice and statutory/commercial walls

Information classification, use restrictions, and release authorization are **three separate axes** (`ADJ X5 #5`,
`§28.11`). Confidentiality forms a monotone join-semilattice (`INV-DATA-1`, mining `INV-007` analogue) extending
mining §31.1, §23, and §28.11:

```text
Label = (
  tier         ∈ { Public < Internal < Venture < Mnpi },
  tenants      ⊆ TenantId,
  funds        ⊆ FundId,
  walls        ⊆ WallId,                              // MNPI ethical walls
  ndas         ⊆ (DealId, Purpose, RetentionDeadline),
  licences     ⊆ LicenseTier,                         // LicenceSet union; T4 refused
  ocap         ⊆ (NationId, AgreementToken?, PossessionMode),
  basket_sides ⊆ (BasketId, Buy | Sell),              // Cross-tenant antitrust wall
  statutory    ⊆ { FiaTpoProtected, ParcelPiiStripped, RealEntityAnalog }
)
```

Join is componentwise; a read is permitted iff `label <= session_clearance`, and every read emits an append-only
`AccessEvent` forming an insider-list-ready log (`G-MNPI`, `§28.11`). Per `ADJ X5 #5`, **cached query results,
index entries, and refusal metadata** are strictly subject to the same wall check and covered by `GATE-LEAK-01` (zero
global index over embargoed data; differential leak test asserts byte-identical public outputs with and without
embargoed rows in the store).

| Confidentiality Domain | Legal / Policy Basis | Concrete Prohibition & Technical Guard | Export / Retention Rule |
|---|---|---|---|
| **FIA Plot Locations, TPO Mill Rows & NWOS Microdata** | **`7 U.S.C. § 2276`** (`FACT`, `E293`: bars disclosure except statistical/aggregate form; immune from legal process; penalty up to `$10,000` or `1 yr`) + `16 U.S.C. § 1642(e)` (`[U]`, `E294`, `OPEN-DATA-5`). | `G-DATA-CONF` (`FFOREST-REF-252`, exit 7): bans "FIA plot finder" joins matching perturbed `0.5–1 mi` FIA coordinates (`~20%` private swapped) to 3DEP/NAIP/parcels (`E253`, `E278`), and bans mill-level TPO inversion (`E261`). | Keep `PLT_CN`-to-TreeMap joins internal to `ingest/`; publish only aggregate distributions or anonymized synthetic stands. |
| **Parcel Owner PII & County Commercial Limits** | State privacy & county parcel terms (`E282`, `R6 §4 #11`). | `ImportQuarantineRegion` strips owner names and mailing addresses pre-staging; residual PII token triggers `FFOREST-REF-265` (exit 7). | Retain parcel geometry, acreage, and synthetic owner class only; verify county commercial terms in `terms_sha256`. |
| **Indigenous Data Sovereignty (OCAP & US Tribal)** | First Nations OCAP principles (Ownership, Control, Access, Possession) & US tribal exclusions (`E284`, `§23.3`). | `G-SOV-1` (`P3C FFOREST-REF-410`, exit 7): sovereign axis never declassifies; joins/renders/training refuse without Nation-issued `AgreementToken`. `G-SOV-2`: never attribute synthetic harvests, tenures, or consultations to real Nations (`FFOREST-REF-266`, exit 7). | Support **`PossessionMode::ReferenceOnly`** (hash + external locator, zero copy into CAS) by default (`§23.3`). |
| **Real-Entity Non-Attribution** | Defamation/misrepresentation hygiene (`E284`, `R6 §4 #14`). | `G-DATA-CONF` (`FFOREST-REF-266`, exit 7): worlds seeded from Weyerhaeuser, Rayonier, or public-mill disclosures carry `RealEntityAnalog` (`Analog-SabinePine-01`, `Analog-SouthREIT-A`). | Every synthetic artifact emits `synthetic: true` and provenance note disclaiming real-company identity. |
| **Commercial MNPI, Multi-Tenant Antitrust & NDA Data Rooms (`MVC-2`)** | Securities law, TIMO fiduciary duties, antitrust (`§28.11`, `OPEN-AUTH-6`, mining §31.1). | `G-MNPI` (session wall + `AccessEvent`), `G-PUBAUTH` (sessions holding private clearance within look-back barred from authoring public-lane forecasts), `G-BASKET` (no session holds buy & sell mandates in one wood basket across tenants; cross-tenant aggregates require `k`-threshold + lag, `OPEN-AUTH-6`), `G-COI-ALLOC` / `G-COI-RPT`. | `FFOREST-REF-301..303` walls, `319` use restriction, `320` public-lane authorship (`G-PUBAUTH`) (exit 7); NDA deal data tombstoned at retention deadline/deal termination (`§28.11`); `MVC-2` private metrology lives strictly in a walled tenant overlay, never in the public repository. |
| **Sealed-Truth Gym Worlds & Scorer Secrets** | Anti-gaming integrity (`INV-P1`, `C015`). | Separate OS user `fforest-sealer`; zero readable truth/seed/held-out selection paths under the agent account. | Enforced by `GATE-SEAL-01`, `P4 FFOREST-REF-601` (truth access outside sealer) and `618` (separation absent) (exit 7); Sim/Shadow/Replay receipts never satisfy Real release guards (`INV-P3`). |

### F.4 Compliance verification matrix

| Hazard Class | Guard(s) | Refusal & Exit | Automated Gate / Test | Planted Negative Control |
|---|---|---|---|---|
| `T4` paid-data / TMS / OSM / GEE ingest | `G-DATA-LIC` | `FFOREST-REF-251` (exit 7) | `GATE-DATA-01` (M0, every PR) | Seeded MS State TMS row, OSM ODbL road, and GEE export URL must fail CI. |
| Missing `T2` attribution or `terms_sha256` | `G-DATA-LIC` | `FFOREST-REF-253` (exit 7) | `GATE-DATA-01` (M0) | WRC (`CC BY 4.0`) or `OGL-BC` export without `FMT-NOTICE-1` fails CI. |
| `T3` copyleft link or raw PDF export | `G-DATA-LIC` | `FFOREST-REF-264` (exit 7) | `GATE-DATA-01` + `xtask deny` | GPL crate in `Cargo.toml` or raw CAR PDF in export bundle fails CI. |
| FIA de-fuzzing join, parcel PII, or real-entity label | `G-DATA-CONF` | `FFOREST-REF-252`, `265`, `266` (exit 7) | `GATE-DATA-01` (M0) | Planted `PLT_CN`-to-3DEP join, parcel owner-name token, and real-company/Nation label fail CI. |
| Absence coerced to `0` or prior as `Measured` | `G-DATA-ABS`, `G-DATA-OBS` | `FFOREST-REF-254..256` (exit 3) | `GATE-DATA-01`, `GATE-DATA-03` | Unflown 2025 IDS cell set to `0` or TreeMap pixel tagged `Measured` fails CI. |
| Silent stand-in, hash tampering, or synthetic in real gate | `G-DATA-SYNTH`, `INV-DATA-6` | `FFOREST-REF-267`, `259`, `P2 218` (exit 8) | `GATE-DATA-01`, `GATE-DATA-02` | Deleted mirror file (`267`), `1`-byte flip (`P2 218`), or `synthetic: true` (`259`) fails CI. |
| Cross-domain laundering or underpowered skill claim | `G-DATA-VINT`, `P2 G-FCST-3` | `FFOREST-REF-262`, `P2 226` (exit 3) | `GATE-DATA-04` (M2), `P2 GATE-FCST-03` | Pooling WA DNR bids into Southern `TTPT` score (`262`) or claiming skill below `n_req` (`P2 226`) fails CI. |
| MNPI / tenant / OCAP / cache / refusal leak | `G-MNPI`, `G-BASKET`, `G-SOV-1` | `FFOREST-REF-301..303`, `319`, `320`, `P3C 410` (exit 7) | `GATE-LEAK-01` (M2, `ADJ X5 #5`) | Differential Sim run with/without embargoed + sovereign rows asserts byte-identical public outputs, caches, and refusal metadata. |
| Sibling `MIT + OpenAI/Anthropic Rider` | `G-RIDER` (`xtask check-licences`) | `FFOREST-REF-269` (exit 7) | `GATE-SUB-01` + release pipeline | Release missing `LICENSE:12–62` or naming a target off `distribution_targets.toml` fails CI. |

