<!-- R4 extract 'PartV' from plan.md (sha256 fb9675ed644ce7cb); 1691 lines. The §42 bead table is not included: read planning/beads/beads.tsv. -->

# PART V — SUBSTRATE, SUITE, FRANKENSIM AND DATA

## 30. Substrate postures, closures, pins and the one `Cx`

### 30.1 What it owns and decisions served

This section owns how each sibling and third-party dependency enters: posture, closure (Cargo graph), pin, licence
ruling and the route to the one asupersync runtime. It answers whether a line may enter a `Cargo.toml`, which build
makes an artifact and whether a sibling release forces work, guarding losses 4 (a rewrite forced by an unconverged
sibling) and 6 (duplicated suite capability).

| Base fact (FACT; siblings read 2026-11-27/28) | Anchor |
|---|---|
| asupersync v0.7.0 (`d6364ac476b`); historical read `9c64d5d89` is 197 commits past this tag (DERIVATION, `p5_r3_sibling_audit.py`) | `Cargo.toml:24`; E101 |
| Pinned lockfiles: asupersync v0.7.0 and fsci v0.5.1 resolve 0.7.0; fsqlite v0.5.1, fnx v0.4.1, MCP v0.14.0 and FrankenSim `f2cc89fb85` resolve 0.6.2; FA `b91345bc` resolves git 0.5.0 | pin-specific `Cargo.lock`; §30.6 |
| fsqlite v0.5.1 requests ^0.6.2; a 0.7.0 patch cannot satisfy it. `2fd94f0f7` and `9433883bb` request 0.7.0; public Cx-bearing APIs still need review | `Cargo.toml` at each ref; C004 |
| MCP v0.14.0 requests =0.6.2 on nightly-2026-08-25 | manifest and toolchain file |
| FrankenSim `f2cc89fb85` uses nightly-2026-07-06 with relative asupersync/frankensqlite paths; worker remains candidate until exact export triple qualifies | `Cargo.toml:195–201`, `crates/fs-ledger/Cargo.toml:19`, `Cargo.lock`, `rust-toolchain.toml:15` |
| fsci v0.5.1 declares a runtime edge in fsci-conformance and portable_simd in fsci-linalg. Feature-resolved effects in forestry are admission checks. | `crates/fsci-conformance/Cargo.toml:43`; `crates/fsci-linalg/src/lib.rs:1` |
| FA `b91345bc` pins asupersync at git `78b64636` (0.5.0) | `Cargo.lock:122–124` |

### 30.2 Verdicts on method

Inherited verdicts (H-B1-A…D, H-B7-E; X2, X5) are in Appendix A.2: H-B1-C is ADR-SUB-01; the rest are §30.3
*Rejected* lines.

### 30.3 Decisions

- **ADR-SUB-01 — Six postures, per dependency and closure (§30.4; H-B1-C).** Why: the suite resolves asupersync 0.7.0,
  0.6.2 and 0.5.0 on three toolchains, so the checkable unit is a closure with one runtime id. *Rejected:* mining's
  one graph, 0.6.2 patched to git `a5d23e8` (H-B1-A; C003, C004; its lock, lifts and `deny.toml` stay Pattern).
- **ADR-SUB-02 — Main: `nightly-2026-08-31`, one asupersync `=0.7.0`, owned by `fforest-runtime` (INV-P7).** Why:
  fsci needs `portable_simd`; fsci v0.5.1 resolves 0.7.0 and fsqlite's post-0.5.1 revisions request it. 0.7.0 removed
  no public item, but nine types lost `UnwindSafe` (`CHANGELOG.md:121–138`), so `fforest-runtime` holds no
  asupersync value in `catch_unwind`. *Rejected:* 0.6.2 plus `[patch]` (C004); stable (no
  `portable_simd`); a second id in main (splits replay digests).
- **ADR-SUB-03 — Ingest is a separate closure by default.** Why: fsqlite in main would be a second id (C004); one
  workspace, metered by KILL-SUB-CLOSURES, keeps the FIADB SQLite and GeoPackage readers. *Rejected:* an fsqlite git
  rev in main now (X2 E-03: untagged, `Cx` in APIs; GATE-INT-FSQL-01 decides); external geo crates (H-B1-D;
  GIS tools are Oracles); Oracle conversion of every SQLite source (KILL-SUB-FSQL's fallback: `Transferred` rows).
- **ADR-SUB-04 — FrankenSim physics runs in a `worker-fsim` workspace on `nightly-2026-07-06`.** Why: every physics
  carrier reaches `fs-exec`, asupersync and nightly `fs-qty` (X-B1-6), and its outputs are offline-fitted surfaces
  (D7, E134), so the boundary costs O(10²) runs per pin (WS-KILN: 330), never an inner-loop call. *Rejected:*
  FrankenSim in main or as its domain (H-B1-B; C001); a FrankenSim `--json` CLI (none verified [U]); linking its
  physics crates only (they reach `fs-qty`).
- **ADR-SUB-05 — The MCP sidecar has its own closure.** Why: fastmcp 0.14.0 pins `=0.6.2` on a third nightly, and
  MCP only projects the CLI (§29; ADJ X5), so the sidecar calls the pinned `fforest` binary (570).
  *Rejected:* an in-process server (H-B7-E: a second id, an authority path in the agent surface); waiting for
  fastmcp on 0.7.x (UA-FMCP-1).
- **ADR-SUB-06 — franken_accounting only by subprocess `fa … --json` (P3C ADR-ACCT-01; pin in §34).** Why: FA links
  a third asupersync (0.5.0) and was RED at its last verified tip (E078); a process boundary removes the runtime-id
  coupling, and pinned binary and exit-table digests (§34.2) make its behaviour a recorded contract.
  *Rejected:* linking FA crates (ADR-ACCT-01, P3C §25.3; 563); a ledger inside forestry (KILL-FA-BRIDGE); `fad`
  before M4 (OPEN-FA-1).
- **ADR-SUB-07 — Pin policy P-1…P-9 (§30.6).** Why: mining's pins moved twice in one day (E053 vs P00-OBS-1); exact
  pins, recorded transitive effects and a drift record make each sibling move a row before it breaks a build.
  *Rejected:* caret ranges (`cargo update` moves replay digests); git revs without tag or fallback (strand recovery);
  reading sibling working trees (mutable).
- **ADR-SUB-08 — franken-kernel, -evidence and -decision are Pattern at M0–M1.** Why: beside `fforest-claim` and
  `fforest-ledger` their schemas make two ledgers with disagreeing ids (ADJ X2); they are in main anyway via
  asupersync, so the rule is "named by no forestry crate" (INV-CX-4); `franken-decision` may enter at M2 for a use
  persisting none of its types (OPEN-SUB-FK). *Rejected:* them as the ledger (competing authorities); lifting them
  (they name `franken_kernel::Cx`).
- **ADR-SUB-09 — The licence rider is an owner decision due at M0 (OPEN-SUB-RIDER), with a safe default (§30.7);
  M0 exits without it.** Why: the rider's "use" covers evaluation harnesses and automated pipelines
  (`LICENSE:34–39`); its application is a legal reading the plan does not make, so the default is the most
  conservative, and nothing distributes before a release. *Rejected:* blocking M0 on the ruling (no release needs it);
  SPDX-only checks (frankenscipy says "MIT" over a rider `LICENSE`); admitting rider crates by name only (contents
  drift).
- **ADR-SUB-10 — Kernels never see a `Cx`; they take `KernelCtl` (§30.8; INV-P5).** Why: determinism comes from
  keyed streams and fixed-order reductions, which need no runtime; the suite has five `Cx` types (X-B1-5), and
  naming one writes a release into every kernel signature. *Rejected:* `&Cx` in kernels (mining's S3(a) class,
  E032); a task per stand-year (33–80 s of spawn per FS-1 run, INV-CX-3); a forestry runtime (loss 6).

### 30.4 The six postures

| Posture | Meaning | Coupling | Admission |
|---|---|---|---|
| **Consume** | crates.io crate in one closure's graph | exact `=x.y.z` | stack-lock row; `admitted` only with its `Cargo.lock` line (E067) |
| **Lift** | file copy from the origin repository | provenance header, `lifts.toml` row, golden | GATE-LIFT-01 at the origin pin |
| **Data** | FrankenSim matdb bundles (TSV) at a pinned commit | git blob ids in a pin manifest | GATE-CARD-01a; landed bundles only (§32.5) |
| **Worker** | own process and build: our `worker-fsim` or `mcp` workspace, or a sibling binary (`fa`) | artifacts or JSON over a pipe | GATE-WORKER-01, GATE-FA-01 |
| **Oracle** | dev, lab and ingest tool (FF-ORA rows) | hashed outputs, `Transferred` | version + binary digest; never linked; fixtures never regenerated from our output (E042) |
| **Pattern** | design copied, no code | none | cited in the consuming CONTRACT.md |

### 30.5 Closures

| Closure | Workspace | Toolchain | asupersync | Members | Consumes | Exit condition |
|---|---|---|---|---|---|---|
| **main** | `/` | nightly-2026-08-31 | one, `=0.7.0`, `fforest-runtime` only | every `fforest-*` not below | fsci-* `=0.5.1`; fnx-algorithms `=0.4.1` (M2) | permanent |
| **ingest** | `ingest/` | nightly-2026-08-31 | one, fsqlite's (0.6.2 today), never named | `fforest-geo`, `fforest-ingest` | fsqlite `=0.5.1` via `fsqlite::blocking` | GATE-INT-FSQL-01 |
| **worker-fsim** | `worker-fsim/` | nightly-2026-07-06 | FrankenSim's (path, 0.6.2 at the read) | `fforest-fsim-worker` (M2) | `git archive` exports of frankensim, asupersync, frankensqlite at FF-SIM-00 revs, in `vendor/` | GATE-FSIM-01 |
| **mcp** | `mcp/` | nightly-2026-08-25 | one, `=0.6.2` | `fforest-mcp` (M2) | fastmcp-rust `=0.14.0` | UA-FMCP-1; out of process |
| **FA** | none | FA's | none in any forestry graph | `fforest-fa-bridge` (M4) calls `fa` | FA binary at FF-FA-00 (§34.2) | none; linking needs a new ADR |

- **Layout.** The root `Cargo.toml` has `[workspace] exclude = ["ingest", "worker-fsim", "mcp"]`; each has its own
  `Cargo.lock` and `rust-toolchain.toml`.
- **Never in main:** any FrankenSim, fsqlite, fastmcp or FA crate, external geo crates (UA-SUITE-2), PROJ/GDAL/PDAL
  FFI. **Never named:** `franken_kernel::Cx`, `fs_exec::Cx`, `fsqlite_types::cx::Cx`, `franken_evidence`,
  `franken_decision` (INV-CX-4).
- **Cross-workspace path dependencies** reach only the asupersync-free S0/K crates `fforest-core`, `fforest-claim`
  and `fforest-landbase` (§31.5), never `fforest-ledger` or `fforest-runtime`.
- **INV-SUB-1.** Only these cross a closure boundary, each in a frozen format with a golden-tested reader:

| Crossing | Direction | Format | Owner |
|---|---|---|---|
| sealed Landbase | ingest → main | FMT-LB-1 | P3A §13 |
| corpus bundle (manifest, records, quarantine, tables) | ingest → main | FMT-CORPUS-1 with FMT-DATASRC-1 | P5B §33 |
| analog mill universe | ingest → main | FMT-MILLU-1 | §33.8 |
| resolver snapshots, with mirror and publication evidence | ingest → main | FMT-SNAP-1 | P2 §12, §33.7 |
| worker reduced surfaces | worker-fsim → main | FMT-SURF-1 | §32.8 |
| FA intent, plan and reply JSON | main ↔ `fa` process | FMT-FAINTENT-1; FA's CLI JSON at FF-FA-00 | P3C §25 |
| CLI envelope | mcp ↔ main | FMT-ENV-1 | P2 §11.4 |

Exchange files are FMT-CAS-1. Producers stage by format and root digest. Under the mirror principal (330 if
unauthorized), open regular staged files no-follow inside that root; verify exact CAS and payload digests (218),
format is listed (522), and pinned transitive ancestry, terms and caller authority (518/251/253/264).
Validate the actual bytes with the format reader; atomically install the same bytes under content identity.
Existing identical bytes return the receipt. Refusal leaves exchange unchanged. Main rechecks digests on
open. Pipe exchanges retain exact bytes in CAS. Converging runtime ids does not authorize collapsing processes.

### 30.6 Stack lock, allowlist and pin policy

`franken-stack.lock` (FMT-STACK-1, mining's format, E054) has one row per foundation, `candidate` until its
`Cargo.lock` line or binary digest is recorded (`admitted`; DESIGN):

| Row | Repo | Posture | Closure | Pin | Confined to | Admitted |
|---|---|---|---|---|---|---|
| FF-AS-00 | asupersync | Consume | main | `=0.7.0`, defaults off, `slim-runtime-profile`; prove forbidden features absent after unification | `fforest-runtime` | M0 WP-00 |
| FF-SCI-00 | frankenscipy | Consume | main, ingest | exact crate-specific package versions from the cited v0.5.1 release, subject to P-7 | named modules | first use |
| FF-NX-00 | franken_networkx | Consume | main | fnx-algorithms `=0.4.1`; fnx-runtime's `asupersync-integration` off (asupersync `<0.7`, `fnx-runtime/Cargo.toml:19`) | `fforest-market::woodflow`; `::market` MinCostWelfare (M2) | M2 |
| FF-FK-00 | franken-kernel/-evidence/-decision | Pattern (via FF-AS-00) | main | `=0.7.0`, asupersync's | named by no forestry crate | OPEN-SUB-FK |
| FF-SQL-00 | frankensqlite | Consume | ingest | `=0.5.1` | `fforest-ingest::{gpkg,sources}` | M0 |
| FF-SIM-00 | frankensim | Lift + Data + Worker | main, worker-fsim | one rev for lifts, CardPin and worker (read `f2cc89fb85`), plus exported asupersync and frankensqlite revs [U: a triple that builds `--locked`] | §31.7 targets; `cards`; worker | M0 / M2 |
| FF-MCP-00 | fastmcp_rust | Consume | mcp | `=0.14.0` | `fforest-mcp` | M2 |
| FF-FA-00 | FA | Worker (binary) | FA | git rev + binary digest + exit-table digest (§34.2; read `b91345bc`) | `fforest-fa-bridge` | M4 |
| FF-ORA-* | GDAL/PROJ/PDAL [U], FVS by tag (`2027.1.1`, C009), HiGHS, sqlite3 [U], `curl`, `bsdtar`, `pdftotext` | Oracle | none | version + binary digest | fixtures; ingest runners | per fixture |
| FF-PAT-* | mining lock, lifts, deny and region model | Pattern | none | named git revision | CONTRACT.md | — |

Third-party allowlists and licence rows are closure-specific. Main permits FF-AS-00 dependencies from its
admission lock and explicit §30.6 suite rows; serde/serde_json support envelopes and registries. HumanRoot's
signature suite is P4 OPEN-AUTH-1, tiff admission is P3A OPEN-GEO-TIFF. These tools serve ingest without ledger:

| Need (M0 consumer) | Posture | Home | Known answer |
|---|---|---|---|
| TOML registries | UTF-8 single-line basic/literal strings, dotted bare keys, tables, arrays of tables and arrays, decimal integers/finite floats and booleans; ISO dates quoted. Parse `#` outside strings as comments; reject duplicate keys/tables and array-table collisions. Inline tables, multiline strings, dates and infinities → 527. | `fforest-core::registry` | `registry_minimal.toml` and separate malformed fixtures; parse/re-encode preserves values |
| SHA-256 for external bytes (P2 ADR-LEDGER-02) | own code, not an edit of L-01 | `fforest-core::sha256` | FIPS 180-4 vectors; 10⁴ inputs vs Oracle `shasum` |
| HTTP(S) fetch | Oracle `curl`; argv, headers, body digest in the `MirrorReceipt` (P5B §33.4) | `fforest-ingest::mirror` | planted 404 → P5B FFOREST-REF-268, recorded |
| zip archives | Oracle `bsdtar`; member list and digests recorded | `fforest-ingest::mirror` | member digests equal the publisher's |
| CSV | own RFC 4180 reader | `fforest-ingest::dialects` | quarantine round trip, `rows_dropped == 0` |
| PDF text (TTPT, LDAF, BCTS) | Oracle `pdftotext -layout`, untrusted | `fforest-ingest::quarantine` | one pinned issue per source parses |
| wall clock for receipts | the one ingest module allowed `SystemTime::now` | `fforest-ingest::clock` | `check-caps --closure ingest` lists only it |

A tool off its FF-ORA row is refused (526 OracleToolUnpinned); tool outputs enter quarantine as `Transferred`.

Pin policy (DESIGN; B1 §6.2):

- **P-1.** Suite dependencies are exact crates.io pins; a git rev needs a stack-lock row with its tag (or
  "untagged") and a fallback; suite path dependencies exist only in `worker-fsim`, into its `git archive` exports.
  No build reads a sibling's working tree.
- **P-2.** Main has one asupersync id; ingest, worker and MCP have at most one. Scan every target's unified features
  and resolved graph. `deny.toml` denies duplicates unless an exact justified pair is recorded.
- **P-3.** `asupersync =0.7.0`, defaults off, every feature named; nightly-only `nightly-outcome-try` (a default,
  `Cargo.toml:143`) stays off. A re-pin records the CHANGELOG breaking list (e.g. `CHANGELOG.md:641–650`); a fix
  only at HEAD waits for a tag (UA-ASUP-4).
- **P-4.** No persisted format holds an asupersync, FrankenSim, fsqlite, fastmcp or FA type; durable formats live
  in S0/K crates (§31.5), never depending on a runtime version (E031; else 520 SiblingTypeInFormat).
- **P-5.** Forestry crates contain zero `#![feature]` (`xtask check-features`; 517 FeatureGateInForestry); when the
  suite leaves nightly, main changes one line.
- **P-6.** Quarterly `xtask substrate-probe` reads git objects and refs. Select the highest release tag for
  the row's declared series; compare pin, tag and captured tip: lock ids, toolchain, licence digest, lifts,
  CardPin blobs and worker manifest edges. A missing pin, moved tag, new release, changed edge or blob is a
  typed SiblingMove. Record resolved refs and sorted changes with a probe digest in an append-only UTC quarter
  record; duplicate identity returns that record. Re-pin a required fix or unreachable pin after admission;
  otherwise record NoOp with reason. Prior records reference immutable objects.
- **P-7.** Record resolved features (fsci serde_json preserve_order/float_roundtrip), rayon paths and duplicate
  pairs with graph witnesses. Mining's deny entries are lineage. Each skip identifies both package ids, the
  forcing paths and its retirement condition; missing or surplus skips return 518.
- **P-8.** Canonical JSON sorts keys by UTF-8 bytes, preserves arrays, normalizes −0, rejects duplicate keys and
  nonfinite values, uses shortest round-trip finite floats and compact UTF-8 JSON. Strings escape quote,
  backslash and controls only (JSON lower-case hex for remaining control escapes).
- **P-9.** Each admitted fsci/fnx kernel names its rayon use and determinism class (P2 OPEN-DET-1; 220).
  Compare replay digests at 1 and 4 threads; use the measured weaker class or hold the entry.

### 30.7 The licence rider

- **FACT.** The nine audited repository licence blobs at the §30.6 pins and Pattern revisions carry the same
  73-line rider (SHA-256 `32a82e0a5754…`, DERIVATION, `p5_r3_sibling_audit.py`). Its restricted-party/use language
  includes automated evaluation and its distribution clause requires unmodified text. fsci v0.5.1 declares
  MIT over that repo text; fsqlite v0.5.1 declares `license-file`; mining records named exceptions.
  Record each published package payload separately at admission (source blobs cannot prove archive contents).
- **Default while OPEN-SUB-RIDER is open (§30.12).** Ship
  with the rider unmodified, to allowlisted targets only (none yet); the owner states how it applies to the
  contextual usage and prospective exports.
- **G-RIDER.** Check the pinned repository licence and package evidence in each rider row. A missing archive
  licence needs the matching tagged text and owner disposition before distribution. Release bytes retain
  the unmodified rider and target authority comes from signed FMT-DISTTGT-1, empty by default. Refuse altered
  rider or unlisted target with 269. Internal M0 checks never serve as release qualification.

### 30.8 One `Cx`: KernelCtl and INV-CX-1…5

```rust
// fforest-core::kernelctl (S0; DESIGN); no asupersync type.
pub trait CancelProbe { fn requested(&self) -> bool; }  // polled between stand-years or tiles
#[derive(Clone, Copy)] pub struct WorkBudget { pub stand_years: u64, pub solver_iters: u64 }
pub struct KernelCtl<'a> { pub seed: PhiloxKey, pub now: ForestTime, pub budget: WorkBudget,
    pub determinism: DeterminismClass,  // P2 §12.4: the class the run was admitted at
    pub cancel: &'a dyn CancelProbe }
pub trait Kernel { type Input; type Out;  // pure (INV-P5): reads only ctl and inp
    fn run(&self, ctl: &KernelCtl<'_>, inp: &Self::Input) -> Result<Self::Out, Refusal>; } // P2 §11.4
// fforest-runtime (S1; DESIGN), the only crate naming asupersync.
pub struct ReplicateId(pub u32);  // dense from 0; fixes the reduction order
pub enum RuntimeRefusal { Budget { done: Vec<ReplicateId> }, Cancelled { done: Vec<ReplicateId> }, // exit 4
    Kernel { at: ReplicateId, refusal: Refusal } }  // the kernel's own code and exit
pub struct ReplicatePlan { pub replicates: Vec<ReplicateId>, pub seed_root: PhiloxKey, pub budget_each: WorkBudget }
pub fn run_replicates<K: Kernel>(rt: &Runtime, plan: &ReplicatePlan, k: &K, inp: &K::Input)
    -> Result<Vec<(ReplicateId, K::Out)>, RuntimeRefusal>;  // sorted by ReplicateId
```

- **INV-CX-1.** Only `fforest-runtime` names `asupersync::` paths. `xtask check-caps` bans them elsewhere, with
  `SystemTime::now`, `Instant::now`, `thread::spawn`, runtime randomness, `open_child_region` (mining's S3(a) class,
  E032) and, in S0 and K, `std::fs`, `std::net` and `std::env` (K readers parse bytes; S1 `fforest-ledger::cas`
  opens files). Exempt: `fforest-runtime`; `fforest-ingest::clock` (wall clock); `std::process::Command` only in
  ingest's FF-ORA runners, `fforest-fa-bridge`, `fforest-mcp`'s CLI dispatch, `fforest-verify::testpit`, `xtask`.
- **INV-CX-2.** Derive each replicate stream under §12 from the root and dense replicate id. Charge each work
  unit before starting it; on zero budget or cancelled probe stop at that boundary. Publish a vector only when
  all replicates finish. On failure, join all children and return finished replicate ids sorted, plus the lowest
  failing id's kernel refusal or the cancel/budget result (exit 4). Invalid plans refuse via the §12 seed/budget
  checks before spawn.
- **INV-CX-3.** One region task per replicate or tile; fixed key order for reductions. At 7.5M stand-years,
  extrapolating E113's historical 4.4–10.7 µs/task gives 33–80 s vs ≤1.1 ms for 100 tasks (DERIVATION,
  `p5_r3_numbers.py`; E113 medians, not a production timing prediction).
- **INV-CX-4.** Never name any sibling Cx other than asupersync inside runtime. fsqlite's blocking module owns
  its current-thread runtime (`v0.5.1:crates/fsqlite/src/blocking.rs:14–17`).
- **INV-CX-5.** LabRuntime seeds 0–999: cancel mid-unit, close to quiescence, interrupt before/after checkpoint
  publish, restart supervisor. Assert 0 task leaks, no uncommitted head, last committed head recovered;
  compute replay is tested under §12.

```rust
// xtask (DESIGN). FMT-STACK-1 is the TOML form of FoundationRow.
pub enum Posture { Consume, Lift, Data, Worker, Oracle, Pattern }
pub enum ClosureId { Main, Ingest, WorkerFsim, Mcp, ExternalFa }
pub enum Pin { CratesIo { exact: String }, GitRev { rev: String, tag: Option<String>, fallback: String },
    Export { revs: Vec<(String, String)> },
    Binary { rev: String, digest: Digest32, exit_table: Digest32 }, Tool { ver: String, sum: Digest32 } }
pub struct FoundationRow { pub id: String, pub repo: String, pub posture: Posture, pub closure: Option<ClosureId>,
    pub pin: Pin, pub features: Vec<String>, pub confined_to: Vec<String>, pub licence_text_header: String,
    pub licence_ruling: Option<String>, pub admitted: Option<Admission>, pub exit_condition: String }
pub struct Admission { pub artifact: String, pub gate: GateRecordId } // Consume: lock line; else bound proof
// FMT-STACK-1 [[foundation]], one (id, posture, closure) row; repeated ids share their pin group.
pub struct DriftRecord { pub quarter: u16, pub at: String, pub probe: Digest32 /* BLAKE3 of probe JSON */,
    pub moves: Vec<SiblingMove>, pub decision: DriftDecision }
    pub anchor: String }
pub enum MoveKind { NewTag, RetargetedTag, RuntimeIdChanged, ToolchainChanged, LicenceChanged, LiftBlob, CardBlob,
    WorkerEdgeChanged, PinUnreachable }
pub enum DriftDecision { NoOp { reason: String }, RePin { rows: Vec<String>, reason: String } }
```

### 30.9 Refusals

P5A's 5xx sub-blocks (the others: spine §S10, App. I): 515–529 §30–§31; 530–549 §32; 560–569 FA link (563);
570–579 MCP transport (P4 §29.9); 580–599 reserved. Numbers are never reissued; App. I maps the retired ones. A fix
the receiving agent cannot run names a role as `requires_input`: lead and owner for
stack-lock and allowlist amendments, the mirror role for FF-ORA installs and `data exchange promote`.

| Code | Name | Fires when | Exit | Fix |
|---|---|---|---|---|
| FFOREST-REF-515 | SecondRuntimeId | any forestry closure resolves more than one asupersync package id, or main lacks its required exact id | 8 | review stack-lock and isolate incompatible dependencies |
| FFOREST-REF-516 | CxOutsideRuntime | an INV-CX-1 ban outside its exempt module (asupersync path, clock, spawn, RNG; fs, net or env in S0/K) | 8 | take `KernelCtl`; submit a `ReplicatePlan`; spawn from an FF-ORA runner; take bytes, not paths |
| FFOREST-REF-517 | FeatureGateInForestry | `#![feature]` in a forestry crate | 8 | remove it |
| FFOREST-REF-518 | DependencyRowIncomplete | suite dependency without an exact pin; git rev without a row; rider crate without a licence row; duplicate without a `deny.toml` skip | 8 | `=x.y.z`, or the missing row or skip, with its reason |
| FFOREST-REF-519 | LiftDrift | lifted file's blob id or golden differs from its `lifts.toml` row | 8 | re-lift at the pin, or record the change |
| FFOREST-REF-520 | SiblingTypeInFormat | persisted format names an asupersync, FrankenSim, fsqlite, fastmcp or FA type | 8 | define the type in an S0/K crate |
| FFOREST-REF-522 | ClosureCrossing | a main crate depends on an ingest, worker or mcp crate; a banned crate enters main outside FF-AS-00's set; a never-named path is named; a crossing is off INV-SUB-1 (FA crates: 563) | 8 | exchange an INV-SUB-1 artifact |
| FFOREST-REF-526 | OracleToolUnpinned | an Oracle tool's version or digest differs from its FF-ORA row | 6 | install the pinned tool, or amend the row by drift record |
| FFOREST-REF-527 | RegistryOutsideSubset | a registry uses TOML outside the §30.6 subset (inline table, multi-line string, date literal, inf/nan) | 8 | rewrite in the subset; names file, line and construct |
| FFOREST-REF-563 | FaLinkRefused | a package `fa` or `fa-*`, or one from the FA repository, in any forestry `Cargo.lock` (P3C GATE-FA-02) | 8 | use `fforest-fa-bridge` |
| FFOREST-REF-570 | McpCliMismatch | the sidecar's pinned `fforest` binary or verb-registry digest differs from the CLI's | 6 | rebuild the sidecar at the CLI's pin |
| FFOREST-REF-571 | McpEnvelopeLost | the CLI's FMT-ENV-1 reply did not reach the sidecar intact | 5; 9 after an `execute` verb | re-run a read verb; after `execute`, `fforest effect status <digest>` first (P4 §28) |

### 30.10 Verbs and what an agent sees

| Verb | Milestone, kind | Flags | Returns |
|---|---|---|---|
| `fforest substrate status` | M0, read | `--closure <id>`, `--json` | toolchain, asupersync ids, stack-lock rows and admission, licence rulings, days since last drift record |
| `fforest substrate drift` | M0, read (`--record`: prepare) | `--record`, `--since <date>` | sibling moves since the last record, each with the rows it touches |
| `fforest substrate lift list` / `verify` | M0, read | `--id L-03` | lift and analogue rows, origin pin, golden status |
| `fforest data exchange promote` | M0, admin (mirror role; `mcp.excluded`) | `<format-id> <digest>` | promoted path, or the refusal that left `exchange/` unchanged |

`drift --record` drafts `docs/delivery/STACK-AMEND-*.md`; a pin change merges only after human review, as it moves
every downstream digest. 516 returns `KernelCtl` and `run_replicates` as `next_actions`. No agent may add a
dependency off the allowlist, edit a lifted file or name asupersync outside `fforest-runtime`. Every §30–§32 verb
but `data exchange promote` runs as the agent. Promotion runs under the mirror role: an agent requests it by naming
the format and digest in its brief (`next_actions`), and running it directly refuses FFOREST-REF-330. None is an
effect.

### 30.11 Gates, bets and kills

| Gate | Check | Pass criterion | When |
|---|---|---|---|
| GATE-SUB-01 | per-workspace resolved graph, targets and capability fixtures | main exactly =0.7.0 runtime id; others ≤1 each; zero unexpected capability/feature hits; exact P-7 skip witnesses; listed crossings; every rider row; LabRuntime protocol case | M0 onward, every PR |
| GATE-SUB-02 | quarterly drift record | quarter k (months [3(k−1), 3k) after M0 start) has a record dated in it; its `probe` digest re-derives at the same revisions; each `SiblingMove` has a decision and reason; a `RePin` cites GATE-SUB-01, -LIFT-01, -CARD-01a records at the new pin | quarterly from M0 |
| GATE-INT-FSQL-02 | fsqlite v0.5.1 vs FF-ORA sqlite3 pinned at admission | For each named table select declared columns, encode null/integer/float/text/blob with disjoint tags, canonical bytes and type-length framing; sort row bytes including duplicates, then hash and count. Equal hashes/counts on TX, LA and one GPKG; each state ≤30 min/8 GiB. Truncated DB or timeout refuses 553. Without the Oracle pin the gate is Pending. | M0 |
| GATE-INT-FSQL-01 | ingest joins main | crates.io fsqlite on asupersync ^0.7, or an admitted git-rev row at or after `2fd94f0f7`, and GATE-SUB-01 still shows 1 id | any time |

- **Arithmetic.** Deterministic checks. Planted negatives that must fail CI: fsqlite in main; `#![feature]` in
  `fforest-growth`; `use asupersync::Cx` in `fforest-market`; a rider crate without a row; a release without the
  rider; an unlisted format in `exchange/`; an unskipped duplicate; `SystemTime::now` in
  `fforest-ingest::sources`; `std::env::var` in `fforest-growth::families`. P-7 probes: canonical-JSON goldens
  byte-equal with and without fsci in the graph; replay digests equal at 1 and 4 threads.
- **BET-B1-2.** One asupersync 0.7.0 id in main blocks no M0–M2 deliverable. Falsifier: a needed crate requires
  asupersync < 0.7 in process.
- **KILL-SUB-RUNTIME.** BET-B1-2 fires. Fallback: that crate moves behind a process boundary (Worker posture).
- **KILL-SUB-FSQL.** Parity mismatch or twice over budget → pinned Oracle export to CSV/NDJSON, `Transferred`
  (C005/C006 b).
- **KILL-SUB-CLOSURES.** At M2, an unlisted needed crossing or median all-closure/main CI time >2 over 20
  same-revision PR pairs. Fallback: fold each closure whose cause has resolved into main by an asupersync ^0.7
  release or an admitted git-rev row (a `[patch]` cannot, C004), else add an explicit artifact row. Until then
  522 continues to enforce the crossing table. Missing paired samples leave the performance trigger pending.

### 30.12 OPEN and what it does not claim

| OPEN | Question | Owner | Deadline | Fail-closed default |
|---|---|---|---|---|
| OPEN-SUB-RIDER | How the rider (`LICENSE:12–62`) applies here, in particular the agent-operated gym | owner (`LICENSE:3` [U: same person]) | M0; not an exit gate | §30.7 default; `doctor` reports it open |
| OPEN-SUB-FK | Admit `franken-decision =0.7.0` for decision-contract evaluation | §26 owner | M2 | Pattern only |

This part does not claim asupersync is production-ready ("Experimental, pre-1.0", E105), that LabRuntime covers every
interleaving (E112), that the closure split is free, or any reading of any licence.

## 31. Crate atlas, layers and scope control

### 31.1 What it owns and decisions served

This section owns crate/module unlocks, layers, contracts and lifts. Mining's committed plan (:6426/:6506 at
`4cf651d639`) is lineage for why breadth and on-disk crate count cannot demonstrate closure.

### 31.2 Verdicts on method

Inherited verdicts (Appendix A.2): B1 SCOPE-2 and B5's lock gates are ADR-SCOPE-01 and -02; B1 SCOPE-1, SCOPE-3
and its 14 crates (X2 E-02) are §31.3 *Rejected* lines.

### 31.3 Decisions

- **ADR-SCOPE-01 — Modules first, crates when earned; the atlas is spine §S9.** Why: a module written with its
  future boundary splits mechanically; an early crate stays open until its neighbours close (§31.1). A crate needs
  its milestone open and its first gate test (B1 SCOPE-2). *Rejected:* B1's 14 phase-A crates (X2 E-02); a crate per
  concept from day one (integrates before a loop exists).
- **ADR-SCOPE-02 — Milestone-locked crate and verb allowlists are the control; main ≤ 12 crates through M1; a WIP
  alarm at > 8 active crates after M1.** Why: mining's constraint was closure, not typing speed (≈ 19.3k lines/day,
  X-B1-10), so the control bounds what is open, and an unplanned crate or verb fails CI. The alarm does not block, as
  M0 needs 11 crates. *Rejected:* ≤ 8 open crates as a hard control (B1 SCOPE-1: blocks M0's 11-crate atlas); LOC
  ceilings (they invite standing amendments instead of closing crates; ADR-SCOPE-03).
- **ADR-SCOPE-03 — LOC is reported, never a control.** Why: the owner wrote "I don't care at all about LoC budgets,
  they are dumb" (`franken_mining:docs/delivery/BUDGET-AMEND-017-fmine-cli.md:34` at `4cf651d639`); mining's 17
  amendments made ceilings standing allowances, the ceremony RULE 0.1 bans (E059, E061, E064). *Rejected:* LOC
  ceilings (B1 SCOPE-3); per-crate LOC amendments (churn without an interface test).
- **ADR-SCOPE-04 — Every crate and boundary module has an xtask-checked contract.** Why: §0.4 criteria 2 and 7 make
  "usable from `robot-docs` and its contract alone" part of Implemented; an unchecked CONTRACT.md drifts from its
  codes and verbs. *Rejected:* free-form READMEs (no machine check); crate-level contracts only (boundary modules
  become crates).
- **ADR-LIFT-01 — Lifts copy files from the FrankenSim origin, never mining's copies.** Why: one provenance chain
  per file (path, commit, blob id) lets GATE-LIFT-01 detect drift with `git show` alone; mining's copies carry its
  edits (B1 §6.1). *Rejected:* lifting mining's copies (carry downstream edits); fs-* crates as dependencies (H-B1-B).
- **ADR-LIFT-02 — The fs-atmo lift is killed; canopy wind is downstream.** Why: `fs-atmo` caps z0 at `MAX_Z0_M =
  1.0` m (`frankensim/crates/fs-atmo/src/lib.rs:49`, enforced `:108–112`) and d at 1 m (`:118–123`), so a lift
  refuses every forest canopy (ADJ X2); `fforest-hazard` (M2, §21) writes the log law with d, z0 > 1 m.
  *Rejected:* lifting and raising the caps (an edited lift, INV-SCOPE-3); an upstream ask (fs-atmo is for flat
  sites).
- **ADR-LIFT-03 — fs-evidence colour algebra is an analogue.** Why: `fs-evidence/src/color.rs:19` imports four
  types from a 68 kB `lib.rs` whose `ValidityDomain` holds `fs_qty::QuantitySpec` (`lib.rs:472–475`), so a lift
  drags in fs-qty; `fforest-claim` owns persisted evidence classes (ADJ X2). *Rejected:* lifting it with
  fs-qty (semantic coupling); consuming it as a crate (H-B1-B).

### 31.4 The atlas (spine §S9; ruled)

Control is ADR-SCOPE-02, enforced by `xtask check-allowlist` (GATE-SCOPE-01). A "module" is a `mod` in the named
M0–M1 crate, written with its future boundary (own CONTRACT section, no back-edges) so its split is mechanical.

| Workspace | Crate (M0–M1) | Modules at M0–M1 → later crates (unlock) | Owns |
|---|---|---|---|
| main | `xtask` | — | allowlist, lifts, caps, registry generation, gate records |
| main | `fforest-core` | `ids`, `units`, `time`, `money`, `refusal`, `kernelctl`, `authz` (→ `fforest-authz` M2), `lift`, `sha256`, `canonical`, `registry`, `data_contract` | the modules' types; world, action and mandate types; §33.4 data-contract types |
| main | `fforest-claim` | `claim`, `measurand`, `absence`, `uu`, `guards` | Claim, evidence classes, knowledge states, World/Contract/Counterfactual, A0–A4, UU forms, NL rules |
| main | `fforest-ledger` | `cas`, `ledger`, `witness`, `replay`, `forecast_registry` | append-only ledger, CAS, author segmentation, register-before-resolve |
| main | `fforest-runtime` | — | sole asupersync owner; regions, budgets, cancellation |
| main | `fforest-landbase` | `manifest`, `coverage`, `terrain`, `network`, `amend` | sealed coordinate-free Landbase |
| main | `fforest-growth` | `state`, `families`, `inventory` (→ `fforest-belief` M2), `regen`, `fit`, `cards` (→ `fforest-cards` M2) | forest state, growth families, inventory belief, card reader |
| main | `fforest-market` | `woodflow` (→ M2), `value` (→ M2), `market`, `contracts`, `regime` | bucking, haul, sale forms, wood-basket market, LEV/DCF |
| main | `fforest-gym` | `gen`, `env`, `policy`, `baselines`, `arena` (→ split M2) | sealed worlds, env kernel, policies, baselines, confirmations |
| main | `fforest-verify` | `testpit`, `scores`, `monitors`, `gates`, `forecast` | known answers, oracles, planted exploits, scores, e-processes, gate records |
| main | `fforest-cli` | `verbs` (from `registries/verbs.toml`), `envelope`, `robot_docs` | binary `fforest` |
| main (bin) | `fforest-sealer` | bin target of `fforest-gym` | separate-OS-user holder of sealed worlds, seeds, scorer secrets (INV-P1; C015) |
| ingest | `fforest-geo` | `crs`, `vector`, `raster`, `cog`, `gpkg`, `shp`, `las` | CRS subset and formats |
| ingest | `fforest-ingest` | `mirror`, `sources`, `licence`, `confidentiality`, `quarantine`, `dialects`, `compile` | mirrors, licence tiers, quarantine → Landbase and corpora |
| M2 unlock | `fforest-schedule`, `-belief`, `-mill`, `-hazard` (events, damage, contrast lane, survey/absence, insurance), `-obligations`, `-authz`, `-authd` (bin, separate OS user), `-effects`, `-field`, `-mcp` (own closure), `-cards`, `-woodflow`, `-value`, `-score` | | |
| M3 unlock | `fforest-carbon`, `fforest-bench-pnwbc` (spatial PNW/BC lane) | | |
| M4 unlock | `fforest-capital` (acquisition, disposition, HBU), `fforest-fa-bridge`, accounting pack | | |
| worker | `fforest-fsim-worker` (own workspace, §30.5) | M2+ | kiln, char, stem-to-board studies → surfaces |

M0–M1 main uses 11 of 12 slots (OPEN-SCOPE-1), with one sealer bin; ingest has two crates. Scope unlocks are tied to
§40.4's gates and each row's closure. The roadmap's wave count can vary with admitted modules.

### 31.5 Layers and dependency law (DESIGN)

| Layer | Crates or modules | May depend on |
|---|---|---|
| S0 core | `fforest-core` (incl. `lift`) | std only |
| K kernels and formats | `fforest-claim`, `-landbase`, `-growth`, `-market`, `-gym::{gen,env,policy,baselines}`, `-verify::{scores,monitors,forecast}` | S0 and K rows above them; never S1 |
| S1 state and runtime | `fforest-ledger`, `fforest-runtime` | K, S0 |
| E orchestration | `fforest-gym::arena`, replicate drivers | S1, K, S0 |
| V ingest (own closure) | `fforest-geo`, `fforest-ingest` | asupersync-free K and S0 |
| U surface | `fforest-cli`; `fforest-mcp` (own closure, through the CLI) | all above; no authority path (§28) |
| T verification | `xtask`, `fforest-verify::{testpit,gates}` behind non-default feature `t-layer` | everything; production takes `fforest-verify` with `default-features = false` |

Kernels sit below runtime (INV-CX-1). Check Cargo edges for all configured targets and resolved Rust module
paths, including aliased imports, reexports and qualified calls/references, against the ordered layer registry.
Unknown or upward edges → 524. The S0 data and label DTOs may cross; §28's policy/authorization code stays above S0.

### 31.6 Contract requirements

Every crate has `CONTRACT.md`, each boundary module a section of that shape; `xtask check-contracts`
(GATE-CONTRACT-01) requires nine headings: (1) purpose, layer, closure, unlock; (2) owns / does not own, with the
owner of each excluded concern; (3) public types and `FMT-*` formats with version and determinism class; (4)
`INV-*` and `G-*`; (5) refusals with exit and fix, each in `refusals.toml`; (6) no-claims; (7) stack-lock rows,
lifts and analogues; (8) verbs and gates; (9) split or retirement condition. It runs both ways (GATE-REG-01).

### 31.7 The lift registry

`registries/lifts.toml` (FMT-LIFT-1) holds `[[lift]]` and `[[analogue]]` rows with origin git blob ids, so
GATE-LIFT-01 detects drift without a FrankenSim build. Each lifted file opens with `//! Provenance: frankensim <path>
@ <commit>; licence <id>; Changes: <list>; Left out: <list>` (E035). FMT-LIFT-1 rows bind id, origin/rev/path/blob,
target, exact import edits, excluded ranges, golden digest and unlock. Check target bytes after just the registered
edit; drift → 519.

| Id | Origin (FrankenSim `f2cc89fb85`) | Target | Closure facts | Golden |
|---|---|---|---|---|
| L-01 | `fs-blake3/src/lib.rs` (806 lines) without `pub mod identity` (`lib.rs:29`; 6,498 lines) | `lift::hash` | no dependencies | BLAKE3 vectors; 10⁴ random inputs equal origin |
| L-02 | `fs-math/src/{det.rs, det/extended.rs, dd.rs, eft.rs, payne.rs}` (844 + 110 + 269 + 137 + 342 lines) | `lift::det` | `det.rs:24` `mod extended;`; `det.rs:159,178,203,443`, `extended.rs:32` call `crate::payne` (Payne–Hanek above `TRIG_DOMAIN` = 2²⁰); `extended.rs:3`, `payne.rs:17` use `crate::dd::Dd`; `dd.rs:15` uses `eft`; no dependencies | fixed-order sums equal on 10⁴ vectors; `sin`, `cos`, `tan` bit-equal on 10⁴ arguments, half above `TRIG_DOMAIN` |
| L-03 | `fs-rand/src/philox.rs` (171 lines, no `use`) | `lift::philox` | stream keys are P2 §12's; `Stream`/`StreamKey` not lifted | 10⁴ draws × 16 keys bit-equal |
| L-04 | `fs-eproc` lib, bernoulli and hardening | `fforest-verify::monitors::eproc` | rewrite both lib and bernoulli `fs_math::det` imports; origin keeps dev-deps | 10³ path outputs vs archived Oracle |
| L-05 | `fs-ivl/src/{expansion.rs, predicates.rs}` (309 + 1,047 non-blank) | `fforest-geo::vector::predicates` | `expansion.rs:27` uses only `fs_math::eft`; `predicates.rs:37` uses `crate::expansion` | origin's degenerate-orientation cases |
| L-06 | `fs-rand/src/qmc.rs` `:30–31` (`MAX_SOBOL_DIM = 10`), `:47–217` (`JOE_KUO`, `BITS`, `Sobol`, `owen_scramble`); not imports `:24–28`, CBC `:33–45`, lattice `:219–` | `lift::qmc` | Owen scrambling (`:199–216`) uses `Stream`, so draws from L-03 under forestry keys (recorded) | unscrambled points bit-equal, dims 1–10, 10⁴ points; origin's stratification tests |
| L-07 | `fs-voi/src/knowledge_gradient.rs` + `knowledge_gradient/tests.rs` (181 + 102 lines) | `fforest-growth::inventory::kg` (→ `fforest-belief`) | `:20` `use fs_math::det` (L-02) only | origin's tests; 10³ Gaussian menus equal. It is GATE-GROW-VOI-01's large-W limit check, not the §14.7 VOI engine |

L-06's consumer, `fforest-growth::families`, mixes realization members with Sobol/Owen points (P3A ADR-GROW-03);
until UA-FSIM-13 lands, at most 10 dimensions are quasi-random and the rest take keyed Philox draws (ADJ X7).

| Analogue | Pattern of | Target | Why not a lift |
|---|---|---|---|
| A-01 | `fs-evidence` `color`, `claim_class`, `useful_bound` (Verified / Validated(regime) / Estimated, E132) | `fforest-claim::claim` | fs-qty coupling (ADR-LIFT-03) |
| A-02 | `fs-atmo` `FlatSiteLogLaw` | `fforest-hazard` canopy wind (M2) | z0, d capped at 1 m (ADR-LIFT-02) |
| A-03 | `fs-voi` EVPI and action policies | `fforest-growth::inventory` cruise targeting | `lib.rs:449` reaches fs-qty via fs-evidence |
| A-04 | `fs-robust` (CVaR) | `fforest-market::value` | reaches fs-qty (X-B1-6) |
| A-05 | `fs-assimilate` EnSRF | not built in phase A (OPEN-B2-7: particle reweighting) | reaches fs-exec (X-B1-6) |

### 31.8 Types and invariants

```rust
pub struct MilestoneAllowlist {  // FMT-ALLOW-1: registries/allowlist.toml (DESIGN)
    pub milestone: Milestone, pub crates: BTreeMap<ClosureId, Vec<CrateName>>,
    pub bins: Vec<(CrateName, BinName)>,  // M0: fforest-cli/fforest, fforest-gym/fforest-sealer; M2 authd
    pub max_main_crates: Option<u16>,  // Some(12) for M0 and M1
    pub verb_milestone_ceiling: Milestone }  // a verbs.toml row with milestone > this fails
pub struct WipAlarm { pub after: Milestone, pub max_active: u16, pub window_days: u16 } // M1, 8, 14
```

An active crate is unimplemented (§0.4) with a commit touching its owned paths in the last 14 days; count once at each
check. At M2+ count >8 warns (exit 0). Slot 12 needs a signed allowlist amendment through M1; a 13th crate always
refuses 523.

- **INV-SCOPE-1.** No workspace member, crate directory, bin target or verb exists outside the active allowlist.
- **INV-SCOPE-2.** A boundary module imports only from lower layers and its own submodules; siblings use its API.
- **INV-SCOPE-3.** A lifted file is never edited in place; a change is a new row or an analogue.

### 31.9 Refusals, verbs and what an agent sees

| Code | Name | Fires when | Exit | Fix |
|---|---|---|---|---|
| FFOREST-REF-523 | NotOnAllowlist | build time: a member, crate directory, bin target or `verbs.toml` row of a later milestone (an absent verb at run time is P4 322) | 8 | wait for the unlock, or draft an allowlist amendment (`requires_input`: owner) |
| FFOREST-REF-524 | LayerBackEdge | a module imports from a layer above it | 8 | move the type down, or invert through a trait |
| FFOREST-REF-525 | ContractIncomplete | a contract lacks a heading or cites an unknown code, lift or verb | 8 | the missing heading or row is named |

`fforest substrate scope status [--json]` (M0, read) shows the milestone, allowlists per closure, crates under active change
against the alarm, LOC per crate (reported only) and the next unlock with its gates. `fforest substrate crate contract <crate>
[--section refusals]` (M0, read) returns the parsed contract, linked to verbs and gates. An agent may draft an
allowlist amendment for the owner to ratify, never add a later milestone's crate or verb.

### 31.10 Gates, bets and kills

| Gate | Check | Pass criterion | When |
|---|---|---|---|
| GATE-SCOPE-01 | `xtask check-allowlist` scans all workspace members/dirs, bins and verbs | 0 off-allowlist; main ≤12 through M1, slot 12 authorized; after M1 warn on >8 active crates in trailing 14 days | every PR |
| GATE-LAYER-01 | `xtask check-layers` | 0 back-edges across §31.5 | M0, every PR |
| GATE-CONTRACT-01 | `xtask check-contracts` | nine headings everywhere; 0 dangling citations | M0, every PR |
| GATE-LIFT-01 | lifts against origin blob ids and goldens at the pin | every row whose gate milestone is reached is equal | per row (L-05 M1, L-07 M2, others M0); each re-pin |

- **Arithmetic.** Deterministic checks; planted negatives that must fail: `crates/fforest-carbon` at M0; a
  `fforest-authd` bin at M0; a verb with `milestone = "M3"` at M0; an unapproved twelfth or any thirteenth main crate
  at M1; `use fforest_runtime` in `fforest-growth::state`; a one-byte edit to a lifted file.
- **BET-B1-4.** The lifted closure is bit-identical to its origin (for L-06, the unscrambled points). Falsifier: a
  golden mismatch at the pin. Fallback: that row becomes an analogue with its own known answers.

### 31.11 OPEN and what it does not claim

| OPEN | Question | Owner | Deadline | Fail-closed default |
|---|---|---|---|---|
| OPEN-SCOPE-1 | Use of the twelfth main slot through M1 (candidate: an early `fforest-gym::arena` split) | lead; owner ratifies | M1 | unused |

The atlas is an unlock list.

## 32. FrankenSim and matdb expansion program

### 32.1 What it owns and decisions served

This section owns how FrankenForestry uses and expands FrankenSim's materials database: which cards go upstream,
how matdb data are read, what the worker computes and when forestry may link FrankenSim. It serves the owner's
"really leverage and expand on frankensim and frankensim's existing elaborate materials database" (E002) within
FrankenSim's rules, and decisions needing wood physics: weight-scaled sales and biomass (basic SG; FS-1), carbon
(§22), windthrow (green MOE, MOR; §21), kilns and recovery (§18), fire contrasts (char; §21).

| Base fact (FACT) | Anchor |
|---|---|
| 35 clear-wood species packs (33 FPL-GTR-282, 2 GTR-190); all carry bending MOE and SG | E154, E155 |
| A full 12% strength set in 7 of 33 GTR-282 packs (≈ 21%); every MOR row valid only at 12% MC | E156, E158 |
| `WoodMoistureLaw::from_card` reads MOE at 12%, green bending modulus, Mp, `volumetric_shrinkage_green_to_ovendry`, `fiber_saturation_moisture_content` | `fs-material/src/wood_moisture.rs:151–176` |
| The Hailwood–Horrobin EMC (Eq. 4-5) landed as pack `wood-emc-hailwood-horrobin-fpl-gtr282` (13 coefficients; 271.95–405.35 K, RH 0.05–0.95; `d7cae69f9c`, 2026-10-23), read by `equilibrium_moisture_content` | `wood_moisture.rs:6–8,57–110` |
| Loblolly, coast Douglas-fir and western hemlock lack green MOE and M_p at this pin; loblolly's 12% MOE, shrinkage and FSP remain available | `data/matdb/seed-v1/*/properties.tsv`; Eq. 5-3 completeness by §32.10 |
| No shortleaf pine, red alder or Pacific silver fir pack; no soil, fuel, allometry, biomass, bark or char-rate bundle | `ls data/matdb/seed-v1`; E162, E164 |
| `matdb.pack` is frozen at schema 8; a bump needs a migration test and same-commit policy record | `schema-policy.json:433–439`; `fs-matdb/src/pack.rs:34` |
| Until Component v1 (v0 today) the menu is compile repairs, Components, adapters, kernel slices, card data, oracle tests for existing leaf laws; uncompiled source goes as `git format-patch` marked UNCOMPILED | `frankensim/AGENTS.md:262–265,283–293`; `fs-ports/CONTRACT.md:102` |
| fs-porous is a 1D multiphase solver with kitchen species and ports; van Genuchten is only its capillary closure | `fs-porous/CONTRACT.md:54,64,71` |

### 32.2 Verdicts on method

Inherited verdicts (H-B1-G, H-B1-H, B1 P4; ADJ X2; R3 §11.4) are in Appendix A.2: H-B1-H is ADR-FSIM-01; the
rest are §32.3 *Rejected* lines.

### 32.3 Decisions

- **ADR-FSIM-01 — Upstream only physical-property card data plus oracle tests, through FrankenSim's landing
  lane.** Why: both are on its menu (§32.1), and its Rule 2 (behaviour is computed, never put in) keeps
  correlations and recipes out; SG, MOE, Mp and shrinkage are measurements any law can reuse (H-B1-H).
  *Rejected:* every forestry card upstream, allometry, growth and kiln schedules included (H-B1-G); mining's data
  commit `197a837fca` as template (predates the 2026-11-09 rules, E178).
- **ADR-FSIM-02 — Forestry data-consumes seed-v1 bundles at a pinned commit.** Why: read at the pin, each value
  has one source, so an upstream correction arrives by a pin bump GATE-CARD-01a checks offline, never a hand edit;
  the gate is split so M0 never waits on the M2 worker. *Rejected:* hand-copied values (two sources); one card
  gate coupling M0 data checks to the worker (ADJ X2); linking fs-matdb (H-B1-B).
- **ADR-FSIM-03 — Biological, economic, recipe cards are downstream (`fforest-growth::cards` → `fforest-cards`
  M2).** Why: pack v8 is frozen; allometry and growth are fitted correlations (D6, E133) and kiln schedules
  recipes, which no FrankenSim law reads; format identity (§32.5) retires a card that later lands by a pin bump.
  *Rejected:* upstream placement (H-B1-G); a forestry-only format (two readers drift).
- **ADR-FSIM-04 — Soil van Genuchten and wildland fuels are downstream.** Why: no upstream law consumes them
  (fs-porous uses van Genuchten only as a capillary closure; there is no fire-spread law); they graduate when
  FrankenSim owns one. *Rejected:* soil upstream now (B1 P4, ADJ X2).
- **ADR-FSIM-05 — Worker studies emit reduced surfaces, each a Claim at most Estimated.** Why: reduced fidelity is
  its own lane (D7, E134), Validated needs an external `fs-vvreg` corpus (L4, E135) no wood capability has, and a
  pinned, hashed surface behind a golden-tested reader keeps FrankenSim out of the gym loop. *Rejected:* a
  FrankenSim `--json` CLI (R3 §11.4; none verified); the worker in a gym step (INV-WORKER-1).
- **ADR-FSIM-06 — No direct FrankenSim consumption in M0–M3 (H-B1-B KILL); graduation only through
  GATE-FSIM-01.** Why: FrankenSim is Component v0, builds path-only on another nightly with an unpinned asupersync
  (§30.1) and has no capability above L2 (10 L1, 17 L2; E136); direct use brings all three into main. *Rejected:*
  a FrankenSim domain (H-B1-B); robotics' path airlock before GATE-FSIM-01 (P00-OBS-3).

### 32.4 The placement table

Upstream packs are numbered by program priority; P4 (soil) is retired to downstream.

| Pack | Content | Upstream consumer | Placement | Needed |
|---|---|---|---|---|
| **P1** | `specific_gravity_basic` (green volume, ovendry mass), page-cited; FS-1 pines first | none (queryable) | upstream, no schema change (UA-FSIM-1) | M1 |
| **P2** | carbon mass fraction of dry wood; bark SG, volume fraction, carbon fraction | none (queryable) | upstream (UA-FSIM-2) | M1 |
| **P3a** | green bending MOE and Mp for loblolly, coast Douglas-fir, western hemlock | `WoodMoistureLaw` | upstream (UA-FSIM-3) | M1 |
| **P3b** | cited green and 12% strength completion; enumerate `(species, property, moisture)` missing from the pinned ledger before estimating work | strength laws [U] | upstream (UA-FSIM-4) | M2 |
| **P3c** | new packs: shortleaf pine, red alder, Pacific silver fir | as P3a/P3b | upstream (UA-FSIM-5) | M1–M2 |
| **P5a** | wood-board description; fs-porous sorption closure over the Eq. 4-5 card; analytical-diffusion oracle | fs-porous | upstream (UA-FSIM-6); schedules are not matdb | M2 |
| **P5b** | wood virgin-to-char card on the fs-thermal pyrolysis slab; HHV; char-rate oracle | fs-thermal slab | upstream (UA-FSIM-7) | M3 |
| down | allometry, taper, site index, growth, mortality, regeneration, bark thickness, log rules, prices, costs, mill recovery, kiln schedules, pulp fibre, fuels, soil van Genuchten | — | `cards` corpus | as needed |
| refused | standards tables (NDS, AWPA, APA, TAPPI) pending OPEN-CARD-STD; spatial observations in any card | — | excluded; spatial data is Landbase and Claims (§9, §13) | — |

Loblolly's pinned SG is 0.51 at 12% MC (`properties.tsv:35`). The FPL Handbook basic-SG candidate 0.47 needs
its table edition and page bound before use; substituting 0.51 for 0.47 would overstate results by 8.51%
(DERIVATION, `p5_r3_numbers.py`). SG basis is a type (§8), so a P1 twin needs its own cited value.

### 32.5 The Data posture and the downstream corpus

- **Pin.** `xtask cards sync --pin <rev>` reads bundles with `git show <rev>:<path>` and writes FMT-CARDPIN-1 (path,
  blob id, BLAKE3, rows used) for the never-edited cache `corpus/fsim-seed-v1/<rev>/`. GATE-CARD-01a checks BLAKE3
  offline on every PR; blob ids are re-derived at sync and in each drift record (P-6). INV-CARD-1 governs
  unlanded packs.
- **Reader (M0 `material-tsv-v1` subset).** Read UTF-8 LF/CRLF; no BOM, NUL or blank records. Fields are
  literal TAB-separated without escapes. Manifest header `frankensim.matdb-manifest.v1` or `.v3` with the same
  prefix. Required singleton rows: `pack_id id`, `redistribution permitted reason`, `citation text`,
  `license id`. `source id relative_path material-tsv-v1` binds a pinned regular file, refusing absolute
  paths, traversal, symlinks and undeclared members. In v3, `axis src dst kind` and `property src dst kind`
  are unique maps; allowed kinds are dimensional, absolute-temperature, thermal-conductivity and
  moisture-dry-mass. Source header is `frankensim.matdb-source.v1`. Its row forms, space-separated below:

  | Row | Fields after tag |
  |---|---|
  | observation | id, specimen, method, caveats (`-` allowed) |
  | scalar | claim id, comma-separated observation ids, property, value, unit, interpolation |
  | curve | claim id, observation ids, property, axis, x unit, y unit, comma-separated x:y points, interpolation |
  | validity | claim id, axis, lower, upper, unit |
  | uncertainty | claim id, kind (unstated, absolute or relative), magnitude, unit, confidence, confidence unit (four `-` for unstated) |

  IDs are nonempty ASCII alphanumeric plus `_.-`, ≤128 B. Use finite signed decimal with optional exponent; refuse −0,
  underflow and non-finite values. Unit table: `1` unity, `%` ×0.01, `kPa/MPa/GPa` ×10³/10⁶/10⁹ to Pa, `kJ/m3` ×10³ to
  J/m³; `J/kg/K` is permitted for heat-capacity curves. `kg/m3` and `kg/m^3` alias. `K, K-1, K-2, N, W/m/K, J/kg/K`
  are SI. Enforce property/axis measurands (§8.4), unique IDs, existing references, one validity per claim/axis and
  exactly one explicit uncertainty per claim (Unstated included). Bounds are inclusive and ordered; curves have ≥2
  increasing x values in one dimension; `linear` interpolates inside, `tabulated` reads exact knots, `constant`
  applies to scalar validity. Absolute widths use value dimensions and no affine offset; relative widths and
  confidence are unitless ratios, confidence unit must be `1` and value in (0,1), width ≥0. Bound manifest and line to
  1 MiB, source to 64 MiB, bundle to 256 MiB, 256 sources, 200,000 rows and 10⁶ curve knots (origin bounds). Bad
  syntax, dimension, reference or limit returns 539 with pack/path/line/field. Before dispatch normalize
  field/property/axis keys to lowercase underscore and reject coordinate/CRS, plot/map-unit/parcel IDs,
  easting/northing, latitude/longitude, geometry and WKT with 538; citation text stays untrusted and is never a
  location input. Other profiles require their own admitted grammar. Lineage: FF-SIM-00
  `xtask/src/matdb_pack.rs:108–123,1044,1836,5214–5465`.

- **Law analogues.** Use required named claims from the pinned cards (§32.10); M is dry-basis percent, T °C, h
  fractional RH. Refuse a missing coefficient with 532 and a query outside the intersection of admitted validity and
  the equation domain with 533. Eq. 5-3 uses the declared branch through M_p and P_g above it where the source admits
  that regime. Require positive P₁₂/P_g and M_p>12, 0≤S₀<1, M_fs>0, and h and T within both coefficient and card
  supports. Moisture-specific support on a 12% coefficient binds the reference point, not every evaluation point.
  - **Eq. 4-5 (EMC):** M = (1800/W)·[Kh/(1 − Kh) + (K₁Kh + 2K₁K₂K²h²)/(1 + K₁Kh + K₁K₂K²h²)], each of W, K, K₁,
    K₂ = c₀ + c₁T + c₂T² from the EMC card. Known answer: 21.1 °C, h = 0.65 → 11.9585%.
  - **Eq. 4-9 (shrinkage below M_fs):** S(M) = S₀(1 − M/M_fs); V = V_green(1 − S). Known answer: loblolly
    (S₀ = 12.3%, M_fs = 30%, `properties.tsv:16,22`) at 15% → S = 6.15%, V/V_green = 0.9385.
  - **Eq. 5-3 (property below M_p):** P(M) = P₁₂(P₁₂/P_g)^((12 − M)/(M_p − 12)); known answers in GATE-CARD-01a.
- **Basis mapping.** GTR-282 `specific_gravity` is `SgBasis::AtMoisture { mc: 12/100 }`;
  `specific_gravity_basic` and the GTR-190 sapele/teak `specific_gravity_green_basis` are Basic (ovendry mass,
  green volume). A Janka load in N is force, not pressure. `moisture-dry-mass` is explicit; a dimensional
  moisture axis uses a cited FMT-CARDCONV-1 row of `registries/card_conventions.toml` (pack, axis, basis,
  citation), else 531 at law use. The Sitka dry-basis row (`spruce-sitka-fpl-gtr282/manifest.tsv:10`) is the
  first law fixture; it does not certify every pack's law domain.
- **Downstream corpus.** Physical twins use the same reader. Biological/economic cards own their schemas at
  the consuming model, cap at Estimated until a regime holdout, and preserve citation and twin identity.
  No `constitutive-v1` compiler is required by BD-449.

### 32.6 Schema asks S-1…S-5

| Ask | What (upstream cost) | FACT basis | Convention now (fail-closed) |
|---|---|---|---|
| S-1 (UA-FSIM-8) | wood packs declare a `moisture-dry-mass` axis; a "green" (above FSP) validity convention | the grammar maps it (`matdb_pack.rs:1457–1466`), `ResolvedWoodMoisture::from_card` accepts it (`wood_moisture.rs:281–293`); no seed-v1 file uses it (Sitka: `dimensional`) | forestry packs declare it; untagged axes refused |
| S-2 (UA-FSIM-9) | SG-basis naming convention in a guide | precedent `specific_gravity_green_basis` (GTR-190, E157) | `specific_gravity_basic`, `specific_gravity_ovendry_volume_at_12pct` |
| S-3 (UA-FSIM-10) | population variability apart from measurement uncertainty (pack v8 → v9) | `UncertaintyModel` is `Unstated`, `HalfWidth` or `RelativeHalfWidth` (`fs-matdb/src/lib.rs:946–957`) | separate `*_cv` / `*_sd` claims; a CV is never an error bar |
| S-4 (UA-FSIM-11) | categorical claims (durability class, grade, fuel model) | no categorical value kind (X-B1-12) | integer selector axis plus code table (R3 §6.4) |
| S-5 | spatial observations (not asked: refused by design) | — | Landbase supports (§9, §13) |

### 32.7 The landing lane

A draft pack contains `manifest.tsv`, `properties.tsv`, page-cited `FORESTRY_*.md` and consuming-law
oracle test (`xtask/tests/forestry_*.rs`); P1/P2 use query-only fixtures. The M1 builder prepares an UNCOMPILED
`git format-patch`; the owner-authorized handoff starts the 12-week clock when a send receipt exists. Keep
the labelled twin until upstream lands and the new pin qualifies under GATE-CARD-01a.

### 32.8 Worker studies and reduced surfaces

The worker (`fforest-fsim-worker`, M2) is a batch binary built against the FF-SIM-00 exports (§30.5); it runs
studies offline, and the gym and mill model call only surfaces (INV-WORKER-1).

| Study | Carrier | Inputs (downstream data) | Output surface | Use |
|---|---|---|---|---|
| WS-KILN | fs-porous + P5a board, EMC adapter | schedules (GTR-57 / AH-188 [U]); species, thickness, MC bin | drying time, final-MC distribution, energy proxy, stress flags | §18, M2 |
| WS-CHAR | fs-thermal pyrolysis slab + P5b card | heat flux × duration; bark and wood cards | char depth vs time and flux; bark insulation | bounded contrasts (§21, ADJ X6), M3 |
| WS-STEM | stem geometry, certified volume (fs-rep-sdf, fs-geocon [U: 256³ cap]; R3 §11.2 C) | log classes, sawing patterns | geometric recovery (ft³, nominal bd ft); grade mix downstream | §17/§18 (IW-14), M3 |

- **Budget (DERIVATION, inputs ASSUMED, B1 T-C3).** WS-KILN: 3 species × 4 thicknesses × 5 schedules × 5 MC bins =
  300 grid runs plus 30 held-out cell-centre runs per pin; at 10 s per run, 3,300 s ≈ 55 min once per pin.
- Bucking and empirical kiln response live in §17–§18. WS-KILN declares its EMC adapter or GAB (535 when missing).
  Surface admission also requires §18’s independent fit limits; OPEN-MILL-2 default is empirical.

FMT-SURF-1 (DESIGN) is written by the worker's minimal writer to `staging/` (§30.5) and read in main by a
golden-tested reader; a header whose rev or worker digest is not the locked one is refused (534
SurfaceProvenanceMismatch):

```rust
pub struct InputRecord { pub kind: InputKind, pub id: String, pub digest: Digest32 }
pub enum InputKind { Card, Schedule, CardPin }
pub enum AxisKind { Continuous, Categorical }
pub struct SurfaceAxis { pub name: String, pub unit: MeasUnit, pub kind: AxisKind,
    pub knots: Vec<f64>, pub valid: (f64, f64) }
pub struct SurfaceFit { pub held_out: u32, pub max_abs: f64, pub rms: f64 }
pub struct SurfaceHeader { pub version: u16, pub study: String, pub output: (String, MeasUnit),
    pub fsim_rev: String, pub worker_digest: Digest32, pub toolchain: String, pub inputs: Vec<InputRecord>,
    pub axes: Vec<SurfaceAxis>, pub class: EvidenceClass, pub fit: SurfaceFit }
pub struct SurfaceArtifact { pub header: SurfaceHeader, pub values: Vec<f64>, pub digest: Digest32 }
```

One output per artifact. Payload is `u16le(1) || u32le(header byte count) || canonical UTF-8 header JSON || row-major
f64le values` (last axis fastest). The header's JSON is an explicit ADR-LEDGER-03 exception; §30.6 P-8 defines
canonicalization. No padding, noncanonical form or trailing bytes. Payload digest is BLAKE3 derive-key context
`FMT-SURF-1` over the entire payload; stage the FMT-CAS-1 object under its CAS root. Both readers validate before
allocating: compare lengths with the object size and checked product of knot counts, unique axes/inputs, 1–4 axes,
finite canonical scalars, increasing knots, at least 2 per continuous axis and 1 per categorical axis, integer
category codes, ordered ranges with nonempty support, held_out > 0, and class Estimated or lower under §7's active
evidence ceiling. Use finite nonnegative errors, RMS ≤ max_abs subject to one rounding ulp, and the exact output
measurand/axis units of the registered study. Malformation or either digest mismatch → 218, valid wrong pin → 534.

Use exact knots on categorical axes; unknown categories return 533 with valid codes and no projected point.
For continuous axes intersect inclusive validity and knot extrema; an out-of-range axis returns 533 with the
clamped diagnostic point, never a value. Interior evaluation uses the enclosing adjacent knots, fixed axis
order and multilinear weights; exact boundary knots use the endpoint. Missing/extra axes refuse 533. Each
finite output Claim reports fit.max_abs as held-out discrepancy. RMS is sqrt(mean(e²)); e is held-out
interpolant minus simulator output. KAT `surface_2x2`: rows [0,2,4,6] on [0,1]² yield 3 at (½,½);
(-1,½) refuses with (0,½); mutate count, NaN, order, class or hash → 218; pin → 534.
The S0 wire structs and payload writer/reader live in `fforest-core::data_contract`. Keep runtime provenance
comparison at the caller. The inner digest is bound in the promotion receipt; the CAS root is the object id.

### 32.9 Graduation path

GATE-FSIM-01 is necessary for an optional M4 `fforest-simbridge`: signed scope amendment (523), isolated feature
group, and no sibling types in persisted artifacts (P-4).

### 32.10 Types and invariants (DESIGN)

```rust
pub struct CardPin { pub fsim_rev: String, pub files: Vec<CardPinFile> } // FMT-CARDPIN-1
pub struct CardPinFile { pub path: String, pub git_blob_hex: String, pub digest: Digest32, pub rows: Vec<u32> }
pub enum CardSource { Upstream { path: String, rev: String, line: u32 },
    Downstream { card: String, twin_of: Option<String> } }
pub enum CardBasis { Dimensional, Gravity(SgBasis), Moisture(MoistureBasis) }
pub struct MaterialQty { pub si: f64, pub unit: MeasUnit } // P2 §8.4 measurement unit
pub enum CardValue { Scalar(MaterialQty), Curve { axis: String, points: Vec<(MaterialQty,MaterialQty)>,
    linear: bool } }
pub enum CardUncertainty { Unstated, Absolute { width: MaterialQty, confidence: f64 },
    Relative { fraction: f64, confidence: f64 } }
pub struct MaterialAxisBound { pub axis: String, pub lower: MaterialQty, pub upper: MaterialQty,
    pub basis: CardBasis }
pub struct CardClaim { pub property: String, pub value: CardValue, pub basis: CardBasis,
    pub validity: Vec<MaterialAxisBound>, pub uncertainty: CardUncertainty,
    pub class: EvidenceClass, pub source: CardSource }
pub enum WoodEquation { Eq4_5, Eq4_9, Eq5_3 }
pub struct LawCompleteness { pub equation: WoodEquation, pub species: SpeciesId,
    pub present: Vec<String>, pub missing: Vec<String> }
```

- **INV-CARD-1.** Only bundles landed at the pin are read; a twin for an unlanded card says so in its source.
- **INV-CARD-2.** Every SG and moisture value carries an explicit basis, from its property name or a typed axis.
- **INV-CARD-3.** An analogue runs only on a card complete for its equation (`LawCompleteness`), so loblolly's
  Eq. 4-9 runs at M0 while its Eq. 5-3 refuses (532).
- **INV-WORKER-1.** Surfaces are at most Estimated until an external corpus covers the study's regime; a gym step
  calls surfaces, never the worker.
- **INV-UA-1.** Forestry never writes to a sibling repository; contributions are patches to its coordinator.

### 32.11 Refusals

| Code | Name | Fires when | Exit | Fix |
|---|---|---|---|---|
| FFOREST-REF-530 | CardPinMismatch | a cached bundle's BLAKE3 differs from its CardPin row, or at sync its blob id from the pinned commit | 6 | `xtask cards sync --pin <rev>` |
| FFOREST-REF-531 | CardBasisUnmapped | a consumed SG or moisture property has no basis mapping | 3 | add a convention row or use the basis-named property |
| FFOREST-REF-532 | CardIncompleteForLaw | a law analogue meets a card missing a required claim | 3 | names the missing claims and the ask (e.g. UA-FSIM-3) or twin |
| FFOREST-REF-533 | SurfaceOutsideValidity | a surface or card analogue is queried outside its validity box | 3 | nearest in-box point; the study or card that would extend it |
| FFOREST-REF-534 | SurfaceProvenanceMismatch | surface's FrankenSim rev or worker digest is not the locked one | 6 | re-run the study at the pin |
| FFOREST-REF-535 | WorkerClosureUndeclared | a kiln case has no declared sorption closure | 3 | declare the EMC adapter or GAB |
| FFOREST-REF-536 | WorkerUnavailable | the pin's worker binary is absent, or the exports fail `--locked` | 5 | build it, or use the recorded surface |
| FFOREST-REF-537 | UpstreamCardNotLanded | a caller names an upstream card not at the pin | 6 | the labelled downstream twin id |
| FFOREST-REF-538 | SpatialObservationInCard | a card row carries a plot or map-unit location | 3 | load it as a Landbase support or a Claim |
| FFOREST-REF-539 | CardRowMalformed | a consumed `material-tsv-v1` row fails grammar, unit or dimension parsing at the pin | 8 | names pack, line, field; fix upstream or use the twin |

### 32.12 Verbs and what an agent sees

| Verb | Milestone, kind | Flags | Returns |
|---|---|---|---|
| `fforest substrate card show` | M0, read | `<species> --property <name>`, `--json` | value, unit, basis, validity, class, source (bundle @ rev, line), twin status |
| `fforest substrate card explain` | M0, explain | `<species> --law WoodMoistureLaw` | `LawCompleteness` and the asks that would complete it |
| `fforest substrate card verify` | M0, read | `--pin <rev>` | GATE-CARD-01a result |
| `fforest substrate surface show` / `query` | M2, read | `<study> --at axis=value,…` | header and value, or 533 with the nearest in-box point |
| `fforest substrate ask list` | M0, read | `--repo frankensim` | §34.4 rows with status and fallback |
| `fforest substrate card contribute` | M1, prepare | `--prepare <pack>` | a patch under `outbox/upstream/frankensim/` |

An operating agent reads cards and queries surfaces; a builder agent may prepare a pack. No agent may push to
FrankenSim, edit the pinned cache or raise a downstream card's class.

### 32.13 Gates, bets and kills

| Gate | Check | Pass criterion | When |
|---|---|---|---|
| GATE-CARD-01a | offline BLAKE3 + grammar/bases over 35 species packs and the EMC bundle | 0 digest/parse errors; both GTR-190 Basic claims preserve 0.55. Sitka P12/Pg/Mp = 10800/8500 MPa/27% (`properties.tsv:49,61,64`); compare the unrounded Eq. 5-3 reference at 12, 18, 24% with rel. ≤ 10⁻¹²; display 10800.000, 9813.452, 8917.023 MPa. White ash: 103000 × (103000/66000)^(4/12) kPa, compare handbook 119500 within 50 kPa (`wood_moisture.rs:809–815`). Eq. 4-5/4-9 use similarly unrounded references. Planted 530/531/538/539; loblolly Eq. 5-3 → 532, Eq. 4-9 passes. | M0 |
| GATE-CARD-01b | parity with the worker build at the same pin | every consumed claim equals `fs-matdb-store` (value, unit, validity); Eq. 5-3 and 4-9 analogues equal fs-material on 10³ moisture points per complete species (rel. ≤ 10⁻¹²) | M2 |
| GATE-WORKER-01 | same-pin repeat, reader and held-out fit | identical CAS roots; §32.8 KAT outcomes; max_abs/RMS agree with independent residual recomputation; §18/§21 consumer gates set error limits before use | M2+ |
| GATE-FSIM-01 | simbridge admission (`cargo metadata` on both) | FrankenSim's asupersync equals main's; suite or stable toolchain; versioned sibling deps; Component v1 (v0 today) | M4 earliest |

- **BET-B1-3.** FrankenSim lands forestry P1/P3a packs. Falsifier: two submitted packs unlanded after 12 weeks each.
- **KILL-SUB-CARDS.** BET-B1-3 fires, or no pack has landed by M2 (BET-7 falsifier). Fallback: an all-downstream,
  format-identical corpus; asks stay open.
- **KILL-SUB-WORKER.** Two consecutive worker pins fail GATE-WORKER-01. Fallback: kiln and char surfaces fitted
  downstream from handbook data, Estimated.

### 32.14 OPEN and what it does not claim

| OPEN | Question | Owner | Deadline | Fail-closed default |
|---|---|---|---|---|
| OPEN-FSIM-CARDDATA | Does menu "card data" cover properties with no consumer law (P1, P2); will soil or fuels be matdb content (AS-04, P00 U6) | FrankenSim owner | M1 | downstream twins |
| OPEN-FSIM-EMC | Can fs-porous take the Eq. 4-5 card as its sorption closure by an adapter, without fitting GAB (R3 §11.2 A) | FrankenSim owner + worker builder | M2 | kiln surfaces declare the Eq. 4-5 card; cases without a closure refuse (535) |
| OPEN-CARD-STD | Licence posture for NDS, AWPA, APA and TAPPI tables (Appendix F) | owner | M3 | excluded |

No surface is a validated prediction (INV-WORKER-1). The plan assumes no pack is accepted and claims no physics
for growth, mortality, regeneration or allometry.

## 33. Public-data lane: sources, mirrors, licence tiers, confidentiality, validation corpora

### 33.1 What it owns and decisions served

The public-data lane owns ingestion, local mirroring, vintage freezing, licence and confidentiality enforcement,
quarantine parsing, dialect normalization, minimum validation corpus assembly (MVC-0/1/2), and prospective
public-resolver snapshotting across US and Canadian forest data (E003, E249–E294). Code for fetching, parsing,
geoprocessing, and compiling raw external sources lives in `fforest-ingest` and `fforest-geo` inside the isolated
`ingest/` workspace (PLAN_SPINE §S9, INV-P7). Persisted schema types (`DataSourceRecord`, `LicenceTier`, `LicenceSet`,
`OutcomeVintageRule`, `ValidationCorpusManifest`, `AnalogMillUniverse`; confidentiality is P4 §28.11's `Label`) live in
the S0 module `fforest-core::data_contract`, which both closures may path-depend on (P5A INV-SUB-1), so main-closure
crates read compiled corpora without linking `fsqlite =0.5.1` (H-B1-C, ADJ X2).

This subsystem serves four recurring decisions for agents and human principals:

1. **World seeding and analog compilation (SEED).** Grounds `Analog-SabinePine-01`, FS-1, and FS-2 (§5.1–5.2) from
   pinned MVC-0/1 spatial and synthesized mill layers (§33.8, App. E) without exposing coordinates, owner PII, or
   real-entity identities at runtime (IW-22, H-B1-F).
2. **Model admission and retrospective validation (CAL/VAL).** Supplies the pinned MVC-0/1 corpora (§33.8;
   E252–E254, E261, E264, E266, E273) to the remeasurement court (IW-02) and calibration gates.
3. **Forward-only real-world resolution (DRV/VAL, INV-P4).** Captures tamper-evident first-publication snapshots
   of the §33.9 resolver lanes (P2 §10.4; E263, E264, E268, E275, E289, E290–E292, C052, C057, C058, C060, C062,
   C100) for register-before-resolve scoring (IW-08, IW-09).
4. **Legal, licensing, and epistemic boundary control.** Enforces ADR-DATA-01, -05, -06 and -10 before any byte
   reaches a corpus or export.

**Verified 2025–2026 base rates shaping the lane (FACT / DIGEST):**

- **Federal data erosion is active, not hypothetical.** USDA's 2026-03-31 Forest Service restructuring exposes roughly
  one third of FIA staff across ~57 of 77 research facilities (E269); the IDS, VIIRS/MODIS, NHD, Billion-Dollar
  Disasters and GHGRP AA losses are on their App. E rows (E270–E275).
- **Free public data leaves six calibration ceilings (Falsifier (b), E256–E283):** see the Paywall Proxy table in §33.8
  (L3 max without MVC-2 private metrology).

### 33.2 Verdicts on method

Each verdict this part inherited (H-B5-A, H-B5-E, H-B1-F; IW-08, IW-22; X4; ADJ X4; canonical ledger in Appendix A.2
and Appendix B) is carried as the *Rejected* clause of the ADR it shaped (§33.3).

### 33.3 Decisions

- **ADR-DATA-01 — Four-tier licence firewall at ingest and export (DESIGN; E276–E283, R6 §4).** Every source enters
  through one `LicenceTier`: `T1PublicDomain`, `T2OpenAttribution`, `T3IsolatedOrFactsOnly`, or `T4Banned`. T4 is
  refused at constructor time (FFOREST-REF-251); T2 exports carry a machine-generated FMT-NOTICE-1 bundle; T3 copyleft
  software and copyrighted documents stay behind subprocess or facts-only boundaries and are never linked or
  redistributed raw; derived artifacts carry the `LicenceSet` union under joins (IW-22). *Why:* the free-data universe
  mixes federal public domain, attribution licences, copyrighted state PDFs, and paid series republished by extension
  offices (E276–E283); one tainted row (e.g., licensed TMS prices inside MS State or UADA reports, E281) makes every
  derived world unshippable, so taint must be a boundary type rather than a review step, and a union (not a max)
  preserves every required notice. *Rejected:* scraping paid-proxy extension PDFs, OSM ODbL roads, or GEE commercial
  exports (KILL: TMS taint E281, ODbL share-alike and GEE ToS E280); a binary public/private split (cannot express
  facts-only or subprocess-only isolation); inferring T1 from a `.gov` hostname (ignores third-party rights on agency
  pages, E279).
- **ADR-DATA-02 — TTPT + TX FIA as sole primary Southern anchor; LDAF as VAL-only (DESIGN; ADJ X4 #1, C100, E289).**
  East Texas Timber Price Trends (TTPT, bimonthly, `$/ton`) and Texas FIADB remeasured plots anchor the M0–M1 Southern
  wedge (`Analog-SabinePine-01`); Louisiana LDAF quarterly reports (`$/MBF Doyle`, `$/standard cord`) enter strictly as
  a VAL/plausibility stream with suppressed cells kept `KnowledgeState::Redacted`, native units unconverted (E234), and
  `OutcomeVintageRule` bound up front. *Why:* TTPT has a verified 46–72 d publication lag (median 50 d, C058) and
  matches the wedge's `$/ton` basis, whereas LDAF suppressed 40% (6/15) and 53% (8/15) of pine cells in Q1/Q2-2026 and
  retroactively revised Q1 pine sawtimber by −28% (C100, App. E.4), so co-anchoring on LDAF would inject missingness,
  revision drift, and a Doyle-to-ton conversion assumption into the wedge. *Rejected:* LDAF as co-equal Southern anchor
  (DOWNGRADE, X4 §3.2); public REIT 10-K/10-Q filings as primary calibration corpus (KILL as primary, H-B5-A: regional
  granularity, PU coverage 0/5; retained only as M2+ `REIT-MACRO-CHECK` in MVC-1).
- **ADR-DATA-03 — Per-domain calibration with release-epoch clustering (DESIGN; ADJ X4 #2, C052, C057, C059, C062,
  C066).** Scores are reported strictly per `(region, estimand, lane, baseline, window)` with release epochs as
  clusters; powered real-world skill gates inside 24 months run only on pooled multi-state FIA remeasured plot panels
  and WA DNR/BCTS public auctions, with eligibility and power thresholds owned by P2 §10. *Why:* Southern stumpage
  yields 10–11 TTPT periods in 24 months (`n_eff ≈ 12–50`, C059), which cannot power `δ < 0.35` fixed-n (P2 §10.5,
  PM-6), and pooling `≈ 290/yr` PNW/BC auctions into a Southern claim launders PNW bidding data into Southern prices
  (X4 §3.1); release-epoch clustering counts truly independent units. *Rejected:* dual-clock pooled PNW + South
  `n_eff ≥ 35` claim inside 12–18 months (KILL as pooled claim, H-B5-E: Southern epochs reach only 6–8 at M12, C100);
  unclustered fixed-n tests (overstate power under statewide shocks, C057).
- **ADR-DATA-04 — M0 Week-1 mirroring and pinned first-publication snapshots (DESIGN; E269–E275, C055–C056, C100).**
  The at-risk series of §33.8 are mirrored locally in M0 Week 1 with `content_sha256`, `terms_sha256`, canonical URL,
  and `RecordTime`; every M0–M4 forecast lane resolves against a hashed first-publication snapshot and logs later
  revisions separately (FFOREST-REF-270). *Why:* federal data infrastructure is eroding now (§33.1), and both FIADB
  (`GA_POP_EVAL` `MODIFIED_DATE` batches, C055) and Southern price series (TTPT fn. 4, LDAF −28%, C056, C100) revise
  published values, so resolving against a live URL would score forecasts against numbers that did not exist at
  registration (INV-P4). *Rejected:* unversioned live federal URLs in the gym loop (links vanish or silently revise;
  KILL, C056, E269, E275); final-revision resolution everywhere (moves targets after registration; permitted only per
  lane via `FinalRevisionAtHorizon` citing a publisher policy, §33.4).
- **ADR-DATA-05 — Statutory confidentiality and the de-fuzzing ban (DESIGN; E253, E278, E282, E293–E294).**
  `fforest-ingest` prohibits joins matching perturbed FIA coordinates to 3DEP lidar, NAIP, or parcel geometry
  (FFOREST-REF-252); `PLT_CN`-to-TreeMap joins stay internal to `ingest/`; exported worlds emit synthetic stands under
  `Analog-*` aliases with parcel owner PII stripped pre-staging (FFOREST-REF-265) and zero synthetic attribution to
  real companies or real Indigenous Nations (FFOREST-REF-266, E284). *Why:* 7 U.S.C. § 2276 bars disclosure of FIA/TPO
  data except in statistical form (E293; 16 U.S.C. § 1642(e) link is [U], OPEN-DATA-5), and public FIA coordinates are
  perturbed 0.5–1 mi with ~20% private plots swapped (E253) specifically to prevent re-identification. *Rejected:*
  "plot finder" joins to sharpen calibration (the statutory breach itself); exact FIA coordinates by agreement (outside
  M0–M4; OPEN-DATA-8 decides private MVC-2).
- **ADR-DATA-06 — Absence is not zero and observations are typed (DESIGN; E021, E255, E257, E270–E271).** Every
  `DataSourceRecord` declares `is_observation: bool` so modelled priors (TreeMap, BIGMAP, NIDRM, FSim, NTEMS, VDYP)
  never satisfy `Measured` claims (FFOREST-REF-256), and coverage holes emit `KnowledgeState::NotObservable` with
  coverage masks — never 0 (FFOREST-REF-254). *Why:* coverage holes are large and expanding (2025 IDS `< 25%` CA and
  stopped in the East, E270; GEDI stops at `51.6°N`, E271; sparse SSURGO `forprod`, E257), and coercing gaps to zero
  or treating imputed pixels as measurements silently corrupts downstream fits. *Rejected:* zero-filling unflown
  extents (biases hazard to zero); single TreeMap pixels as stand observations (FFOREST-REF-255).
- **ADR-DATA-07 — Oracle-lane Landbase by Month 2; `fforest-geo` off the M0 gate (DESIGN; ADJ X4 #7, ADJ X2, C097).**
  First MVC-0 Landbases compile through an isolated external GIS lane (T3, marked `Transferred`, never gate-eligible
  for area certification, FFOREST-REF-259; subprocess failure refuses via FFOREST-REF-553) by Month 2, staged to
  `staging/` for mirror promotion (§30.5). MVC-0 includes 3DEP 30 m/10 m DEM terrain (P3A §13 step 6); `fforest-geo`
  matures in `ingest/` and 3DEP lidar / 1 m DEM / CHM defer to MVC-1 (M2), with MVC-0 using a synthetic cruise obs
  model. *Why:* the M0–M1 wedge holds 20–30 strata × 3–5 mills (`≤ 25` haul cells), while CHM requires LAS/LAZ tooling
  (PM-3), so putting pure-Rust raster readers on M0 would stall the kernel loop on GIS plumbing. *Rejected:* pure-Rust
  `fforest-geo` + 3DEP CHM/lidar on the M0 critical path (DOWNGRADE, H-B1-F, X4 §3.5); external pure-Rust geo crates
  as main dependencies (H-B1-D, KILL narrowed).
- **ADR-DATA-08 — FVS is an offline Oracle; the Rust lift is the truth member (DESIGN; C009–C010, ADJ X7 #5/#9, P3A
  ADR-GROW-11).** FVS (US public domain, tag `2027.1.1` / `5315d09e`, App. E.6/F.1) runs strictly as a pinned Linux
  subprocess Oracle outside every Cargo graph for fixtures and parity (P3A GATE-GROW-ORACLE-01; subprocess failure
  refuses via FFOREST-REF-553); the truth-member rule is P3A ADR-GROW-11's. The data lane supplies pinned FVS
  inputs/outputs and owns
  no growth gate. *Why:* FVS is offline-only and too slow for the gym inner loop (X4 §3.6), while the Rust lift is
  action-responsive and deterministic under INV-P5. *Rejected:* calling FVS-SN directly in the gym hot loop (KILL,
  X4 §3.6); promoting a surrogate as primary truth member (only via KILL-GROW-LIFT).
- **ADR-DATA-09 — Quarantine on import and a dialect registry (DESIGN; B7 §6.7, INV-P2).** All inbound files pass
  `ImportQuarantineRegion` in `fforest-ingest` using bounded pure-Rust parsers, a `registries/dialects.toml` row
  (FMT-DIALECT-1, §33.4),
  `Untrusted<Text>` wrappers, and a zero-drop row-conserving `QuarantineReport` (FFOREST-REF-260, 261). *Why:*
  external CSVs, PDFs, and partner exports are the cheapest vector for prompt injection and silent unit/log-rule
  corruption (B7 §6.7), and explicit dialect rows make every parse reproducible and auditable. *Rejected:*
  header-based schema/unit inference (guesses bases); parsers that skip malformed rows (silent drops).
- **ADR-DATA-10 — Zero silent stand-ins and strict synthetic partition (DESIGN; E066).** Missing registered files
  refuse with FFOREST-REF-267 (exit 8) and digest mismatches refuse with P2 FFOREST-REF-218 (exit 8), naming every
  affected path; every synthetic fixture carries an unremovable `synthetic: true` bit disqualified from real-data
  gates (FFOREST-REF-259). *Why:* `franken_mining` suffered silent stand-in fallbacks (E066) whose synthetic numbers
  became indistinguishable from real evidence once folded into scores. *Rejected:* silent fallback to synthetic
  defaults (false proof); removable or optional synthetic flags (easy laundering).

### 33.4 Types and interfaces

S0 data-contract types hold no `fsqlite` or `asupersync` type (INV-P7, B1 P-4); crate homes are §33.1's.

```rust
// DESIGN — persisted S0 types in fforest-core::data_contract (FMT-DATASRC-1, FMT-CORPUS-1)
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LicenceTier {
    /// T1: U.S. Federal public domain (17 U.S.C. § 105) or CC0; redistributable verbatim.
    T1PublicDomain,
    /// T2: Open attribution (CC BY 4.0, OGL-Canada 2.0, OGL-BC/AB/ON, StatCan Open, Copernicus).
    /// Export requires machine-generated NOTICE entry and change indication.
    T2OpenAttribution { licence_id: String, required_notice: String, change_note_required: bool },
    /// T3: Subprocess-isolated copyleft (GPL), ministry use policy (TIPSY), copyrighted PDFs
    /// (CAR/ACR/Verra/state reports, facts-only), SEC/SEDAR filings, or PII-stripped state parcels.
    T3IsolatedOrFactsOnly { boundary: IsolationBoundary, max_verbatim_bytes: usize },
    /// T4: Permanently banned from ingest, fitting, calibration, and export (FFOREST-REF-251).
    T4Banned { reason: BanReason },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum LicenceTierKey { T1, T2, T3, T4 } // LicenceTier without payload; Ord, so LicenceSet is a BTreeSet

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NoticeEntry { pub source_id: String, pub licence_id: String, pub text: String, pub change_note: Option<String> }

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LicenceSet { pub tiers: BTreeSet<LicenceTierKey>, pub notices: Vec<NoticeEntry> } // join = union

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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OutcomeVintageRule {
    FirstPublicationHashed,                // Default for all M0–M4 lanes: resolves on first hashed snapshot (C056, C100)
    FinalRevisionAtHorizon { lag_days: u32 }, // Only on a resolvers.toml row citing the publisher's revision policy
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MvcTier { Mvc0Wedge, Mvc1DualRegion, Mvc2PrivateMetrology }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cadence { Monthly, Bimonthly, Quarterly, Annual }

#[derive(Clone, Debug)]
pub struct DataSourceRecord {
    pub source_id: String,                 // <publisher>.<series>[.<region>].<vintage>: "usfs.fiadb.tx.2026q4",
                                           // "tamu.ttpt.2026_07_08", "ldaf.quarterly.2026q1"; `--source` takes the
                                           // key without the vintage ("ldaf.quarterly"), which sources.toml rows use
    pub canonical_url: String,             // Verified endpoint; never an ad-hoc mirror
    pub retrieved: RecordTime,             // P2 §8 record time of the fetch (E030)
    pub content_sha256: [u8; 32],          // Checked on every open (else P2 FFOREST-REF-218)
    pub terms_url: String,
    pub terms_sha256: [u8; 32],            // Terms-of-Use digest snapshotted at ingest (R6 §4 #15)
    pub vintage_tag: String,               // e.g. "EVALID=482023", "LF2025-CONUS-Final", "RDS-2026-0038"
    pub is_observation: bool,              // true = FIADB/MTBS/TTPT/WA-DNR; false = TreeMap/FSim/VDYP
    pub coverage_mask_ref: Option<[u8; 32]>, // Mandatory for IDS, GEDI, SSURGO forprod, NAIP
    pub licence: LicenceTier,              // Exactly one tier per source_id (Appendix E.1)
    pub confidentiality: Label,            // P4 §28.11: statutory (FiaTpoProtected, ParcelPiiStripped, RealEntityAnalog), ocap, walls
    pub mvc_tier: MvcTier,
    pub dialect_id: String,                // Row in registries/dialects.toml (FMT-DIALECT-1)
}

#[derive(Clone, Debug)]
pub struct MirrorReceipt {                 // FMT-DATASRC-1; written by `fforest data mirror` (fforest-mirror role)
    pub source_id: String, pub tool: String /* FF-ORA row */, pub argv: Vec<String>, pub http_status: u16,
    pub headers_sha256: [u8; 32], pub body_bytes: u64, pub content_sha256: [u8; 32], pub terms_sha256: [u8; 32],
    pub members: Vec<(String, [u8; 32])> /* archive members */, pub retrieved: RecordTime,
}

#[derive(Clone, Debug)]
pub struct ResolverSourceSpec {            // Data side of a P2 §10.4 lane; P2 owns baselines, power & eligibility
    pub stream_id: String,                 // "tx.ttpt.pine_saw" | "ga.fia.plot_grm" | "wa.dnr.auction"
    pub region_domain: String,             // Per-domain reporting key; cross-domain pooling banned
    pub cluster_unit: String,              // "release_epoch" | "county_panel" | "business_area_quarter"
    pub unit_basis: String,                // Explicit Qty basis (e.g. "USD/green_short_ton", "USD/MBF_Doyle")
    pub outcome_vintage_rule: OutcomeVintageRule,
    pub expected_lag_days: (u32, u32),     // Verified min/max lag window (C052, C058, C060)
    pub cadence: Cadence,
    pub prior_rho: Option<(f64, f64)>,     // ICC range, ASSUMED until P2 §10 measures ρ̂
}

pub struct DataLaneProvenance { // FMT-ENV-1 keys in this order
    pub synthetic: bool, pub mvc_tier: Option<MvcTier>, pub license_ceiling: Option<LicenceTierKey>,
    pub confidentiality_join: Label, pub notice_digest: Option<Digest32> /* SHA-256 */,
    pub coverage_gaps: Vec<Digest32>,
}
pub struct ValidationCorpusManifest { // FMT-CORPUS-1; S0
    pub corpus_id: String, pub tier: MvcTier, pub synthetic: bool,
    pub sources: Vec<DataSourceRecord>, pub licences: LicenceSet, pub notice_bundle_sha256: Option<Digest32>,
    pub compiled_landbase_digests: Vec<Digest32>, pub analog_mill_universe: Option<Digest32>,
}
// Ingest only
pub struct QuarantineReport {
    pub source_id: String, pub dialect_id: String, pub rows_read: u64, pub rows_emitted: u64,
    pub rows_redacted: u64, pub rows_not_observable: u64, pub rows_dropped: u64,
    pub pii_tokens_detected: u64, pub cas_digest: Digest32, pub stderr_digest: Option<Digest32>,
}
```

**Persisted format registry (DESIGN):** FMT-DATASRC-1 (`DataSourceRecord` + `MirrorReceipt` JSON/TOML), FMT-CORPUS-1
(`ValidationCorpusManifest` with `synthetic` bit and `notice_bundle_sha256`), FMT-NOTICE-1 (machine-generated
per-export `NOTICE.txt` + JSON attribution map), FMT-DIALECT-1 (`registries/dialects.toml` column-to-`Qty` contract),
FMT-MILLEVT-1 (`registries/mill_events.toml`, §33.8), and FMT-MILLU-1 (`AnalogMillUniverse` crossing, §33.8).

FMT-DIALECT-1 rows bind dialect id, source, vendor/version, container, source columns, measurand and support,
CRS/time zone where applicable, absence tokens and PII strip roles. Bind before parse (260). Partition logically
parsed input records once into emitted, redacted or not observable; malformed records retain their position and
refuse 261 before publication. PDF/GIS oracle outputs keep original and conversion digests. FMT-NOTICE-1 sorts
by (source_id, licence_id, text, change_note) and deduplicates identical entries; UTF-8 LF and canonical JSON map
carry source, attribution, licence URL, terms digest and change note. Missing mandatory facts-only bounds hold
raw export (264). Persist the input source ids/terms for every joined licence, including T3.

### 33.5 Invariants and guards

- **INV-DATA-1.** Derived artifacts inherit the join of input `LicenceTier` (`LicenceSet` union) and `Label` (P4
  §28.11); `T4Banned` is absorbing (G-DATA-LIC).
- **INV-DATA-2.** Reject any recovery join from FIA plot ids/perturbed positions to fine external locations
  (252); enforce P2 120 separately for general resolution. Every protected source has restricted raw custody.
  Strip dialect-tagged identifier, owner and location fields before staging. Scan normalized emitted text and
  aliases against the private dictionary of exact multiword names and registered ids, plus standalone
  address/coordinate fields; preserve only hit counts and redacted row ids. Uncertain matches hold staging.
  Parcel residue → 265, real-entity disclosure → 266; neither envelope includes protected tokens.
- **INV-DATA-3.** Every T2 export carries FMT-NOTICE-1; every mirror entry records `content_sha256` and `terms_sha256`
  (G-DATA-LIC).
- **INV-DATA-4.** Missing coverage and suppressed cells stay `NotObservable`/`Redacted` with masks (G-DATA-ABS);
  `is_observation == false` priors never satisfy `Measured` (G-DATA-OBS).
- **INV-DATA-5.** FIADB queries pin one `EVALID`; resolutions bind `OutcomeVintageRule` to a hashed snapshot
  (G-DATA-VINT).
- **INV-DATA-6.** Zero silent stand-ins (FFOREST-REF-267 / P2 FFOREST-REF-218); `synthetic == true` manifests fail
  real-data gates (G-DATA-SYNTH).
- **INV-DATA-7 (Selection-sealed holdouts, INV-P1).** The *selection* of held-out units, generator seeds, and
  confirmation-world parameters derived from public corpora reside under `fforest-sealer`, whereas underlying public
  values are integrity-pinned, not secret. A public-data gate is therefore valid only when prospective
  (register-before-resolve, P2 §10) or scoring sealed generator worlds with held-out lineage (ADR-GYM-10). Network
  egress for confirmation sessions is OPEN-DATA-9.
- **INV-DATA-8.** `QuarantineReport.rows_dropped == 0` with `rows_read == rows_emitted + rows_redacted +
  rows_not_observable + rows_dropped`, dialects registered, free text in `Untrusted<Text>` (G-DATA-QUAR, INV-AUTH-8).
- **INV-DATA-9 (Non-agent mirror writers, INV-P4).** `mirror/`, `exchange/`, and resolver snapshots are written only by
  the `fforest-mirror` role (human-run job or non-agent OS user). Agents stage compiled artifacts under `staging/` and
  have read-only access to `mirror/` and `exchange/`, so agents can never write what main trusts or outcomes they are
  scored against (P2 §10.6, P5A §30.5).

Each guard blocks the §33.6 triggers of its codes (exits there): G-DATA-LIC 251, 253, 264; G-DATA-CONF 252, 265,
266, and a missing OCAP token is P3C FFOREST-REF-410 (exit 7); G-DATA-ABS 254; G-DATA-OBS 255, 256; G-DATA-VINT
257, 258, 270, and mixed NSVB editions are P2 113; G-DATA-SYNTH 259; G-DATA-QUAR 260, 261, and basis pooling is
P2 105/106. Fixture `quarantine_one_each` has one emitted, one Redacted and one NotObservable row; planted loss
returns 261.

### 33.6 Refusals

Data-lane sub-block 250–299 plus 553 (spine §S10; retired 551/552/554/263 mapped in PART-REGISTERS; unit/log-rule
pooling is P2 105/106; digest mismatch is P2 218; lane power is P2 226). Every `fix_cmd` below is executable by the
receiving role; where an `admin` or `owner` action is needed, `fix_hint` states `requires_input` naming that role.

| Code | Name | Exit | Trigger | `fix_cmd` (caller-eligible) / `fix_hint` |
|---|---|---|---|---|
| FFOREST-REF-251 | `BannedSourceT4` | 7 | `T4Banned` paid, TMS-republished, ODbL, GEE, or SK SFVI source. | `fforest data catalog --proxy-for <source>` / use T1–T3 proxy |
| FFOREST-REF-252 | `StatutoryConfidentialityJoin` | 7 | FIA de-fuzz (`PLT_CN` to 3DEP/NAIP/parcel/pixel), TPO mill inversion, or NWOS microdata (7 U.S.C. § 2276). Non-recovery sub-radius joins are P2 120. | null / aggregate to analog stand or county; drop `PLT_CN` join |
| FFOREST-REF-253 | MissingAttributionOrTermsHash | 7 | Missing terms digest or missing/stale verified T2 NOTICE for export. | `fforest data notice --corpus <id>` / retain terms snapshot |
| FFOREST-REF-254 | `AbsenceCoercedToZero` | 3 | Unflown IDS extent, GEDI `> 51.6°N`, missing SSURGO `forprod`, or LDAF `*` coerced to 0. | `fforest data corpus audit --manifest <p> --check-gaps` / emit `NotObservable`/`Redacted` with mask |
| FFOREST-REF-255 | `SinglePixelImputationClaim` | 3 | TreeMap 30 m single pixel treated as observed stand truth (E255). | null / aggregate imputed plots over stand polygon, tag `Modelled` |
| FFOREST-REF-256 | `ModelPriorAsObservation` | 3 | `is_observation = false` source (TreeMap, FSim, NIDRM, VDYP, NTEMS) promoted to `Measured`. | `fforest data catalog --role observation` / re-bind to observation source |
| FFOREST-REF-257 | `FiaEvalidAggregationError` | 3 | FIADB query omits `EVALID` or sums tree rows across `EVALID`s (E254). | `fforest data corpus audit --manifest <p> --check-evalid` / pin one `EVALID` |
| FFOREST-REF-258 | `SnapshotUnpinned` | 6 | Resolution or `FiaPairCorpus` lacks pinned `snapshot_sha256` (absorbs P2 227, P3A 713). | `fforest data resolver list --domain <r>` / `requires_input`: `fforest-mirror` runs `data resolver snapshot --stream <id>` or pins `POP_EVAL` in `sources.toml` |
| FFOREST-REF-259 | `SyntheticFixtureInRealGate` | 8 | `synthetic: true` corpus or `Transferred` oracle-lane Landbase passed to real-data or certification gate. | `fforest data verify --corpus <id>` / pass certified non-synthetic MVC-0/1/2 manifest |
| FFOREST-REF-260 | `UnregisteredDialect` | 3 | Inbound CSV/PDF/GeoPackage/LAS lacks a `registries/dialects.toml` row. | `fforest field dialect list` / propose dialect row (`field dialect propose`) |
| FFOREST-REF-261 | `QuarantineRowDrop` | 8 | `rows_dropped > 0` or row-conservation identity fails (`rows_read != emitted + redacted + not_observable + dropped`). | `fforest data quarantine --file <p> --dialect <id> --source <id>` / fix dialect row |
| FFOREST-REF-262 | `CrossDomainCalibrationPool` | 3 | Calibration pools distinct regions/domains (e.g., WA DNR into Southern stumpage, ADJ X4 #2). | `fforest data resolver list --domain <r>` / report per `(region_domain, estimand, lane)` (check power in P2 §10.9 `forecast lanes`) |
| FFOREST-REF-264 | `T3BoundaryBreach` | 7 | In-process GPL/TIPSY link or raw copyrighted T3 PDF/filing bytes in export. | `fforest data license-check --corpus <id>` / run out-of-process or export `Claim` facts only |
| FFOREST-REF-265 | `ParcelPiiUnstripped` | 7 | Owner name or address token survived quarantine residual scan (E282). | `fforest data quarantine --file <p> --dialect <id> --source <id>` / fix parcel strip columns |
| FFOREST-REF-266 | `RealEntityAttribution` | 7 | Synthetic artifact or `AnalogMillUniverse` names a real company or real Nation (absorbs P3C 411, E284). | null / replace with registered `Analog-*` alias |
| FFOREST-REF-267 | `MissingRegisteredArtifact` | 8 | Registered mirror file or corpus member absent from CAS (blocks silent stand-in, E066; tamper is P2 218). | `fforest data verify --corpus <id>` / `requires_input`: `fforest-mirror` runs `data mirror --source <id>` or restores CAS object |
| FFOREST-REF-268 | `ResolverEndpointUnavailable` | 5 | Scheduled public resolver fetch failed or timed out (`retryable=true`). | `fforest data resolver list --domain <r>` / log missed-release event; check KILL-DATA-01/02 |
| FFOREST-REF-269 | `RiderConditionUnmet` | 7 | Release omits/alters `asupersync/LICENSE:12–62` or targets off `registries/distribution_targets.toml` (P5A §30.7). | `fforest doctor --json` / `requires_input`: owner ships rider unmodified and signs `distribution_targets.toml` |
| FFOREST-REF-270 | `VintageRevisionConflict` | 6 | Retroactive source revision conflicts with bound `OutcomeVintageRule` (`stale_refs`, C056). | `fforest data resolver list --domain <r>` / resolve on bound `snapshot_sha256`; log revision separately |
| FFOREST-REF-271 | `MillUniverseNotConserved` | 8 | §33.8 step 4: receipt residual, published CBP count cap, or uncovered positive mass. | `fforest data verify --corpus <id>` / repair frame or input basis; preserve the failed audit |
| FFOREST-REF-553 | `OracleLanePreprocessorFailure` | 5 | M0–M2 external GIS oracle preprocessor or FVS-SN subprocess exited non-zero or timed out (`retryable=true`). | `fforest doctor --json` / inspect stderr digest in `QuarantineReport` & verify pinned container hash |

### 33.7 Agent surface and verbs

Data verbs emit FMT-ENV-1 (P2 §11.4). Compute provenance from admitted input ancestry: OR synthetic, highest
MVC tier present, max licence tier for display, §28.11 Label join, sorted unique authorized gap-mask digests.
Null tier and notice plus empty gaps represent no data. T2 requires a verified notice SHA-256 even in a T2+T3
join; absence returns 253 before export. A refused result exposes only metadata permitted by §28.11.
Empty data always has decision_grade=false. Fixture: T2+T3 retains both policies and the notice; withholding a
restricted mask exposes no digest; empty produces no grade. Fallbacks bind their actual provenance and ceiling.

| Verb | Milestone | Kind / Runs as | Key flags | What an agent sees / returns |
|---|---|---|---|---|
| `fforest data catalog` | M0 | `read` (agent) | `--region`, `--role`, `--tier`, `--proxy-for <paid>` | Filtered `registries/sources.toml` entries with vintage, `is_observation`, licence tier, paywall proxy mapping, and known gotchas. |
| `fforest data mirror` | M0 | `admin`, `fforest-mirror` (`mcp.excluded`) | `--manifest <toml>`, `--source <id>`, `--verify-only` | Verify exact publisher identity and allowlisted redirects, then record content/terms SHA-256. SEC's declared User-Agent and aggregate ≤10 requests/s (App. E.7); redact secrets from HTTP receipt fields. |
| `fforest data verify` | M0 | `read` (agent) | `--corpus <id>`, `--perturb-check` | Verifies every `content_sha256` and `terms_sha256`; `--perturb-check` flips one byte of a scratch copy (expects P2 218) and hides one member (expects FFOREST-REF-267). |
| `fforest data license-check` | M0 | `read` (agent) | `--corpus <id>`, `--export-path <p>` | Runs G-DATA-LIC, G-DATA-CONF, G-DATA-SYNTH, and PII/de-fuzz scans; returns pass receipt or typed FFOREST-REF-251..253, 264..266. |
| `fforest data notice` | M0 | `read` (agent) | `--corpus <id>`, `--out <dir>` | Generates deterministic FMT-NOTICE-1 attribution bundle for all T2 inputs (CC BY 4.0, OGL-*, Copernicus). |
| `fforest data quarantine` | M0 | `prepare` (agent) | `--file <p>`, `--dialect <id>`, `--source <id>`, `[--dry-run]` | Runs `ImportQuarantineRegion`, strips PII, wraps free text in `Untrusted<Text>`, emits `QuarantineReport` (`rows_dropped == 0` and row-conservation identity). |
| `fforest data corpus build` | M0 | `prepare`, `async_job` (agent) | `--tier mvc0\|mvc1\|mvc2`, `--out <manifest>`, `[--wait 30s\|--async]` | Compiles pinned sources into `ValidationCorpusManifest` (FMT-CORPUS-1), `AnalogMillUniverse` (FMT-MILLU-1), and Landbase build under `staging/<format-id>/<blake3>/`; main reads them only after `fforest-mirror` runs `fforest data exchange promote` (§30.5). |
| `fforest data corpus audit` | M0 | `read` (agent) | `--manifest <p>`, `--check-evalid`, `--check-gaps` | Audits FIADB `EVALID` isolation, absence masks (G-DATA-ABS), observation flags (G-DATA-OBS), and `synthetic` bit. |
| `fforest data resolver list` | M0 | `read` (agent) | `--domain <region>` | Lists `ResolverSourceSpec` rows (cadence, lag bounds, vintage rule, cluster unit, unit basis). Power, `n_req`, and eligibility live in P2 §10.9 (`forecast lanes`). |
| `fforest data resolver snapshot` | M0 | `admin`, `fforest-mirror` (`mcp.excluded`) | `--stream <id>`, `--anchor <rfc3161\|git>` | Captures publisher bytes and witness/mirror receipts; stages FMT-SNAP-1 for promotion. Main imports the receipt as described below. |

Data-lane `registries/*.toml` contributions (`sources.toml`, `dialects.toml`, `resolvers.toml`, `m0_week1_mirror.toml`,
`mill_events.toml` [FMT-MILLEVT-1], `mirror_identity.toml`) are indexed in **Appendix H.1** (Appendix E is generated
from `sources.toml`, never the reverse).

**What an agent may and may not do (INV-P1, INV-P4, INV-AUTH-9, INV-DATA-9):**

- **May:** Inspect `catalog`, `data resolver list`, `ValidationCorpusManifest`, `QuarantineReport`, and aggregated `Claim`
  outputs; propose new `dialects.toml` rows or quarantined `Assertion` parses; trigger `data verify`, `license-check`,
  and `notice` checks; request a mirror, snapshot, or `data exchange promote` run (logged for `fforest-mirror`); run
  `data corpus build` to `staging/` in Sim or Replay.
- **May not:** Run `data mirror`, `data resolver snapshot`, or `data exchange promote`, or write under `mirror/` or `exchange/`
  (P4 FFOREST-REF-330); bypass `T4Banned` refusals; run `PLT_CN`-to-pixel/lidar/NAIP joins; access unstripped parcel
  PII; read held-out selections or sealed-world seeds under `fforest-sealer` (INV-P1); overwrite a pinned vintage
  snapshot; or promote a `synthetic: true` artifact or `Assertion` parse into `Measured`/`ModelledCalibrated` without
  deterministic reconciliation or human adoption.

### 33.8 At-risk mirrors, validation corpora (MVC-0/1/2), paywall proxies, and AnalogMillUniverse

**Week-1 mirror (ADR-DATA-04).** The mirror role runs `data mirror --manifest registries/m0_week1_mirror.toml`
for FIADB/POP_EVAL (TX, LA, AL, MS, GA, OR, WA), GHGRP AA, Treesearch and ≥2 loblolly RDA trials, TreeMap,
TPO and IDS with extents, LANDFIRE/LCMS plus wedge SSURGO, TTPT, LDAF, WA DNR, BCTS, BC IAM and MVC-0 drivers.
Mark unavailable issues pending with
268 and hold dependent gates. Keep T3 raw files in protected mirror custody.

**Minimum Validation Corpora (MVC-0/1/2; ADJ X4 #1, #7, #8):**

| Tier (Milestone) | Pinned Datasets Included (metadata/gotchas: App. E.2–E.6) | Licence Tiers | Role & Resolution Scope | Epistemic Ceiling |
|---|---|---|---|---|
| **MVC-0** *(M0–M1, Wedge 1)* | FIADB (`TX,LA,MS,AL`, pinned `EVALID`, `STDORGCD=1/0`), USFS RDA (≥ 2 trials), TreeMap 2023, 3DEP 30 m/10 m DEM (ADR-DATA-07), USFS ECOMAP 2007 (`EcoUnitCode`), SSURGO `forprod`, LF 2025 CONUS Final, LCMS v2025-11, TIGER/Line + EDW roads, TTPT, LDAF, TPO receipts, EPA FRS/ECHO/GHGRP, EIA-63C, CBP, DOE BT23, Treesearch, BLS QCEW/OEWS, EIA PADD 3 diesel, WA DNR, BCTS, BC 2026 IAM, Daymet V4 R1, PRISM 800 m, BLS `WPU0811` & Census NRC (FRED cross-check), FPA-FOD, Forest ownership 2017, TFS Harvest Trends, TX/LA tax tables; `M-FVS-SN` Rust lift + offline FVS Oracle (ADR-DATA-08). | T1, T2, T3 (0 T4) | Retrospective: `C >= 30` TX/LA county clusters + Gulf South (`TX,LA,MS,AL`) holdout (GATE-GROW-HOLDOUT-01) + RDA trials (tests BET-DATA-1). Prospective: per-domain lanes starting M0 (§33.9, P2 §10.4). | See Paywall Proxy table below (L3 max). |
| **MVC-1** *(M2 FS-1; M3 FS-2)* | Adds 3DEP lidar (COPC), 1 m DEM & CHM, FIADB (`GA,OR,WA`), MTBS, WRC FSim, HURDAT2, Storm Events, USDM, NTAD, HLS v2.0, Sentinel-1/2, GEDI (`<= 51.6°N` mask), BC (VRI 2024 R1, BEC/SIBEC, RESULTS, Cutblocks, LidarBC, Coast 2026 IAM, primary mill list [U]), CanLaD v1.1, SCANFI v2, NBAC, BBER OR/WA mills, EDGAR/SEDAR+ (`REIT-MACRO-CHECK`), FR AD/CVD & Sec 232. | T1, T2, T3 (0 T4) | Full FS-1 (100k ac) spatial & catastrophe backbone (1984–2025 blocks, ADJ X6), PNW/BC hindcasts, annual disturbance monitors, M2+ REIT macro check. | See Paywall Proxy table below (L3 max). |
| **MVC-2** *(M4, Contingent Private)* | Optional partner cruises, scale-ticket pairs and mill recovery logs under §28.11. | Tenant-private permissions; T4 remains excluded from all MVC tiers. | L4 review only for covered metrology strata and an independent holdout. | L3 when OPEN-DATA-8 remains open. |

**Paywall Proxy Ledger and Honest Open-Data Calibration Ceilings (Falsifier (b), E256–E283, R6 §3):**

| Paid / Restricted Source (T4) | Free Public Proxy (MVC-0/1) | Honest Open-Data Epistemic Cap (L3 max) |
|---|---|---|
| **Timber Mart-South** (South stumpage) | East TX TTPT (primary), LA LDAF (VAL), FIA/TPO, WY/RYN 10-K check (M2+). | `ModelledCalibrated` on TX TTPT (descriptive inside 24 mo); `Estimated` outside TX. |
| **Forest2Market** (delivered logs & haul) | Bottom-up: stumpage + BC IAM / BT23 / Treesearch / QCEW / EIA diesel. | `ModelledUncalibrated` (`±25%` UU band); no free Southern delivered-log series. |
| **Random Lengths / FEA / RISI** | FRED `WPU0811`, pulp/panel PPIs, public issuer filings, AB dues / ON residual value. | `ModelledCalibrated` on index; `Estimated` on item-level grade spreads. |
| **Forisk / Fastmarkets Mill DB** | `AnalogMillUniverse` below (EPA FRS/ECHO/GHGRP, EIA-63C, CBP, BBER, TPO, `mill_events.toml`). | `Estimated` / `Assumed` (analog mills only; zero private BF recovery logs). |
| **NCREIF / Regrid** (deals & parcels) | SEC deal proxies, state trust sales, Forest Legacy, PII-stripped state parcels. | `Estimated` / `Indeterminate` on local HBU & transaction comps. |
| **PTAEDA4 & Coop Trials** | FIA-calibrated `M-FVS-SN`, USFS RDA trials, 3-PG (T3). | `ModelledCalibrated` inside FIA/RDA box; `Estimated` on unstudied genetics/fert. |
| **Exact FIA / Private Cruises / CME** | Perturbed FIA + TreeMap aggregates; synthetic cruise obs (MVC-0) / 3DEP (MVC-1). | Aggregate-only; L4 Validated strictly deferred to contingent MVC-2. |

**AnalogMillUniverse (§18 and §19.3).** Ingest builds one artifact per wedge and as-of date. S0
`fforest-core::data_contract` owns these wire types. Main projects them to §19.9, keeping the cell, reported
capacity and evidence. M0 has no economic-capacity rule; §18 supplies it downstream at M2.

```rust
pub enum MillJurisdiction { Us([u8; 2]), Canada([u8; 2]) } // uppercase postal codes
pub enum MillEventKind { Open, Close, Curtail, Resume }
pub struct AnalogMillNode { pub id: String, pub kind: ProductClass, pub haul_cell: CellId,
    pub practical: ExactQty, pub nameplate: ExactQty, pub capacity_class: EvidenceClass,
    pub opened_at: Option<ForestTime>, pub residue_outlets: Vec<String> }
pub struct AnalogMillEvent { pub node: String, pub kind: MillEventKind, pub at: ForestTime,
    pub notice_days: u32, pub shifts: Option<u8>, pub end: Option<ForestTime>, pub evidence: Digest32 }
pub struct AnalogMillUniverse { pub version: u16, pub id: String, pub wedge: String, pub as_of: ForestTime,
    pub nodes: Vec<AnalogMillNode>, pub events: Vec<AnalogMillEvent>, pub sources: LicenceSet, pub label: Label }
```

1. Frame FRS/ECHO NAICS 321113, 321212, 321219 and 3221 [U: pin NAICS 2022 crosswalk], plus EIA-63C pellet
   plants. Join/dedupe on the registered protected facility crosswalk and allocate across the whole receiving
   state before filtering by §19.3 haul radius. Admit BC/BBER additions only with a matched regional receipt
   total, unit and reference year. Missing opening date → None; no residue edge without an admitted destination.
2. FMT-MILLEVT-1 (`registries/mill_events.toml`): `[[event]]` holds private facility key, kind, effective date,
   document date, receipt SHA-256, and optional positive shifts and end date greater than effective date. Dates use §8
   ISO date strings. Require primary WARN, SEC 8-K or issuer notice; reject unknown keys, contradictory same-date
   events or invalid bindings with 260. Sort by date then key; apply events through as-of, emit later events only for
   retained aliases. Future openings join at effective time and require a separately bound capacity card.
3. Allocate state × product **mill receipts** (exclude residues and origin-side production) in their native
   exact quantity basis using EIA-63C or GHGRP AA weights only with complete positive same-year coverage.
   Otherwise use equal weights, Assumed. Allocate integer quanta by largest remainder, ties by private key.
   The result is an Estimated/Assumed practical proxy. Nameplate equals practical, tagged Assumed.
4. On the complete frame, require |allocated−receipts| ≤ 0.001 × receipts, zero allocated at zero receipts, and a
   nonempty frame for positive receipts. Compare exact county CBP establishment counts only for aligned
   year/NAICS/support. For Redacted or absent counts, use an independently published like-for-like upper bound if
   available; otherwise record the county FIPS in the private audit and check the comparable state count. If that
   count is also unavailable, retain Unknown coverage and lower the capacity class to Assumed. An excess or
   conservation failure is 271. Store expected and allocated ExactQty, basis, scope and reasons in the ingest-only
   audit. Group rows are keyed by (MillJurisdiction, ProductClass, reference year); each binds observed/allocated
   ExactQty, sorted missing/redacted county FIPS (five digit strings), source SHA-256s and verified/unknown count-cap
   state. Main receives the audit disposition, not the keys.
5. Select five reachable mills by capacity then stable private key; replace the last selection with the largest
   reachable pulp/pellet outlet when none was selected. Alias by rank within the universe; use only sealed synthetic
   haul cells and Philox rank keys under INV-DATA-7. Draw equal arms uniformly on the §33.11 split band (E[u] = 1; no
   draw within ±2%). Release only after §33.5 residual identity scan (266) and OPEN-DATA-10's same-cell candidate
   check.
6. FMT-MILLU-1 is the version-1 §12.4 canonical JSON payload in FMT-CAS-1; sort nodes by alias, events by date,
   alias and kind. No private crosswalk, exact locations or unperturbed facility allocations cross. The public
   manifest binds the promoted digest. Fixture `mill_universe_2county`: one closed mill drops; 1.00/0.60 M t/yr
   receipts allocate 0.50/0.50/0.60 before perturbation. A suppressed county passes under a valid state cap;
   state cap breach and removal of a nonzero allocated row before step 4 each return 271. Three aliases promote
   and read in main; a planted real name returns 266. No fixture evidences production anonymity.

### 33.9 Resolution-lane cadence and statistical power

**Capture and settlement (BD-432, DESIGN).** Ingest records publisher release id, observation bounds, blob SHA-256,
retrieval, terms and witness in the promoted FMT-SNAP-1 bundle. Earliest independently evidenced publisher issue is
First; a later fetch after a missed issue stays missing unless the original issue is independently recovered. A
repeated hash deduplicates; a changed hash for the same release is Restated, 270, and preserves the first score. 268
records fetch failure. Main verifies source, digests, mirror principal and witness and checks the registered publisher
issue id and vintage policy before appending the snapshot event (258 if unpinned); it uses P2 §10.3/§10.6 to resolve
and score.

Run WP-08 on the frozen due roster in P2 `ResolutionOrder`. P2 ADR-FCST-04 and §10.6 own the scoring rules (CRPS,
Interval, Brier, AuctionOutcome; LossSpan), block update, missing-slot rule, Void/Redacted and revision counts,
n_eff, MDE and eligibility; update once per
distinct lane/block/roster digest. Carry slot states and claim/resolution refs in the ledger receipt; a duplicate
import returns the existing receipt. KAT `campaign_two_blocks`: Brier paired losses (1,0) plus one missing slot
yield 0 in the first block; a single (1,0) yields 1 in the next. A restatement never advances either monitor;
model prior → 256; outside LossSpan → 231.

**Data-lane supply quirks and exogenous macro/trade lane specs (complementing P2 §10.4–10.5):**

| Resolution lane | Supply-side facts, vintage rule & scoring scope |
|---|---|
| **WA DNR & BCTS** (C062) | Pin official auction lot outcomes, including no bids; appraisal and issued/auctioned volumes are different. Preserve USD/MBF and CAD/m³ as released. E.7 supplies endpoints; lag is measured from exact lot/issue dates. |
| **FIA panels / GRM** | §10.4–§10.5 own lag and independence estimates. Pin availability interval, plot measurement date and EVALID; no cross-edition aggregation. |
| **TTPT & LDAF** | TTPT observed 46–72 d (median 50, C058); the §10.4 27–88 d input is a separate scheduling envelope pending an issue-by-issue calendar. Measure from period close to evidenced original release, keep re-posts separate, and hold any strict eligibility with unknown first release. LDAF: ADR-DATA-02. |
| **LANDFIRE Dist, NBAC & MTBS** | Pin versions and survey scope. §10.4 owns release lags and eligibility. |
| **BLS PPI & Census starts** | Archive BLS WPU0811 and Census NRC first releases; pin HOUST only as a comparison and log revisions (270). |
| **Federal Register AD/CVD & §232** (E268, E290–E292) | Pin each final action at publication; count and use: P2 §10.4 (descriptive interval, never a gate). |

### 33.10 Gates, kills, bets, and pre-mortem hooks

| ID | Type | Threshold / trigger & pre-computed arithmetic | Fallback / disposition | Milestone |
|---|---|---|---|---|
| GATE-DATA-01 | Compliance | All planted controls return their specific §33.6 refusals. Real guarded lanes record zero admitted T4, missing notices, prohibited joins or protected-text hits. | Hold M0 exit if any check fails. | M0 / PR |
| GATE-DATA-02 | Capture | Every §33.8 manifest entry verified at Week 2; missing → 267, tampered → 218, fetch failure → 268. Record pending sources and affected fits. | Hold dependent calibration. | M0 Week 2 |
| GATE-DATA-03 | Corpus | Timely hashed Oracle Landbase is Transferred (FFOREST-REF-553 on conversion error); MVC-0 promotes with each required source, 0 row loss, EVALID/vintage isolation, §33.8 mill KAT and mask coverage. References §14 FVS parity. | Use Landbase for trial replay; certification remains held (259). | Month 2 Landbase, M1 MVC-0 |
| GATE-DATA-04 | Supply | Report due/captured/missing/revised by lane; each first issue verified/witnessed before scoring. Planted cross-pool → 262; weak lane → P2 226. | Missing and underpowered lanes retain frozen roster. | M2 (M4 re-check in GATE-LIVE-01) |
| KILL-DATA-01 | Wedge | <20 TX counties or <200 valid 2015–2025 remeasured pairs (OPEN-DATA-1); or TTPT suspended or >50% of registered cells Redacted in each of two expected consecutive issues. | Where only LA fails, East TX; where TX inventory fails, pooled Gulf South growth as Transferred. When TTPT fails, keep frozen prices for Replay and mark current prices Indeterminate; no LDAF substitution. | M0/M1 and on release |
| KILL-DATA-02 | Erosion | Official halt, or age since last required publication >24 mo in ≥3 registered states. | Freeze vintage; availability-time only and ModelledUncalibrated beyond it. | M2+ |
| KILL-DATA-03 | Revocation | Excluded terms or evidence of a protected linkage. | Immediately block source and reverse dependency closure by digest; append tombstones and withdraw served exports, retain restricted receipts, then rebuild from eligible inputs. | Continuous |

- **Bets (HYPOTHESIS):**
  - **BET-DATA-1** (M1, month 6): MVC-0 (§33.8) grounds `Analog-SabinePine-01` with 0 T4 taint and passes
    GATE-DATA-01..03 without pure-Rust raster infrastructure blocking M0 (*Falsifier:* KILL-DATA-01 or GATE-DATA-01/03
    fail).
  - **BET-DATA-2** (M2/M4): Each eligible FIA and auction lane earns P2’s registered power gate inside 24 months. TTPT
    stays descriptive. Falsify on KILL-DATA-02 or any claimed lane short of its registered power/observation roster.
- **Pre-mortem hooks:** PM-4 (RISK-07, RISK-08) and PM-6 (RISK-03; per-domain reporting, FFOREST-REF-262),
  §38; the data-lane responses are ADR-DATA-03 and ADR-DATA-04.

### 33.11 OPEN items

| ID | Question | Owner | Deadline | Deciding evidence | Fail-closed default |
|---|---|---|---|---|---|
| OPEN-DATA-1 | Confirm East TX + W. LA FIADB planted-loblolly (`STDORGCD=1`, `FORTYPCD=161`) county cluster count `C` and valid 2015–2025 remeasured plot-pair count (OPEN-B5-1). | Data Lead | M0 Week 3 | Executed SQLite query log + SHA-256 manifest in `docs/delivery/`. | Trigger KILL-DATA-01 and its fallback. |
| OPEN-DATA-3 | Fetch 2026-11-18 amended AR7 CVD rate and Section 232 HTS stacking table (E268, E290–E292, OPEN-B5-3). | Market/Data Lead | M1 (month 6) | Federal Register API v1 JSON receipts. | Use verified 2026-10-19 AR7 rates (24.75% all-others) + 10% Sec 232 scenario range. |
| OPEN-DATA-4 | Resolve LidarBC/SIBEC exact terms, admitted VRI edition, ECOMAP crosswalk, new TreeMap/SSURGO releases, BC mill activity and GHGRP AA coverage | Data Lead | M2 | Publisher receipts and typed layer/coverage checks | Older registered pins; exclude unresolved BC layers and use synthetic mill frame until admitted. |
| OPEN-DATA-5 | Snapshot official 16 U.S.C. § 1642(e) and 7 U.S.C. § 2276(d)(10) for admission | Data Lead | M0 Week 2 | Office of Law Revision Counsel source and SHA-256 | Apply G-DATA-CONF. |
| OPEN-DATA-6 | TTPT delivered-price series and WA/BCTS/BLM/IDL release dialects, counts and first-available dates | Data Lead | M0 Week 3 | Per-issue parse/capture receipts; WA endpoint in E.7 | TTPT stumpage-only; auction volumes are planning estimates until roster capture. |
| OPEN-DATA-7 | OR/WA POP_EVAL and empirical ICC / design effect | Stats/Data Lead | M1 | Mirrored POP_EVAL edition and residual ICC | P2 §10.4 conservative cluster plan; no stand-alone underpowered lane. |
| OPEN-DATA-8 | Fund/admit independent private MVC-2 metrology | Owner | M2 | Agreement, authority and covered strata | L3, no T4 intake. |
| OPEN-DATA-9 | Define network-egress confinement for sealed confirmation sessions so agents cannot fetch underlying public corpora during scoring (INV-DATA-7). | §27/§28 Lead | M1 (month 6) | Container/sandbox policy + GATE-SEAL-01 check. | No network egress during confirmation sessions. |
| OPEN-DATA-10 | Analog release linkage audit and tolerance | Data Lead | M1 | On the protected frame, compare every alias against every plausibly matching public capacity in its cell and product; any ±2% match or unique candidate after joins holds release (266). | Split band `[0.85, 0.98] ∪ [1.02, 1.15]`, residual tolerance `0.1%`; use a fully synthetic frame when the audit is absent or fails. |

### 33.12 What it does not claim

- **No legal or licensing advice.** `LicenceTier` and Appendix F encode conservative engineering guardrails;
  commercial redistribution, OPEN-SUB-RIDER, and antitrust aggregation thresholds (OPEN-AUTH-6) require owner/counsel
  sign-off.
- **No paid market-data parity.** The free proxies of §33.8's Paywall Proxy Ledger do not replicate the T4 series;
  each gap stays at that table's cap.
- **No single-pixel inventory truth or FIA de-fuzzing.** TreeMap 2023 is an aggregate imputation (E255); public FIA
  coordinates remain perturbed/swapped (E253).
- **Prospective claims.** TTPT and LDAF stay descriptive in the planned window. Other lanes must meet P2's
  preregistered eligibility and frozen roster.
- **No zero-from-absence and no L4 from open data alone.** Missing coverage is `NotObservable` (E270–E271); L4
  `Validated` status requires raw physical metrology (MVC-2).

---

## 34. The franken_accounting pin and the upstream-ask register

### 34.1 What it owns

P3C §25 owns FMT-FAINTENT-1, FMT-FAKEY-1, the state machine, native Workpaper certification and exits
501–514. This section owns FF-FA-00, pin admission and sibling asks. 563 enforces the link ban (§30.9).

### 34.2 The FA pin and release cadence

- **ADR-FA-05 — Admit one FA build and move it only by drift record.** FF-FA-00 binds the source revision,
  toolchain and target, executable digest and full `registries/exit_codes.toml` digest. `b91345bc` is a
  source-read candidate (README:16 reports RED at 46e48c36102d). *Why:* moving the executable can change exit
  interpretation, key admission and the state a retry sees. An immutable candidate and isolated conformance
  book allow us to exercise those semantics before touching any Real slot. *Rejected:* HEAD tracking (changes
  the contract under live slots); vendoring (obliges forestry to maintain a second GL).
- Check both digests per call (505). Re-pin through GATE-SUB-02 with a same-build GATE-FA-01 record and all old
  Sent/Unknown slots reconciled before switching traffic. No FA call precedes M4; candidates run on isolated books.
  OPEN-ACCT-4 and OPEN-ACCT-6 hold Real release while lookup or adjustment evidence is missing.

### 34.3 Gates, kills and OPEN

| Gate | Check | Pass criterion | When |
|---|---|---|---|
| GATE-FA-01 | `scripts/e2e/fa_pin.sh`, cases 1–13 and §25.7, same-pin GATE-FA-03 | All applicable cases pass on the recorded executable and protocol; unresolved lookup/adjustment = Pending. | M4 and each re-pin |

| Case | Pin-conformance outcome (P3C §25.4 owns translation) |
|---|---|
| 1 | Validate the signed forestry message before compiling FA JSON. Tamper → 505, zero calls. Every admitted verb emits the pinned envelope and a tabled exit. |
| 2 | Use the compact §25.4 golden, below FA's 64-byte cap. Exact replay → already_recorded with original entry, evidence and certificate; entry count unchanged. |
| 3 | Same key with changed intent/evidence → typed FA 6 and proven no publication, mapped to 507/Replan. Check book, history and outbox before/after. |
| 4 | 128-row independently Reviewed native Workpaper passes; 129 rows, unbalanced/non-folding detail or wrong source fail. Verify exact evidence/OID and certificate binding. |
| 5 | Refuse generated-only provenance and wrong reviewer/grant: typed FA 3/7 with proven no publication → 507/Refused. |
| 6 | Closed Original → FA-REF-010/7, zero new entries. Require one positively certified authorized Adjusting case on the candidate under OPEN-ACCT-6. |
| 7 | Replay the historical trial balance at frozen head; compare canonical result bytes. |
| 8 | Bundle verify 0; one-byte tamper 8. |
| 9 | Release executable, 10⁵-entry book, 300 posts; nearest-rank p99 ≤ 2s (TARGET), include every timeout as a failure. |
| 10 | Physical unit leg refuses (P3C 501); after UA-FA-1 admission, native unbalanced units → FA-REF-001/3. |
| 11 | If OPEN-FA-1 admits fad, second writer lease → FA-REF-018/6 and outbox held. Otherwise record inapplicability. |
| 12 | 1,000 seeded kills across import, review, dry run, before Sent, Sent/pre-commit, mid-commit and post-publication/pre-ack. Before Sent retain durable phase (504 or 505). After Sent, unproved outcome → 506/Unknown; require positive read-only same-book lookup (UA-FA-9) returning original entry/cert, zero redispatch. Negative, absent or conflicting evidence stays held. |
| 13 | Test batch admission with equivalent per-entry totals and certs; default to ordered per-entry publication and assert preserved partial state. |

Count CAD translation as local Workpaper parity until a native FA case certifies it. Stub cases are state-machine
checks. A same-build positive lookup must show identical committed book head before and after the read.

- **KILL-FA-BRIDGE.** GATE-FA-01 fails at two consecutive FA pins: the bridge does not ship (no FA fork, no forestry
  GL). Fallback (§25.7): signed outbox plus Workpapers; FS-3 scored from the local exact ledger, "not booked".

| OPEN | Question | Owner | Deadline | Fail-closed default |
|---|---|---|---|---|
| OPEN-FA-1 | Which FA revision to pin at M4; daemon (`fad`) or CLI only | §25 owner + lead | M4 | CLI only; no FA calls before M4 |

Nothing here makes an accounting, tax or GAAP judgment (E075); no consolidated FS-3 statements are claimed while
FA's consolidation is "not available yet (fa-76hy)" (`README.md:2397,2901`).

### 34.4 The upstream-ask register

**ADR-UA-01 — Each ask has a local fallback and a needed-by milestone (`none` if complete).** *Why:* upstream release
timing is outside our control. A checked fallback keeps the forestry milestone executable and makes the integration
tradeoff visible. *Rejected:* wait-only asks (no local completion); edits in siblings (bypass the maintainer’s landing
lane). FMT-ASK-1 (`registries/upstream_asks.toml`) `[[ask]]` has id, target, request, anchor, fallback, needed, status
(Drafted|Sent|Landed|Declined), optional patch digest, sent time and landed rev. Lead routes with owner approval.

| Ask | To | What | Why (anchor) | Forestry until it lands | Needed |
|---|---|---|---|---|---|
| UA-FSIM-1…7 | frankensim | packs P1, P2, P3a, P3b, P3c, P5a, P5b in that order (§32.4) | §32.1 | labelled twin (§32.5); P5a: handbook-fitted surfaces on the landed EMC; P5b: no char contrast | M1–M3 (§32.4) |
| UA-FSIM-8…11 | frankensim | schema asks S-1…S-4 in that order (§32.6) | §32.6 FACT column | §32.6 fail-closed convention | M1 (S-1, S-2); M2 |
| UA-FSIM-12 | frankensim | reconvergence: GATE-FSIM-01's four conditions | §30.1; §32.1 | worker closure and lifts | M4 |
| UA-FSIM-13 | frankensim | Sobol direction numbers beyond 10 dims | `qmc.rs:22,31` | ≤ 10 QMC dims, rest keyed Philox | M2 |
| UA-FSCI-1 | frankenscipy | tagged sparse LP/MILP, warm-started B&B, MILP dual bounds | v0.5.1 dense inputs/basis (`crates/fsci-opt/src/linprog.rs:208–216,769–781`); §16 owns scale and solver gate | exact small instances; HiGHS test Oracle; §16 B4-SOLVE | M2–M3 |
| UA-FSCI-2 | frankenscipy | raise or tile `MAX_RBF_POINTS = 4096` | `fsci-interpolate/src/lib.rs:6227` (v0.5.1) | tiled local interpolation; refuse above cap | none |
| UA-FSCI-3 | frankenscipy | `license-file` matching its rider `LICENSE`, shipped in each crate | §30.7 | G-RIDER reads repo `LICENSE` text | M0 |
| UA-FSQL-1 | frankensqlite | crates.io release on asupersync ^0.7 | §30.1 | separate ingest (ADR-SUB-03) | M2 |
| UA-FMCP-1 | fastmcp_rust | release on asupersync 0.7.x and the suite toolchain | §30.1 | MCP closure | M2 |
| UA-ASUP-1 | asupersync | reconcile IO-capability docs (`README.md:55` vs `:340–343`, ASUP-E009) at a tag | MOR Part B | IO only in runtime and V layer | M1 |
| UA-ASUP-2 | asupersync | feed the 12 of 24 unfed LabRuntime oracles | E111 | own protocol oracles (INV-CX-5) | M1 |
| UA-ASUP-3 | asupersync | CPU-bound kernel pattern; spawn cost re-measured on 0.7.x | E113 at `791a2e356` | task per replicate; own benchmark | M1 |
| UA-ASUP-4 | asupersync | a tagged 0.7.x patch when HEAD fixes are needed | §30.1 | pin `=0.7.0`, no git rev | none |
| UA-FA-1…5 | FA | in order: units (short ton, tonne, MBF, m³, cord, CCF, acre, ha, tCO2e); custom dimension kinds (tax blocks vs GAAP pools); consolidation (translation, CTA, unrealized-profit elimination); authenticated segregation of duties; close-run cap above 16 | P3C §25.1; E077, E080, E081 | money legs + memo (ADR-ACCT-04); chart-leaf encoding; per-entity statements; release via `fforest-authd`; two close runs | M4 |
| UA-FA-6…8 | FA | in order: units-of-production depletion schedule with supersession; fair-value remeasurement, non-currency `Rate` documents (IAS 41); document kinds (cruise, scale ticket, appraisal, deed, permit) | R4 §10 P1 | computed in §25, posted as money; marks computed in the pack; generic kind + tag | M4; UA-FA-7 after |
| UA-FA-9 | FA | Supported read-only book/key lookup returning intent/evidence, entry and certificate | §34.3 case 12; OPEN-ACCT-4 | 506 held, signed outbox/Workpapers, Real release held | M4 |
| UA-SUITE-1 | suite owners | one toolchain (2026-07-06 and 2026-08-25 → 2026-08-31) | X-B1-7; R5 §7.5 U-7 | a closure per toolchain | none |
| UA-SUITE-2 | owner | suite geospatial crate from `fforest-geo` and `fmine-crs`; one CRS registry | C005/C006 | local `fforest-geo` | M3 |

The tagged fsci-stats `censored.rs` exists at v0.5.1. §14 still needs the required estimator, supported censoring
cases and conformance results before relying on it.

## Appendix E · Public-data catalog

### E.1 Catalog conventions and status codes

This is the admitted and candidate US/Canada catalog (E249–E294). **V** = publisher/series verified; **P** =
endpoint or release confirmed, with terms, coverage or dialect pending; **U** = candidate; **B** = T4 refused.
SEED/CAL/VAL/DRV/CON = seeding/calibration/validation/driver/constraint. Obs? describes the named field.
A catalog listing alone grants no gate admission.

**Binding tier rules on `registries/sources.toml` (FMT-DATASRC-1):** (1) One `source_id`, one `LicenceTier` (a catalog
row naming multiple publishers expands to separate `source_id`s). (2) Status B ⇒ `T4Banned`. (3) Status U or any
unverified licence/terms ⇒ `T3IsolatedOrFactsOnly { FactsOnlyNoRawExport }` until a `terms_sha256` snapshot proves
otherwise. (4) A US federal work is T1 (17 U.S.C. § 105) only if its terms page names no third-party restriction (E279:
never infer from `.gov`). (5) Derived artifacts: INV-DATA-1.

Lag and power: P2 §10.4–10.5.

### E.2 US Forest Service inventory, management, disturbance, and science archives

| Source (Owner) | Coverage, Resolution, Vintage | Licence / Tier | Status | Obs? | Roles & MVC | Key Gotchas / Anchors |
|---|---|---|---|---|---|---|
| **FIADB** (USFS FIA) | National design-based plot/tree/condition inventory; state CSV/SQLite bundles vary by edition | Federal public tabulations T1, protected microdata excluded | **V/P** | Yes | SEED/CAL/VAL (MVC-0/1) | Nominal sampling density ≈1 plot/6,000 ac; check panel/coverage by state. Pin archive and evaluation group (EVALID); do not mix NSVB editions (113) or link public coordinates to external locations (252). |
| **EVALIDator / FIADB-API / DATIM** (USFS FIA) | State/county design-based totals + SEs; REST JSON (`v2.1.7`, 2026-07-30, P02:29) | Public domain (T1) | **P** | Yes | VAL, CAL (MVC-0/1) | Rate-limit calls; store `EVALID` with every result; moving windows dilute state GRM annual signal (C054). |
| **rFIA / FIESTA** (Stanke et al. / USFS) | R packages for offline design-based FIADB estimators | GPL (T3) | **U** | N/A | Offline VAL oracle (MVC-0) | Copyleft (T3 subprocess only); `rFIA` maintenance intermittent (R6:53). |
| **TPO / NRUM** (USFS FIA) | Roundwood production by origin; mill receipts by destination; residues and interstate flows | T1 published federal aggregates; confidential responses excluded | **V** | Yes | CAL, VAL (MVC-0/1) | Bind reference year, origin/destination, product and unit. Receipts are historical throughput, not installed capacity. |
| **NWOS** (USFS FIA) | Private owner holding sizes, objectives, harvest intentions (`2013, 2018, 2023`) | Public domain (T1) | **V** | Yes | SEED (MVC-1) | Stated intentions; microdata restricted (E278); survey weights mandatory (R6:55). |
| **Forest ownership circa 2017** (USFS NRS, `RDS-2020-0044`) | CONUS 250 m, eight ownership types incl. corporate, TIMO/REIT, family | T3 until `terms_sha256` confirms federal T1 | **P** (URL 200) | No | SEED (MVC-0, §19/§27) | Modelled from FIA and parcels (`is_observation = false`); never a per-parcel owner claim. |
| **RPA Assessment** (USFS) | 2020–2070 regional/national timber & land-use scenarios (`GTR WO-102`) | Public domain (T1) | **V** | No | DRV, VAL (MVC-1) | Coarse scenarios, not forecasts; 2030 edition pending (R6:56). |
| **TreeMap 2023** (USFS GTAC / Fire Lab) | CONUS 30 m imputed FIA plot/tree lists (`RDS-2026-0038`, pub. 2026) | Public domain (T1, cite) | **V** (E285) | No | SEED (MVC-0) | Aggregate use only (FFOREST-REF-255); inherits FIA fuzzing (E255); check EE `2026-1` (OPEN-DATA-4). |
| **BIGMAP** (USFS FIA) | CONUS 30 m AGB for `327` species (`~2014–2018`) | Public domain (T1) | **P** | No | SEED prior | Static vintage; superseded by TreeMap (R6:58). |
| **FIA Carbon / Res. Bull. WO-103** (USFS) | National forest GHG flux 1990–2024 (pub. 2026-07) | Public domain (T1) | **V** | No | CAL, VAL (MVC-1) | Do not splice across editions; authoritative US flux source ambiguous vs EPA (`R6:59, 192`). |
| **FACTS / EDW Harvest & Roads** (USFS) | NFS harvest/silviculture polygons (`EDW_TimberHarvest_01`), NFS road lines, Roadless Areas | Public domain (T1) | **V/P** | Yes | SEED, CAL, CON (MVC-0/1) | Polygons incomplete & mix planned/accomplished (`SUID` join); Roadless rescission proposed 2026-08-20 (`91 FR 53827`, not final, R6:70). |
| **USFS ECOMAP Ecological Subsections 2007** (`S_USA.EcomapSubsections`, Cleland et al., GTR WO-76) | CONUS polygons (`1,233` features, NAD83 `EPSG:4269`); `ECOMAP07` (2007-01-01, EDW rel. 2017-05-04, 26.1 MiB shapefile ZIP); refresh: `"As needed"`; EDW also lists `Ecomap 2025` | Public domain (T1, constraints `"None"`) | **V** (HTTP 200 2026-11-28) | No | SEED, CON (MVC-0/1, §13/§14) | Pin **2007** (`FVS-SN sn/dgf.f` maps 1995/2007 `EcoUnitCode`s; 2025 crosswalk in OPEN-DATA-4); unknown subsection → `Unknown` (P3A §13 step 8). CONUS-only; 4 URLs verified 200 OK in E.7. |
| **USFS Cut & Sold / Forest Sale PDFs** | Quarterly/annual federal volume & bid PDFs (FY2025 cut 2.52 BBF) | Public domain (T1) | **V/P** | Yes | DRV, CAL (MVC-1) | Firewood added to "sold" in FY2023 (series break); decentralized forest PDFs (R6:67–68). |
| **SILVIS WUI Maps** (UW / USFS) | CONUS census-block WUI 1990–2020 (`RDS-2015-0012`) | T3 until verified (U) | **U** | No | CON (MVC-1) | 2020 vintage; census-block geometry (R6:71). |
| **IDS Aerial Survey** (USFS FHP + states) | Annual sketch-mapped insect/disease polygons + survey extents | Public domain (T1) | **V** | Yes | CAL, DRV (MVC-1) | **2025 collapsed** (`<25%` CA, East stopped 2023, E270); always require survey-extent mask (FFOREST-REF-254); 2019 DMSM shift (R6:77). |
| **NIDRM** (USFS FHP) | CONUS 2024–2038 `>25%` BA-loss risk (2012 GIS CC BY 4.0) | CC BY 4.0 (T2, 2012) | **V** (2024 raster P) | No | CAL prior (MVC-1) | Modelled prior, not observation; 2024 raw raster download unconfirmed (E279, R6:78). |
| **LANDFIRE** (USGS / USFS) | 30 m EVT/EVC/EVH, BpS, FBFM40, canopy fuels and mapped disturbance, LF 2025 product family | T1 for publisher federal rasters; reference plots have separate access | **V/P** | Mixed | SEED/CAL/CON (MVC-0/1) | Pin product, domain and release. Modelled fuel/vegetation stays a prior; mapped disturbance is edition- and support-specific. |
| **Wildfire Risk to Communities (FSim)** (USFS) | US burn probability & conditional flame length (270 m FSim upsampled 30 m, 2020 fuels) | **CC BY 4.0** (T2, E279) | **V** | No | CAL, VAL (MVC-1) | Annual mean only (no extreme-year portfolio tail, `B6`); hazard update slated early 2027 (E266). |
| **MTBS** (USGS EROS / USFS) | Fires `>= 1,000 ac` W / `>= 500 ac` E since 1984 (rel. 2026-11-05, `~31k` fires) | Public domain (T1) | **V** (C060) | Yes | CAL, VAL (MVC-1) | Spectral dNBR (map to mortality via FIA/RAVG); small fires omitted; whole-year lag 21–33 mo (C060). |
| **FPA-FOD 6th ed.** (USFS RMRS, `RDS-2013-0009.6`) | US wildfire records 1992–2020, all sizes (point, size, cause, dates) | T3 until `terms_sha256` confirms federal T1 | **P** (URL 200; newer ed. [U]) | Yes | CAL (MVC-0 E. TX check; MVC-1, §21) | Points, not perimeters; reporting completeness varies by agency/year; join to MTBS by fire id where both exist. |
| **RAVG** (USFS) | Post-fire BA/canopy loss on NFS lands within weeks | Public domain (T1) | **V** | Yes | CAL salvage (MVC-1) | NFS lands only (R6:82). |
| **LCMS v2025-11** (USFS GTAC) | US 30 m annual change/cover/use 1985–2025 | Public domain (T1) | **V** | No | SEED, VAL (MVC-0/1) | Fast/slow loss classes, not explicit harvest cause; CONUS ends Sep of final year (E258, R6:83). |
| **USFS RDA, Treesearch & FPL** | DOI datasets (`RDA`), GTR/cost/taper PDFs (`Treesearch`), Wood Handbook `FPL-GTR-282` (2021), Market Review (2022–2026) | Public domain (T1; cite; FPL review cites paid data → T3 facts-only) | **V** (`GTR-282` U) | Mixed | CAL, VAL (MVC-0/1) | Treesearch `"under review"` → mirror M0 Week 1 (R6:90); never redistribute Random Lengths/CME tables quoted in FPL Market Review (E281). |

### E.3 US geospatial, satellite, climate, soils, and regulatory datasets

| Source (Owner) | Coverage, Resolution, Vintage | Licence / Tier | Status | Obs? | Roles & MVC | Key Gotchas / Anchors |
|---|---|---|---|---|---|---|
| **3DEP Lidar & DEMs** (USGS) | Point clouds and source DEMs; 1 m project DEM and 1/3- or 1-arcsecond seamless elevation | US public domain (T1) | **V** | Mixed | SEED, CON | Pin acquisition vintage, QL and local coverage. MVC-0 coarse DEM; MVC-1 admitted points/1 m and derived CHM. Alaska IfSAR is a distinct product. |
| **Census TIGER/Line Roads** (US Census Bureau) | All US; annual vintages; `PRIMARYROADS`/`ROADS` per county | Public domain (T1) | **V** (URL 200) | Yes | SEED (MVC-0, §13/§17) | Private-land haul geometry (`MTFCC` class only, no weight limits or surface class); pair with state DOT inventories in MVC-1. |
| **NTAD** (USDOT BTS) | US rail lines, ports, intermodal terminals | T3 until `terms_sha256` confirms federal T1 | **P** (URL 200) | Yes | SEED (MVC-1, §17) | Network geometry only; no tariffs or capacity schedules. |
| **Annual NLCD Coll. 1.1** (USGS EROS) | CONUS 30 m 1985–2024 (rel. 2025-06-25); supersedes retired **LCMAP** (1985–2021) | Public domain (T1) | **V** | No | SEED, CAL (MVC-1) | Clearcuts appear as shrub/grass (not deforestation); never mix with retired LCMAP (E272, R6:99–100). |
| **NHD / NHDPlus HR / 3DHP** (USGS) | Streams/catchments (`NHD` retired 2023-10-01; `NHDPlus HR` Rel. 2 static; `3DHP` rolling out) | Public domain (T1) | **V** | Yes | CON (MVC-0/1) | `3DHP` takes years for national completion (E272); state forest-practice stream types override NHD (R6:101). |
| **PAD-US 4.1** (USGS) | Fee, designation, easement and GAP status | Published USGS release T1 subject to layer metadata | **V** | Yes | SEED, CON | Edition changes reflect database updates as well as land changes; registry and title evidence govern real parcels. |
| **NCED** (partners) | Easements, incomplete footprints | T3 pending source-specific use/redistribution terms | **P** | Yes | CON candidate | Keep separate from PAD-US; no raw public mirror. |
| **Landsat C2, HLS v2.0 & NAIP** | Landsat archive since 1972 (8/9 era from 2013); 30 m HLS based on Landsat 8/9 and Sentinel-2; 30/60 cm NAIP by state, tile and year | T1 for Landsat/NAIP federal releases; credit USDA FPAC-BC GEO for NAIP; HLS source notices per release | **V/P** | Yes | DRV, VAL (MVC-1) | Dates, source cloud masks and footprints pinned; NAIP is optical imagery and cannot identify FIA plots (252). |
| **GEDI L2A/L4A/L4B & ICESat-2 ATL08** (NASA) | GEDI `51.6°N–51.6°S` (`L2A V003` active after `2023-03..2024-04` gap; `L4B v2.1` 1 km); ATL08 global | Public domain (T1) | **V/P** | Yes | CAL, VAL (MVC-1) | GEDI misses northern BC (`> 51.6°N` → `NotObservable`, E271); use ATL08 north of `51.6°N` (R6:109–110). |
| **NISAR & Sentinel-1/2** (NASA–ISRO / ESA Copernicus) | NISAR L-band SAR (public 2026-07-20, ~12 d); Sentinel-1C/1D (2026-04-17) & S2 10–20 m | NISAR free (T1); Copernicus (T2 notice) | **V/P** | Yes | DRV (MVC-1) | Copernicus derivatives MUST state `"contains modified Copernicus Sentinel data [year]"` (E279). **ESA BIOMASS** [U] does not acquire over NA (R6:112). |
| **Hansen GFC v1.13 & Meta/WRI 1 m CHM** | Global 30 m tree-cover loss 2001–2025 (`v1.13`); global 1 m CHM (2009–2020 Maxar, 2024 rel.) | **CC BY 4.0** (T2, E279) | **V** | No | CAL, SEED (MVC-1) | GFC loss includes rotation harvest, pre/post-2011 break; Meta CHM 2.8 m MAE, saturates in tall PNW conifers (R6:116–117). |
| **NOAA Storm Events & HURDAT2** (NCEI / NHC) | County storm events 1950–pres (new URL 2026-08-25); Atlantic tracks `1851–2025` (2026-02-27) | Public domain (T1) | **V** | Yes | DRV, CAL (MVC-1) | Billion-Dollar Disasters retired 2025 (E272); HURDAT2 is track-only (E267, derive wind swath); align to 1984–2025 common window for joint draws (ADJ X6). |
| **Daymet V4 R1, PRISM 800 m, gridMET & FIRMS** | Daymet 1 km NA 1980–2025 (1950–2025 incl. PR [U]); PRISM 800 m CONUS (free since 2025-03); gridMET 4 km CONUS; FIRMS VIIRS 375 m | Daymet/FIRMS (T1); PRISM (T3 pending raw-redistribution terms); gridMET (T3, U) | **V** (`PRISM` terms, `gridMET` U) | Mixed | DRV, VAL (MVC-0/1) | Separate `source_id`s per publisher; check PRISM raw redistribution terms (R6:120); FIRMS Suomi-NPP stopped 2026-11-02, MODIS ends 2027 → pin NOAA-20/21 VIIRS (E271). |
| **US Drought Monitor** (NDMC/UNL, USDA, NOAA) | Weekly county drought classes `D0–D4`, `2000–present` | T3 until `terms_sha256` snapshot | **P** (URL 200) | Yes (expert-blended) | DRV (MVC-1, §21) | Categorical expert-blended covariate (drought→beetle→salvage lags); never a continuous moisture measurement. |
| **EIA Gasoline & Diesel Fuel Update** (EIA) | Weekly retail on-highway diesel by PADD (`PADD 3` Gulf Coast) | Public domain (T1) | **V** (URL 200) | Yes | DRV (MVC-0, §17) | Weekly and revised; resolves under `FirstPublicationHashed`. |
| **SSURGO / gSSURGO / gNATSGO** (NRCS) | Survey polygons and tabular components; raster derivatives at product-specific grid sizes | T1 federal release, retain NRCS citation | **V/P** | Mixed | SEED, CAL, CON (MVC-0) | Join map unit → component → forprod, retain component weights and SI species/basis; missing is NotObservable (254). gNATSGO mixes surveys with fill sources, so preserve source resolution. |
| **EPA ECHO/FRS, TRI/NEI & GHGRP AA** | NAICS `321/322` facility register, permits, pulp biogenic CO₂ (`RY2025` due 2026-10-30) | Public domain (T1) | **V** (`GHGRP`), **U** (`ECHO`) | Yes | SEED, CON (MVC-0) | Closed mills linger in FRS (E262); GHGRP Subpart AA removal proposed Sept 2025 → mirror M0 Week 1 (E275). |
| **USFWS NWI / ECOS critical habitat, USACE RIBITS, state BMPs** | Wetland inventories, designated/proposed critical habitat, mitigation banks and practice compliance | Federal publisher works T1; verify partner and state items per layer | **V/P** | Mixed | CON (MVC-0/1) | Use national overlays as screening; territorial permits and field delineations determine site conclusions. [NWI](https://www.fws.gov/program/national-wetlands-inventory/data-download) · [ECOS](https://ecos.fws.gov/ecp/report/table/critical-habitat.html). |

### E.4 US state stumpage, trust auctions, parcels, macro, trade, and carbon registries

| Source (Owner) | Coverage, Resolution, Vintage | Licence / Tier | Status | Obs? | Roles & MVC | Key Gotchas / Anchors |
|---|---|---|---|---|---|---|
| **East TX TTPT** (Texas A&M Forest Service) | East TX bimonthly + annual volume-weighted stumpage (`<= 60` cooperators, `5` products, `4–83` sales/avg; latest `2026 Jul–Aug`) | Free PDF (T3 facts-only) | **V** (E289, C058) | Yes | **Primary South CAL/DRV** (MVC-0) | Thin samples; `$/ton`; prior periods revised (fn. 4, C056); delivered-price presence [U]; sole primary Southern anchor (ADJ X4 #1, C100). |
| **TX A&M Forest Service Harvest Trends** | Annual Texas timber removals and delivered value by county and product | State PDF (T3 facts-only) | **P** (URL 200) | Yes | CAL, VAL (MVC-0, §19) | Annual TPO cross-check; audit for TMS-derived tables before ingest; separate volume and value dialect rows. |
| **LA LDAF Quarterly & Severance** (LA Dept. Ag & Forestry) | Quarterly bid/negotiated stumpage (5 areas × 8 products) + annual 2026 severance | Free PDF (T3 facts-only) | **V** (C058, C100) | Yes | **VAL only** (MVC-0) | Verified `6/15 (40%)` & `8/15 (53%)` pine suppression Q1/Q2-2026, `-28%` Q1 revision, `$/MBF Doyle` & `$/cord` (C100); requires `Redacted` + `OutcomeVintageRule`. |
| **TX Comptroller & LA Tax Commission Timber Values** | Annual per-acre timberland productivity/use tax values by region & soil/site class (two `source_id`s) | State public (T3 facts-only) | **U** (portals 200) | Yes | DRV (MVC-0, §20/§25) | Property-tax bases for carry cost, not market prices; millage is per taxing unit; pin statute edition. |
| **TMS-derived Extension issues** | MS State, UADA and LSU AgCenter issues carrying TMS data | T4 for the TMS content and mixed issues that cannot be separated at source | **B** | Yes | Excluded (251) | A freely accessible PDF or TMS public bulletin does not grant harvesting, fitting or redistribution rights. Use the independent LDAF agency series. |
| **State price reports & auctions** | NC/OK/PA/OH/MI/WI/ME; MN DNR auction price review, NYSDEC stumpage survey and state sale awards; NH DRA assessed stumpage | T3 facts-only per publisher; classify each series and reject TMS-derived issues | **V/P** | Yes | Regional CAL/VAL candidates | Keep bid/award, survey and tax schedules separate; pin species/product and log rule. |
| **WA DNR Trust Sales & FPARS; WA DOR** | Individual auction results/packets; FPARS permit records and semiannual tax schedules | Separate source ids, T3 facts-only until release terms establish T2 | **V/P** | Yes | CAL/VAL, CON (MVC-0/1) | Record lot outcome and bid-basis units; permits are approvals and DOR tables assess tax. |
| **BLM O&C, ODF FERNS/BBER, CAL FIRE/CDTFA, ID IDL, MT DNRC** | Western OR auctions (`FY25` 241 MMBF, `Q1/Q3 2026`), OR harvest/mill census (`BBER`), CA THPs/yield tax, ID monthly endowment sales | Separate `source_id`s: `BLM` (T1); State PDFs/GIS (T3) | **V/P** (`MT` U) | Yes | PNW/West CAL/VAL/CON (MVC-1) | FERNS/CalTREES approvals `!=` harvests; NTMP metadata advises against redistribution (R6:136–146). |
| **Statewide Parcels & Severance Taxes** | Free statewide layers (TX StratMap, NC, FL, MT, WA) + current-use & severance tax rolls | One `source_id` per state; default T3 + `ParcelPiiStripped` | **P/V** | Yes | SEED, DRV (MVC-0/1) | Strip owner names/addresses pre-staging (FFOREST-REF-265, E282); no free national layer (Regrid T4). |
| **Census NRC/HOUST, CBP, AIES** | Census/HUD monthly total private starts (HOUST = SAAR in thousand units); county establishment counts; annual business stats | Federal T1; cite publisher, HOUST also requests citation | **V/P** | Yes | SEED/DRV | Pin first Census release; FRED cross-check only. CBP employment flags and unpublished small-cell counts are different fields; absent counts cannot bound a county. |
| **BLS PPI/QCEW/OEWS and EIA-63C/860/923** | `WPU0811` lumber PPI; employment and wages; pellet, plant and generation series | T1 US federal tables; credit publisher | **V/P** | Yes | CAL, DRV (MVC-0/1) | PPI is an index, not transaction price; use BLS vintage. EIA-63C frame is limited by survey scope, not a census of every wood mill. |
| **USDA NASS Quick Stats / Census of Agriculture** | Christmas trees and qualifying nursery production; published state/county data | T1 federal tabulations, retain source credit | **V** | Yes | DRV candidate | Keep disclosure flags; specialty farm products do not proxy forest inventory, sawlog stumpage or TPO. |
| **USITC DataWeb & Federal Register AD/CVD + Sec 232** | Monthly HS `4401–4412/47xx` trade; AR7 finals 2026-10-19 (`24.75%` all-others: CVD `14.11%` + AD `10.64%`, E290–E292); `10%` Sec 232 (`Proc. 10976/11000`) | Public domain (T1) | **V** (E290–E291) | Yes | DRV (MVC-1) | DataWeb API needs Login.gov; 2026-11-18 CVD amendment & Sec 232 HTS stack in OPEN-DATA-3; cabinet tariff `50%` 2027-01-01 (E268). |
| **SEC EDGAR & SEDAR+** | Issuer filing facts: WY, RYN and historical PCH; downstream processors tracked separately | T3 facts-only; SEC declared User-Agent and ≤10 req/s aggregate | **V/P** | Yes | VAL (MVC-1) | Bind filing/accession and reporting entity/period; distinguish pre-merger Rayonier and PCH from successor RYN (CIKs in E.7); pin amendments. SEDAR+ terms and rate policy separate. |
| **CARB, WA Ecology, CAR, ACR, Verra, FSC & SFI** | Compliance offset issuances (Q1–Q3 2026); **WA Ecology Ch. 173-446 WAC** (adopted 2026-06-16, eff. 2026-07-17, C098); **CAR v5.1 (2023-07-20)** (C098); Verra registry (2026-07-27) | CARB/WA WAC (T1/T3 state); CAR/ACR/Verra/FSC/SFI (T3 facts-only) | **V/P/U** | Yes | CAL, CON (M3 carbon) | CAR v5.1 PDF copyrighted (SHA-256 `a852c03d…`, C098); FSC/SFI/Verra restrict bulk commercial reuse & trademarks (E282); never mirror raw PDFs publicly. |
| **DOE BT23 & State Hurricane Assessments** | BT23 harvest/chipping costs (`BioenergyKDF`); AL Isaias (2026, 2.5M t), NC/TN Helene (2024), GA Idalia (2023) | BT23 T1/CC0; state assessments T3 | **V** | Mixed | CAL (MVC-0/1) | BT23 is modelled supply/cost (`is_observation = false`); state storm figures are agency estimates (R6:272–273). |
| **Paid Series (TMS, F2M, Random Lengths, Forisk, RISI, NCREIF, Regrid, CME, HMR, Argus)** | Commercial price, mill, parcel, return, and futures datasets | **Proprietary (`T4Banned`)** | **B** (E276–E281) | Yes | **Banned** (FFOREST-REF-251) | Excluded from public lane; CME delayed quotes cannot be stored/redistributed (E281). |

### E.5 Canadian federal and provincial forest datasets

| Source (Owner) | Coverage, Resolution, Vintage | Licence / Tier | Status | Obs? | Roles & MVC | Key Gotchas / Anchors |
|---|---|---|---|---|---|---|
| **Canada NFI** (CFS + provinces) | 2 × 2 km photo plots on a national grid, 1,100+ ground plots (listing 2026-04-17), public reports | OGL-Canada (T2) for released records; transfer conditions on requested strata | **V** | Mixed | CAL, VAL (MVC-1) | Request coordinate-bearing data separately. Keep survey times and strata; reports are aggregates, and locations are protected. |
| **SCANFI v2 & NTEMS** (CFS) | Canada 30 m: SCANFI `v2` (`~2020`, rel. 2026-01); NTEMS annual change 1985+, species 1984–2022, structure 2022 | OGL-Canada (T2) | **V/P** | No | SEED, CAL (MVC-1) | Modelled Landsat/photo-plot products (`is_observation = false`, R6:213–214). |
| **CanLaD v1.1** (CFS Laurentian) | Canada 30 m fire/harvest/insect/wind 1985–2025 (readme 2026-05-08; pre-1985 to 1965) | OGL-Canada (T2) | **V** (E273) | No | SEED, CAL (MVC-1) | Partial harvest missed; v1.1 adds Sentinel-2 filter for noisy defoliation (R6:215). |
| **NFD, StatCan 16-10-0017 & CanElevation** | Provincial harvest/silviculture (`Zenodo` 2026-04-17), monthly lumber (3.87M m³ May 2026), HRDEM/lidar | OGL-Canada / StatCan Open (T2) | **V/P** | Yes | SEED, DRV, VAL (MVC-1) | NFD ~14 mo lag; StatCan metric/unadjusted; CanElevation patchy/mixed vintages (R6:216–220). |
| **CWFIS: NFDB & NBAC** (CFS) | Fire perimeters `1950s+`, NBAC 1972–2025 (2025 rel. 2026-05-13, 4–6 mo lag, C060) | OGL-Canada (T2) | **V/P** (C060) | Yes | CAL, DRV (MVC-1) | `NBAC` fits inside 24-mo monitor window (C060); CWFIS web pages intermittent (R6:219). |
| **BC VRI R1, RESULTS, Cutblocks & FTEN** (BC Gov) | Province photo-interpreted stand polygons (`VRI 2024 R1`, stds 2025-10-28), silviculture `~1987+`, cutblocks `~1900+` | **OGL-BC** (T2) | **V/U** | Mixed | SEED, CAL, CON (MVC-1, M3) | Vintages `1960s–2020s` projected by VDYP (not remeasured, E259); enforce `IndigenousOcap` on Nations' tenures (E284). |
| **BC BEC Map & SIBEC** (BC Gov) | Biogeoclimatic zones/subzones/variants (`BEC`); site index by site series (`SIBEC`) | Separate `source_id`s: `BEC` OGL-BC (T2); `SIBEC` T3 (U) | **V/U** (BEC 200; SIBEC 404) | No | SEED, CAL (MVC-1, §14/FS-2) | Pin `BEC` version to `TIPSY`/`VDYP` expectation; `SIBEC` values are modelled estimates (OPEN-DATA-4). |
| **BC HBS, BCTS, Appraisal Manuals 2026, TSR/AAC, Ground Plots, Primary Mills & LidarBC** | Scale billing (HBS P), BCTS per-licence bids (FY24-25 4.62 M m³, `≈ 190/yr`, C062), Interior & Coast 2026 manuals (`iam_2026_master_b.pdf`), plots, BC Major Primary Timber Processing Facilities map layer (E.7), LAZ/DEM | OGL-BC (T2; LidarBC & BC primary mills T3 pending OPEN-DATA-4) | **V/P/U** | Yes | CAL, DRV, CON (MVC-0/1) | IAM `!=` Coast manual (X4 §3.10); BCTS upset censors no-bids & 30% single-bidder (C062); HBS public query unverified (E264); BC mill layer is an MVC-1 frame candidate for `AnalogMillUniverse` (§33.8). |
| **AB AVI & Dues; SK FRI/SFVI; MB Dues; ON eFRI/Charges; QC Carte/BMMB; NB/NS** | AB dues (`$8.26/m³` Jun 2026); ON SPL lidar (`25+ pts/m²`, 2025-06-03) & stumpage; QC 11.9 GB GeoPackage (2026-06-19); NS Registry of Buyers (2026) | OGL-AB/ON (T2); QC **CC BY 4.0** (T2); SK **SFVI `T4Banned` until licensed** | **V/P** | Mixed | Regional SEED/CAL/VAL (M3+) | SK older `SFVI` restricted (`T4Banned`, as F.2, R6:238); QC French schema (R6:242); NS Registry of Buyers is rare full buyer census (R6:245). |

### E.6 Public growth, landscape, fire, and carbon models

| Model (Owner) | Scope | Access & Licence Tier | Status | Role in FrankenForestry & Gotchas |
|---|---|---|---|---|
| **FVS** (`SN, PN, WC, ORGANON OC/OP, ...`; USFS) | Individual-tree, distance-independent growth + FFE | GitHub `USDAForestService/ForestVegetationSimulator`; **US public domain (T1, `license.txt:3–7`, C009)**, third-party/`NVEL` unaudited (P3A OPEN-GROW-13) | **V** (C009) | Parity Oracle (GATE-GROW-ORACLE-01; posture ADR-DATA-08); `FVS-SN` weak on intensive loblolly; `FVS-BC/ON` unmaintained (E256). |
| **ORGANON & CONIFERS** (OSU / USFS PSW) | PNW Douglas-fir/mixed conifer; young-plantation competition | Free (T3 subprocess) | **U** | PNW growth comparison; watch drift vs FVS-embedded OC/OP (R6:252–253). |
| **PTAEDA4** (VT FMRC) | Intensive Southern loblolly plantation model | **Proprietary (~$295, `T4Banned`)** | **B** (E283) | Permanently excluded; replace with FIA-calibrated `M-FVS-SN` + published equations + 3-PG. |
| **3-PG / `r3PG` & iLand** | Process-based climate stand model (`r3PG`); individual landscape (`iLand`) | **GPL (T3 subprocess only)** | **U** | Climate-sensitivity truth-family member / comparison; never linked into Rust (E283). |
| **BC TIPSY 4.7, TASS & VDYP7/8** (BC Gov) | Managed (`TIPSY`, 2025-04-30) & natural (`VDYP7`, `bcgov/nr-vdyp`) yield | Free under ministry use policy (T3 subprocess) | **V** | BC M3 yield oracle consistent with VRI; software redistribution restricted (E283, R6:257). |
| **Artémis-2014 / Natura-2014** (MRNF QC) | Eastern boreal/mixedwood growth (`v4.3.0`, Capsis) | Free download, no explicit OSS licence (T3) | **V** | Reference only (M3+, R6:259). |
| **LANDIS-II, Cell2Fire, FlamMap/BehavePlus, FSim, Prometheus/W.I.S.E./FireSTARR** | Landscape succession & fire spread/probability | `LANDIS-II`/`Cell2Fire`/`W.I.S.E.`/`FireSTARR` (T3 subprocess until verified); `FSim` research-only; `Prometheus` **EOL** (2026-04) | **V/U** | Consume published `FSim/WRC` outputs (not binary); verify `Cell2Fire`/`W.I.S.E.`/`FireSTARR` licences before any M2+ use; `"SiMBOL"` **not found** (`R6:256, 260–264`). |
| **CBM-CFS3 / `libcbm`** (NRCan) | Canadian managed-forest carbon pools | Open source (T3 subprocess until licence pinned [U]) | **U** | Canadian carbon VAL reference (M3, R6:265). |

### E.7 Authoritative endpoint index

Publisher landing and download endpoints follow; a landing page is a discovery check, and admission records the
exact resource under FMT-DATASRC-1 (ADR-DATA-01, ADR-DATA-04). Pending [U] at mirror time: state WARN portals
(`mill_events.toml`). † = not re-fetched 2026-11-28 (bot-blocked or timeout).
- **US release metadata:** [FIA DataMart](https://research.fs.usda.gov/products/dataandtools/fia-datamart) · [LF
  2025](https://www.landfire.gov/data/lf2025) ·
  [NAIP](https://catalog.data.gov/dataset/national-agriculture-imagery-program-naip-imagery) · [3DEP
  products](https://www.usgs.gov/3d-elevation-program/about-3dep-products-services) · [PAD-US
  history](https://www.usgs.gov/programs/gap-analysis-project/pad-us-data-history) · [NCED
  terms/download](https://conservationeasement.us/downloads/) ·
  [SSURGO](https://www.nrcs.usda.gov/resources/data-and-reports/soil-survey-geographic-database-ssurgo).
- **US markets:** [Census NRC](https://www.census.gov/construction/nrc/) ·
  [HOUST](https://fred.stlouisfed.org/series/HOUST) · [BLS terms](https://www.bls.gov/opub/copyright-information.htm)
  · [WPU0811](https://data.bls.gov/timeseries/WPU0811) · [CBP
  methodology](https://www.census.gov/programs-surveys/cbp/technical-documentation/methodology.html) ·
  [NASS](https://www.nass.usda.gov/Quick_Stats/) · [WA
  outcomes](https://dnr.wa.gov/product-sales-and-leasing/timber-sales/timber-auction-packets/timber-auction-results) ·
  [MN DNR](https://www.dnr.state.mn.us/forestry/timbersales/stumpage.html) · [NY
  DEC](https://dec.ny.gov/nature/forests-trees/forest-products-utilization/selling-forest-products) · [NH
  DRA](https://www.revenue.nh.gov/taxes-glance/timber-tax/average-stumpage-value-information) · [TMS data
  republication example](https://www.uaex.uada.edu/environment-nature/forestry/timber-price-report.aspx) · [SEC fair
  access](https://www.sec.gov/search-filings/edgar-search-assistance/accessing-edgar-data); WY 106535, historical RYN
  52827, successor RYN 1806931 ([SEC successor
  filing](https://www.sec.gov/Archives/edgar/data/1806931/000005282726000106/ryn-20260930.htm)).

- **USFS Inventory & Science:** FIA DataMart `https://apps.fs.usda.gov/fia/datamart/datamart.html` · FIADB-API
  `https://apps.fs.usda.gov/fiadb-api/` · NRUM/TPO `https://research.fs.usda.gov/programs/nrum` · TPO fact sheets
  `https://research.fs.usda.gov/products/dataandtools/timber-products-output-tpo-one-click-factsheets` · NWOS
  `https://research.fs.usda.gov/products/dataandtools/national-woodland-owner-survey-dashboard` · Forest ownership 2017
  `https://www.fs.usda.gov/rds/archive/catalog/RDS-2020-0044` · RPA `https://research.fs.usda.gov/inventory/rpaa` ·
  TreeMap `https://data.fs.usda.gov/geodata/rastergateway/treemap` † · TreeMap 2023
  `https://www.fs.usda.gov/rds/archive/catalog/RDS-2026-0038`
  (`https://doi.org/10.2737/RDS-2026-0038`) · FPA-FOD `https://www.fs.usda.gov/rds/archive/catalog/RDS-2013-0009.6` ·
  LCMS `https://data.fs.usda.gov/geodata/rastergateway/LCMS/` · RAVG
  `https://data.fs.usda.gov/geodata/rastergateway/ravg/index.php` · FVS `https://www.fs.usda.gov/fvs/software` · FVS
  source `https://github.com/USDAForestService/ForestVegetationSimulator` · EDW Harvest
  `https://apps.fs.usda.gov/arcx/rest/services/EDW/EDW_TimberHarvest_01/MapServer` · USFS ECOMAP Ecological Subsections
  2007 (`S_USA.EcomapSubsections`, verified 200 OK 2026-11-28): shapefile ZIP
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
  `https://geodata.bts.gov/` · Annual NLCD `https://www.usgs.gov/centers/eros/science/annual-nlcd-data-access` † ·
  3DHP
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
  `https://www.nrcs.usda.gov/conservation-basics/natural-resource-concerns/soil/annual-soils-refresh` † · Soil Data
  Access `https://sdmdataaccess.nrcs.usda.gov`
- **US States, Markets, Trade, Carbon & Law:** East TX TTPT
  `https://tfsweb.tamu.edu/forest-land/forest-industry-economics/timber-price-trends/` · TFS Harvest Trends
  `https://tfsweb.tamu.edu/harvest-trends/` · TX Comptroller `https://comptroller.texas.gov/taxes/property-tax/` · LA
  Tax Commission `https://www.latax.state.la.us/` · LA LDAF `https://www.ldaf.la.gov/land/forestry/forestry-reports` ·
  BLM Western OR `https://www.blm.gov/programs/natural-resources/forestry-and-woodlands/timber-sales/western-oregon` ·
  ODF FERNS `https://gis.odf.oregon.gov/ags1/rest/services/Public/FERNSNotifications/MapServer` · BBER OR Harvest
  `https://bber.umt.edu/FIR/HarvestOR.aspx` · WA DNR FPARS GIS
  `https://dnr.wa.gov/forest-practices/providing-gis-data-forest-practices-activities-throughout-washington` · WA DOR
  `https://dor.wa.gov/taxes-rates/other-taxes/forest-tax/stumpage-value-determination-tables` · CAL FIRE GIS
  `https://www.fire.ca.gov/what-we-do/natural-resource-management/forest-practice/forest-practice-gis` † · CDTFA
  `https://cdtfa.ca.gov/taxes-and-fees/timber-yield-tax/harvest-value-and-statistics.htm` · MI DNR
  `https://www2.dnr.state.mi.us/ftp/forestry/tsreports/StumpagePriceReports/` · WI DNR
  `https://dnr.wisconsin.gov/topic/ForestLandowners/taxRates.html` · ME Forest Service
  `https://www.maine.gov/dacf/mfs/publications/annual_reports.html` · PA Timber Market
  `https://extension.psu.edu/forests-and-wildlife/forestry-business-and-economics/timber-market-report` · OH Timber
  Price `https://woodlandstewards.osu.edu/ohio-timber-price-report` · Census AIES `https://www.census.gov/aies` ·
  USITC DataWeb `https://www.usitc.gov/applications/dataweb/faqs` † · FR CVD AR7 API
  `https://www.federalregister.gov/api/v1/documents/2026-21286.json` · FR AD AR7 text
  `https://www.federalregister.gov/documents/full_text/text/2026/10/19/2026-21296.txt` · Proc. 11000
  `https://www.federalregister.gov/documents/full_text/html/2026/01/09/2026-00327.html` · EIA Biomass
  `https://www.eia.gov/biofuels/biomass/` · FRED `WPU0811` `https://fred.stlouisfed.org/series/WPU0811` † · BLS PPI
  Notice
  `https://www.bls.gov/ppi/notices/2025/bls-to-discontinue-selected-ppis.htm` † · EPA GHGRP Reconsideration
  `https://www.federalregister.gov/documents/2025/09/16/2025-17923/reconsideration-of-the-greenhouse-gas-reporting-program`
  · Roadless Proposal
  `https://www.federalregister.gov/documents/2026/08/20/2026-16965/special-areas-roadless-area-conservation` · CARB
  Offsets `https://ww2.arb.ca.gov/our-work/programs/compliance-offset-program/arb-offset-credit-issuance` · CAR v5.1
  `https://climateactionreserve.org/wp-content/uploads/2023/07/Final_Forest_Protocol_V5.1_7.14.2023.pdf` (C098) ·
  Verra `https://verra.org/verra-registry-transition/` · FSC `https://connect.fsc.org/fsc-public-certificate-search` ·
  DOE BT23 `https://bioenergykdf.ornl.gov/bt23-forestry-download` · 7 U.S.C. § 2276
  `https://www.law.cornell.edu/uscode/text/7/2276`
- **Canada (Federal & Provincial):** NFI `https://nfi.nfis.org` · SCANFI
  `https://open.canada.ca/data/en/dataset/18e6a919-53fd-41ce-b4e2-44a9707c52dc` · CanLaD v1.1
  `https://download-telecharger.services.geo.ca/pub/nrcan_rncan/Forests_Foret/canlad_including_insect_defoliation/v1.1/_readme.txt`
  · NTEMS `https://opendata.nfis.org/mapserver/nfis-change_eng.html` † · CanElevation
  `https://open.canada.ca/data/en/dataset/7069387e-9986-4297-9f55-0288e9676947` · BC VRI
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
  `https://bmmb.gouv.qc.ca` † · Artémis
  `https://donneesquebec.ca/recherche/showcase/simulateur-de-croissance-forestiere-artemis-2014` · NB Royalties
  `https://www.gnb.ca/en/topic/environment-resources/forestry-conservation/forest-products/timber-royalty-rates-25-26.html`
  · NS Inventory `https://novascotia.ca/natr/forestry/gis/forest-inventory.asp` · NS Buyers 2026
  `https://novascotia.ca/natr/forestry/registry/docs/registry-of-buyers-annual-report-2026.pdf` · [NFI photo-plot
  licence](https://open.canada.ca/data/en/dataset/6433173f-bca8-44e6-be8e-3e8a19d3c299) · [NFI
  access](https://nfi.nfis.org/en/datarequest) · [Canada
  OGL](https://open.canada.ca/en/open-government-licence-canada/) · [BC mill map
  metadata](https://catalogue.data.gov.bc.ca/dataset/67daf53d-e3bb-45ee-9121-8aa1193b7492) · [StatCan
  lumber](https://www150.statcan.gc.ca/t1/tbl1/en/tv.action?pid=1610001701).

---

## Appendix F · Licensing and confidentiality register

### F.1 Software, crate, model, and standard licence register

Suite crates carry `MIT License (with OpenAI/Anthropic Rider)` (`asupersync/LICENSE:12–62`, byte-identical across
the suite, C094). P5A §30.6–30.7 own their pins, the per-closure third-party allowlist (per-package SPDX and text),
G-RIDER and the OPEN-SUB-RIDER default.

| Component / Group | Version / Pin | Verified Licence (FACT unless [U]) | Posture & Boundary Rule | Open / Anchor |
|---|---|---|---|---|
| **Models** (FVS, `r3PG`, `iLand`, `rFIA`, `FIESTA`, TIPSY, Artémis, PTAEDA4, FSim) | FVS tag `2027.1.1` / `5315d09e` (C009); others App. E.2/E.6 | App. E rows; FVS third-party carve-out `license.txt:14–20` (C009); GPL-2/GPL-3 (E283) | Oracle or T3 subprocess/IPC only, never linked, SBOM entry mandatory (ADR-DATA-08, FFOREST-REF-264); lifted `M-FVS-SN` equations carry provenance headers (§14); PTAEDA4 `T4Banned`; FSim binary never ingested | C009–C010, E283, R6:53, 255, 259, 261, 262, R6 §4 #12, P3A OPEN-GROW-13 |
| **HiGHS** | test oracle | MIT (`LICENSE.txt` verified 2026-11-28) | External test-only Oracle, never linked (ADJ X3 #1) | ADJ X3 #1 |
| **CAR Protocol v5.1 & industry standards (NDS/AWPA/APA/TAPPI)** | CAR: App. E.4 (C098) | Copyrighted protocol/standards documents (E282, C098) | CAR T3 equations/facts only, no PDF redistribution; NDS/AWPA/APA/TAPPI excluded until OPEN-CARD-STD. | C098, OPEN-CARD-STD |

### F.2 Data licence tier matrix and NOTICE requirements

App. E.1 rules (1)–(5) assign tiers; G-DATA-LIC and GATE-DATA-01 enforce them. T2 attribution names source and
licence, describes changes when required, excludes third-party material and implies no endorsement. Evaluate T3
conditions per source even within a T2+T3 union.

| Tier | Dataset Families (per-source rows: App. E.2–E.6) | Redistribution & Export Rule | Mandatory FMT-NOTICE-1 / Isolation Control |
|---|---|---|---|
| **`T1PublicDomain`** | US federal works (17 U.S.C. § 105) & CC0; see App. E.2–E.6 (T1 rows). | Redistributable verbatim subject to `Label` guards (§28.11, §33.5: no FIA de-fuzzing, no TPO mill inversion); preserve citation where requested. | Record `source_id`, `vintage_tag`, `content_sha256`, `terms_sha256`; checked by G-DATA-CONF. |
| **`T2OpenAttribution`** | CC BY 4.0, OGL-Canada 2.0, OGL-BC/AB/ON, StatCan Open, Copernicus; see App. E.2–E.6 (T2 rows). | Redistributable **only** with machine-generated FMT-NOTICE-1 across the full `LicenceSet` (verbatim attribution, licence link, change note); excludes PII, third-party rights, crests/logos, and endorsement (E279). | Refuse export (FFOREST-REF-253, exit 7) if `notice_bundle_sha256` missing/stale; Copernicus notice per App. E.3; LidarBC/SIBEC gated on OPEN-DATA-4. |
| **`T3IsolatedOrFactsOnly`** | State PDFs, unverified-terms grids, EDGAR/SEDAR+, copyrighted protocols, PII-stripped parcels, isolated models/oracle lane; see App. E.2–E.6 (T3 rows). | Never redistribute raw T3 PDFs, unverified grids, bulk registry exports, or linked copyleft (FFOREST-REF-264); export derived numeric `Claim`s and anonymized analog parameters only (`max_verbatim_bytes` capped). | `SubprocessOnly` / `FactsOnlyNoRawExport` / `OracleLaneTransferred`; EDGAR limits per App. E.4. |
| **`T4Banned`** | Paid, TMS-republished, share-alike (OSM ODbL), GEE prod, CME, PTAEDA4, and SK SFVI series; see App. E.4/E.6 (B rows) & §33.8 Paywall table. | **Zero ingest, zero calibration/fitting, zero redistribution.** Human-read sanity bounds only outside repository and code. | Hard-refused at constructor (FFOREST-REF-251, exit 7); planted negative controls in GATE-DATA-01. |

### F.3 Confidentiality product lattice and statutory/commercial walls

The three separate axes (ADR-AUTH-07), the `Label` lattice that INV-DATA-1 joins, the `AccessEvent` log, the
non-leakage rule and the commercial/antitrust walls (G-MNPI, G-PUBAUTH, G-BASKET, G-COI-ALLOC, G-COI-RPT) live in
**P4 §28.11**.
Domain-specific controls live at §33.5–§33.6. [16 U.S.C. §
1642(e)](https://uscode.house.gov/us/usc/119-120/t16/s1642/) establishes FIA. The coverage hook for such information
is [7 U.S.C. § 2276](https://uscode.house.gov/us/usc/119-142/t7/s2276/); § 2276(d)(10) expressly lists that authority.
A public release carries its own data-use metadata. Indigenous OCAP (G-SOV-1, G-SOV-2,
`PossessionMode::ReferenceOnly` default, P3C
FFOREST-REF-410) in **P3C §23.3**; and sealed gym custody (`fforest-sealer`, GATE-SEAL-01, P4 FFOREST-REF-601, 618) in
**P4 §27.7**.

### F.4 Compliance verification matrix

Enforcement and planted negative controls for Appendix F live in their owning gates: G-DATA-LIC/CONF/ABS/OBS/VINT/SYNTH/QUAR
and FFOREST-REF-251..271, 553 in **§33.5–33.6 & §33.10 (GATE-DATA-01..04)** (paired with `xtask deny` blocking GPL
crates in `Cargo.toml`); commercial/MNPI/OCAP/cache/refusal leaks in **P4 §28.11 & §28.16 (GATE-LEAK-01)**; and sibling
rider enforcement (G-RIDER, FFOREST-REF-269) in **P5A §30.7 & §30.11 (GATE-SUB-01)**.
