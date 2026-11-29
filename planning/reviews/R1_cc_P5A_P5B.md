# Review round 1 (cc): P5A (§30–§32, §34) and P5B (§33, Appendices E–F)

Reviewer: independent Claude reviewer; I wrote none of the reviewed text. Host date 2026-11-27 (the plan's own dates
read 2026-11-28). Binding context read: `PLAN_SPINE.md`, `ADJ_lead_X1-X7.md`, `R1_rulings.md`,
`INTEGRATION_NOTES.md`. Cross-references checked in P2, P3A, P3C, P4, P6_lead and P7_lead. Sibling repositories were
read at committed state only (`git show <rev>:<path>`), with crates.io and public URLs checked by `curl`. I ran no
cargo, edited no sibling repository and left P5A and P5B untouched.

Evidence labels: **FACT** means re-checked in this review by the command shown in the Verification log at the end;
**[U]** means not verified here.

## Ranked summary

| Rank | ID | Change | Parts | Kind | Blocks an M0 deliverable as written? |
|---|---|---|---|---|---|
| 1 | CC-01 | Name every cross-closure artifact (the corpus bundle is missing) and re-key KILL-SUB-CLOSURES | P5A §30.5, §30.11 | architecture | **Yes**: mirrored corpora and resolver snapshots cannot legally reach main (WP-03 → P2 honesty loop, P3A M-FIA) |
| 2 | CC-02 | Complete the M0 dependency allowlist: TOML, SHA-256, HTTP fetch, zip, CSV, PDF text, and an ingest clock | P5A §30.6, §30.8 | blocking fix | **Yes**: WP-00 registries and WP-03 mirrors need capabilities the allowlist forbids |
| 3 | CC-03 | One FA bridge definition: P5A §34 adopts P3C §25 types, verbs and codes; add the evidence import, cwd confinement, idempotency key and GATE-FA-02 | P5A §34, P3C §25 | architecture | GATE-FA-02 is an M0 exit gate (P7) that P5A never defines |
| 4 | CC-04 | Data-lane refusal hygiene: move 551/554 into 2xx, retire 552/263 into P2, split 252 and 258, and cite 410/411/301–320/601 | P5B §33.6, F.3–F.4; P5A §30.9 | blocking fix (block discipline) | No, but it collides with P2 and P3C codes |
| 5 | CC-05 | Mirror and resolver snapshots are written by a non-agent account; restate INV-DATA-7 honestly | P5B §33.5, §33.7 | integrity | No, but as written agents can write the resolution inputs that P2 §10.6 forbids |
| 6 | CC-06 | Record the fsci/fnx transitive hazards: serde_json `preserve_order`, rayon pools, a sha2 0.10/0.11 split | P5A §30.6, §30.11 | robustness, determinism | Breaks the first fsci admission under `multiple-versions = "deny"` |
| 7 | CC-07 | Correct asupersync 0.7.0's transitive facts (31 non-optional deps, franken-kernel `Cx`), and pin `slim-runtime-profile` | P5A §30.5, §30.6, §30.8 | correctness | GATE-SUB-01's licence-row check and REF-522 fire on asupersync's own dependencies |
| 8 | CC-08 | Make MVC-0 match its M0–M1 consumers: 3DEP DEM, FIADB MS+AL, ECOMAP 2007 subsections, TIGER roads, EIA diesel | P5B §33.8, E.2–E.4 | blocking fix | **Yes**: the P3A Landbase terrain step and GATE-GROW-HOLDOUT-01 (M1) have no source |
| 9 | CC-09 | Apply R-02 in P5B: the M-FVS-SN lift is primary and the surrogate is only the kill fallback; close the FVS licence question as FACT | P5B ADR-DATA-08, GATE-DATA-03, OPEN-DATA-2, E.1, E.6, F.1 | contradiction with a ruling | GATE-DATA-03 gates M1 on the wrong object |
| 10 | CC-10 | Rider: no M0-exit block (D-14, R-08, P7); compare the true rider block; use an allowlist of distribution targets | P5A §30.3, §30.7, §30.12; P5B F.1, F.4 | contradiction | **Yes**: P5A says M0 cannot exit without the owner's confirmation |
| 11 | CC-11 | Calibration rules defer to P2 §10: drop `gate_eligible_24m` and the fixed-n floor, and fold `resolver list` into `forecast lanes` | P5B §33.4, §33.6, §33.7, §33.10 | contradiction | No |
| 12 | CC-12 | 5xx sub-range table: MCP transport block, 523 vs P4 322, RiderConditionUnmet into 2xx | P5A §30.9, §31.9 | block discipline | No |
| 13 | CC-13 | FrankenSim already has one asupersync id: fix the "two ids" claim and re-key GATE-FSIM-01 and UA-FSIM-12 on version equality | P5A §30.1, §30.5, §32.3, §32.9, §32.13, §34.9 | demonstrably wrong claim | No |
| 14 | CC-14 | Add missing free sources: FPA-FOD, forest ownership, TFS Harvest Trends, TX and LA timberland use-value tables, Drought Monitor, BC BEC/SIBEC, Québec PEP, NTAD | P5B App. E | new feature | No |
| 15 | CC-15 | Fail-closed licence tiers: status U ⇒ T3, one tier per `source_id`, fix PRISM, SILVIS, gridMET, SK SFVI and others | P5B E.1, E.3–E.6, F.2 | licence-tier mistakes | No |
| 16 | CC-16 | Fix the L-06 lift line range; give GATE-LIFT-01 per-row milestones (L-05 off the M0 gate) | P5A §31.7, §31.10 | demonstrably wrong; M0 risk | GATE-LIFT-01 at M0 would include L-05 in `fforest-geo` (off-gate per ADJ X4 #7) |
| 17 | CC-17 | Atlas: restore the sealer row, add `fforest-belief`, allowlist bin targets, update spine module lists, drop OPEN-GEO-TIFF | P5A §31.4, §31.8, §30.12; spine §S9 | correctness | The sealer (GATE-SEAL-01 at M0) is missing from an atlas labelled "verbatim" |
| 18 | CC-18 | Milestone, `kind` and runs-as columns for every P5A/P5B verb; list the sibling registries for P4 §29.4/§29.11 (R-09) | P5A §30.10, §31.9, §32.12, §34.6; P5B §33.7 | actionability | GATE-SCOPE-01 cannot generate `verbs.toml` rows without milestones |
| 19 | CC-19 | KILL-DATA-01 second-order fallback: Gulf South multi-state FIA, not WA (ADJ X4 #9, P7) | P5B §33.10, §33.11 | contradiction with a ruling | No |
| 20 | CC-20 | P5B type home (`fforest-core::data_contract`, S0 not K) and type names aligned with F.3 and R-07 | P5B §33.1, §33.4, F.3 | consistency | No |
| 21 | CC-21 | GATE-INT-FSQL-02 gets size, time and RSS budgets with an automatic KILL-SUB-FSQL hand-over | P5A §30.11 | robustness | No (the kill path exists) |
| 22 | CC-22 | GATE-CARD-01a verifiable offline (BLAKE3 in FMT-CARDPIN-1); blob ids re-derived at sync and drift time | P5A §32.5, §32.13 | robustness | Only if CI lacks a FrankenSim checkout |

**Blocking errors (fix before integration):** CC-01, CC-02, CC-08 and CC-10 each stop a named M0 deliverable as
written. CC-04 and CC-12 break spine §S10 block discipline or collide with P2 and P3C codes. CC-03 leaves two
incompatible definitions of the FA bridge.

---

## Detailed changes

### CC-01 — INV-SUB-1 must name the compiled-corpus crossing; KILL-SUB-CLOSURES must not fire by construction

**Analysis.** INV-SUB-1 allows exactly four things to cross a closure boundary: the Landbase, FMT-SURF-1, FA JSON and
FMT-ENV-1. Three other parts need ingest outputs in main:

- P5B §33.1: "main-closure crates read compiled corpora without linking `fsqlite`".
- P2 §10.6: "Resolution inputs come only from mirrored snapshots in the ingest closure (§33)".
- P3A: "M-FIA fitting runs on compiled corpora with hashed `POP_EVAL` snapshots" (ADJ X7 ruling 6).
- P5B's `resolver snapshot` "appends revision-safe event to `fforest-ledger`", a main-closure crate.

None of these is on the INV-SUB-1 list. So as written the M0 data → honesty-loop path (WP-03 → GATE-FCST-01's clock)
and the M1 growth holdout violate the invariant.

The kill rule has a second problem. "Two are frozen formats; KILL-SUB-CLOSURES fires on a third by M2" does not say
which two. The invariant already names four crossings, and the corpus makes five, so the kill fires by arithmetic.

Nested workspaces have a mechanical gap too. `ingest/`, `worker-fsim/` and `mcp/` sit under the root workspace, and
Cargo refuses a nested package with its own `[workspace]` unless the root excludes it.

**Rationale.** A closure split is only as safe as its crossing list. Naming each crossing as a format id with a golden
reader makes the boundary checkable (a planted negative in GATE-SUB-01) and keeps KILL-SUB-CLOSURES meaningful:
it fires on *unplanned* crossings.

```diff
--- a/planning/plan_parts/P5A.md
+++ b/planning/plan_parts/P5A.md
@@ -86,8 +86,24 @@ ### 30.5 Closures
 - **Never in main:** any FrankenSim crate, fsqlite, fastmcp, any FA crate, external geo crates, PROJ/GDAL/PDAL
   FFI, `franken_kernel::Cx`, `fs_exec::Cx`, `fsqlite_types::cx::Cx`.
 - **Own path dependencies across workspaces** reach only asupersync-free `fforest-*` crates (`fforest-core`,
   `fforest-claim`, the format modules of `fforest-landbase`); `xtask check-runtime-ids` runs per workspace.
-- **INV-SUB-1. What crosses a closure boundary:** the sealed Landbase (§13), worker surfaces FMT-SURF-1 (§32.8), FA
-  intent and response JSON (§34), and the CLI envelope FMT-ENV-1 between the MCP sidecar and `fforest` (§29).
-  Two are frozen formats; KILL-SUB-CLOSURES fires on a third by M2. Cost: four workspaces, three toolchains; when
-  fsqlite and fastmcp release on 0.7.x, only the worker closure remains (B1 §4).
+- **Workspace layout.** The root `Cargo.toml` declares `[workspace] exclude = ["ingest", "worker-fsim", "mcp"]`;
+  each excluded directory is its own workspace with its own `Cargo.lock` and `rust-toolchain.toml`.
+- **INV-SUB-1. What crosses a closure boundary** is exactly this set of content-addressed artifacts, each with a
+  frozen format id and a golden-tested reader in the receiving closure:
+
+  | Crossing | Direction | Format | Owner |
+  |---|---|---|---|
+  | sealed Landbase | ingest → main | FMT-LB-1 | §13 |
+  | compiled corpus bundle: `ValidationCorpusManifest`, its `DataSourceRecord`s and `QuarantineReport`s, compiled FIA/TPO/price tables, resolver snapshots | ingest → main | FMT-CORPUS-1 (embeds FMT-DATASRC-1) | §33 |
+  | worker reduced surfaces | worker-fsim → main | FMT-SURF-1 | §32.8 |
+  | FA intent, plan and response JSON | main ↔ `fa` process | FA CLI schema at FF-FA-00 | §25, §34 |
+  | CLI envelope | mcp ↔ main | FMT-ENV-1 | §29 |
+
+  Artifacts land in `exchange/<format-id>/<blake3>/`. The producing closure writes them, under the account
+  that §33.7 names for mirror writes. They are read-only to the agent account. The receiving closure
+  re-derives the digest on open (P2 FFOREST-REF-218 on mismatch). No other type, file, pipe or socket crosses.
+  Cost: four workspaces, three toolchains; when fsqlite and fastmcp release on 0.7.x, only the worker closure
+  remains (B1 §4).
@@ -232,6 +248,7 @@ ### 30.11 Gates, bets and kills
-| GATE-SUB-01 | per-workspace `cargo metadata`; `xtask check-runtime-ids`, `-caps`, `-features`, `-licences` | main: exactly 1 asupersync id, `=0.7.0`, its `Cargo.lock` line present; ingest, mcp ≤ 1; 0 `#![feature]`; 0 INV-CX-1 hits; a licence row per rider crate; one LabRuntime protocol test passes | M0 (WP-00), every PR |
+| GATE-SUB-01 | per-workspace `cargo metadata`; `xtask check-runtime-ids`, `-caps`, `-features`, `-licences`, `-crossings` | main: exactly 1 asupersync id, `=0.7.0`, its `Cargo.lock` line present; ingest, mcp ≤ 1; 0 `#![feature]`; 0 INV-CX-1 hits; a licence row per rider crate; one LabRuntime protocol test passes; every file read across a workspace boundary resolves under `exchange/<format-id>/` for a format in the INV-SUB-1 table | M0 (WP-00), every PR |
@@ -245,2 +262,3 @@
-- **KILL-SUB-CLOSURES.** By M2, > 2 frozen cross-closure formats, or CI cost > 2× a single-graph build (B1 §4).
-  Fallback: collapse each closure whose cause has resolved into main with a recorded `[patch]` (mining's route).
+- **KILL-SUB-CLOSURES.** By M2, any cross-closure format outside the INV-SUB-1 table, or CI cost > 2× a
+  single-graph build (B1 §4). Fallback: collapse each closure whose cause has resolved into main with a recorded
+  `[patch]` (mining's route).
```

---

### CC-02 — The allowlist omits capabilities M0 needs; the ingest closure has no lawful clock

**Analysis.** §30.10 says "No agent may add a dependency outside the allowlist", and the allowlist (§30.6) is:

- memchr, portable-atomic, slab and smallvec;
- serde and serde_json;
- one signature crate;
- `tiff` (conditional on OPEN-GEO-TIFF).

M0 deliverables need more than that:

1. **TOML parsing.** Every registry is TOML: `verbs.toml`, `lifts.toml`, `allowlist.toml`, `refusals.toml`,
   `dialects.toml`, `upstream_asks.toml`, `m0_week1_mirror.toml`. Mining parses TOML with in-crate code; its lock has
   no `toml` package (`git show HEAD:Cargo.lock | grep -c '^name = "toml"$'` = 0).
2. **SHA-256.** P2 ADR-LEDGER-02 says "SHA-256 at the edge", and P5B `content_sha256` and `terms_sha256` need it.
   Mining added SHA-256 *inside* its lifted BLAKE3 file (`fmine-core/src/hash.rs:1`: "Changes: added SHA-256").
   Forestry's INV-SCOPE-3 forbids that move.
3. **HTTP(S) fetch** for `fforest data mirror` and `resolver snapshot`. No HTTP crate is listed. The ingest
   closure's asupersync is "never named", and mining's lock has no `ureq` or `reqwest`.
4. **zip/deflate.** FIADB state SQLites, LANDFIRE and SSURGO arrive as archives.
5. **CSV.** `POP_EVAL` and the dialect rows are CSV.
6. **PDF text.** TTPT, LDAF and BCTS are PDFs (OPEN-DATA-6 parses them).
7. **Wall clock in ingest.** INV-CX-1 bans `SystemTime::now` outside `fforest-runtime`, but `fforest-runtime` is a
   main-closure crate. A mirror receipt's `retrieved_utc` therefore has no lawful source in ingest.

**Rationale.** The cheapest consistent route is mining's: own small implementations where the format is simple
(TOML subset, SHA-256, CSV), and Oracle-posture subprocess tools with hashed outputs where the format is heavy
(TLS, zip, PDF). That keeps the main graph small, keeps third-party crates out, and fits P5B's own "T3 oracle
scripts" lane. The plan must say so explicitly, or the first implementing agent either stalls or adds crates and
fails GATE-SUB-01.

```diff
--- a/planning/plan_parts/P5A.md
+++ b/planning/plan_parts/P5A.md
@@ -113,3 +113,20 @@ ### 30.6 Stack lock, allowlist and pin policy
-Third-party allowlist rows (licence row and `deny.toml` check each): memchr, portable-atomic, slab, smallvec (pulled
-by asupersync with defaults off, X-B1-8); serde and serde_json for envelope and registries only (§29; E040); one
-signature crate for B7's `HumanRoot` (OPEN-SUB-ED25519); `tiff` in ingest only if OPEN-GEO-TIFF admits it.
+Third-party allowlist rows (licence row and `deny.toml` check each) are the crates asupersync 0.7.0 pulls
+transitively (CC-07 lists them; forestry may not import them), serde and serde_json for envelope and
+registries only (§29; E040), one signature crate for B7's `HumanRoot` (OPEN-SUB-ED25519), and `tiff` in ingest
+only if OPEN-GEO-TIFF admits it. M0 capabilities have these fixed homes (DESIGN):
+
+| Need (M0 consumer) | Posture | Home | Known answer |
+|---|---|---|---|
+| TOML registries (xtask, `fforest-cli`) | own subset parser: tables, arrays of tables, strings, integers, booleans; no dates or floats | `fforest-core::registry` | round-trip of every file under `registries/` |
+| SHA-256 at the edge (P2 ADR-LEDGER-02; §33 digests) | own implementation, never an edit of lift L-01 (INV-SCOPE-3) | `fforest-core::hash::sha256` | NIST FIPS 180-4 example vectors plus 10⁴ random inputs against an Oracle `shasum` |
+| HTTP(S) fetch (`data mirror`, `resolver snapshot`) | Oracle: pinned `curl` subprocess; argv, response headers and body digest recorded in the `MirrorReceipt` | `fforest-ingest::mirror` | planted 404 → FFOREST-REF-268 (CC-04) |
+| zip/deflate archives | Oracle: pinned `bsdtar`/`unzip` subprocess; member list and digests recorded | `fforest-ingest::mirror` | archive member digests equal the publisher's where published |
+| CSV (`POP_EVAL`, dialects) | own RFC 4180 reader | `fforest-ingest::dialects` | quarantine round-trip, `rows_dropped == 0` |
+| PDF text (TTPT, LDAF, BCTS) | Oracle: pinned `pdftotext -layout`; output enters quarantine as `Untrusted<Text>` | `fforest-ingest::quarantine` | one pinned issue per source parses to its dialect row |
+| Wall clock for receipts | `fforest-ingest::clock` is the only ingest module allowed `SystemTime::now` | ingest | `xtask check-caps --closure ingest` lists exactly that module |
+
+Oracle tools are pinned by version and binary digest in FF-ORA-* rows; their outputs are `Transferred` inputs to
+quarantine, never trusted parses.
@@ -170,3 +187,5 @@ ### 30.8 One `Cx`: KernelCtl and INV-CX-1…5
 - **INV-CX-1.** Only `fforest-runtime` names `asupersync::` paths. `xtask check-caps` bans them elsewhere, with
   `SystemTime::now`, `Instant::now`, `thread::spawn`, runtime randomness and `open_child_region` (the mining S3(a)
-  defect class, E032).
+  defect class, E032). `check-caps` runs per closure: in main the only exempt crate is `fforest-runtime`; in ingest
+  the only exempt module is `fforest-ingest::clock` (wall clock only), and `std::process::Command` is allowed only
+  in the modules that run FF-ORA-* tools.
```

---

### CC-03 — P5A §34 and P3C §25 define the FA bridge twice, incompatibly

**Analysis.** P3C §25.4 defines a different bridge from P5A §34:

| Item | P3C §25.4 | P5A §34 |
|---|---|---|
| `FaIntent` | `key: SlotKey, family, period, legs: Vec<MoneyLeg>, workpaper: Digest, evidence: Vec<DocRef>, review, pin` | `key: FaKey, book, legs: Vec<FaLeg>, workpaper: CasRef` |
| `FaPin` | `version, commit, exit_table_digest` | `repo_rev, binary_digest, schema` |
| State machine | `SlotState` (Planned … Committed, Replan, Unknown) | `FaOutboxState` (Prepared, Sent, Committed, PendingExposure, Refused) |
| Verbs | `fforest fa slot list\|show\|prepare\|reconcile <key>`, `fa pin show` | `fforest fa status\|prepare\|commit\|reconcile --key` |
| Refusals | 504 FaUnavailable (5), 505 FaContractMismatch (8), 506 FaOutcomeUnknown (9) | 560 FaPinMismatch (6), 561 FaResponseUnrecognized (9/5), 562 FaCommitIndeterminate (9) |

Pin mismatch gets **exit 8** in P3C and **exit 6** in P5A. R1 rulings say "FA bridge content: P3C 501–512" and that
§25.4 owns exit translation.

P5A's protocol also skips steps FA requires (FACT):

- **Evidence.** FA's `post` takes `--evidence <document-oid>` in every README example (`README.md:60`, `:530`,
  `:2454`). P3C models this as `Imported { doc }`; P5A has no `fa document add` step.
- **File confinement.** "File reads and writes remain confined to the caller's working directory or the daemon's
  configured file root" (`README.md:1935`, present at `b91345bc` and at HEAD `47a8b993`). P5A's
  `--plan-out <cas path>` is refused unless the CAS path is under the working directory.
- **Idempotency key.** FA intents carry `idempotency_key` (`README.md:48`). Reconcile-by-key can only query FA if
  FMT-FAKEY-1 *is* that field. P5A never says so.

Finally, P7 lists **GATE-FA-02** ("FA is never linked as a library; the subprocess boundary is checked from commit
1") as an M0 exit gate, and P5A does not define it.

**Rationale.** One bridge, one state machine, one code family. Without this, the implementing agent writes two
outboxes, or picks one part and fails the other part's gates.

```diff
--- a/planning/plan_parts/P5A.md
+++ b/planning/plan_parts/P5A.md
@@ -654,4 +654,6 @@ ### 34.1 What it owns and decisions served
 This section owns the transport between forestry and franken_accounting (FA): the process boundary, the call
-protocol, idempotency, failure handling and acceptance. What is posted (the forestry accounting pack, depletion
-pools, tax mechanics, close order), the exit translation table and the content refusals belong to §25. This section
-also owns the consolidated register of upstream asks to every sibling.
+protocol, the working-directory contract and acceptance. §25.4 owns the types (`FaIntent`, `FaPin`, `SlotState`),
+the `fforest1:` key (FMT-FAKEY-1), the exit translation table and the refusals 501–512, including transport
+outcomes 504–506. This section adds only transport fields and steps. It also owns the consolidated register of
+upstream asks to every sibling.
@@ -690,23 +692,27 @@ ### 34.4 Protocol
-1. **Prepare.** The pack (§25) builds one `FaIntent` per summary slot; the bridge runs `fa post --dry-run
-   --plan-out <cas path> --json` and stores the plan digest. No authority is needed.
+0. **Work directory.** Each call runs `fa` with its working directory set to a fresh
+   `<world>/fa-work/<key-digest>/` that holds the intent and receives the plan. FA confines file I/O to the
+   caller's working directory (`franken_accounting/README.md:1935`). The bridge copies outputs into CAS after
+   the call.
+1. **Import evidence, then prepare.** Each workpaper is imported with `fa document add <file> --kind <k> --json`,
+   and its oid is recorded (`SlotState::Imported`). The bridge writes the intent with
+   `idempotency_key = FMT-FAKEY-1` and runs `fa post --intent intent.json --evidence <oid> --dry-run --plan-out
+   plan.out --book <path> --json`. It stores the plan digest (`PlannedAtFa`). No authority is needed.
@@
-3. **Commit.** The bridge writes the outbox row (key, plan digest, `Sent`), then runs `fa commit --plan … --json`.
-4. **Acknowledge.** A parsed success sets `Committed` with FA's object id. A timeout, crash or unparseable reply
-   sets `PendingExposure` and exits 9 (FFOREST-REF-562); only `fforest fa reconcile --key` clears it.
+3. **Commit.** The bridge writes the outbox row (key, plan digest, `Sent`), then runs `fa commit --plan plan.out
+   --book <path> --json`.
+4. **Acknowledge.** A parsed success sets `Committed { entry, cert }`. A timeout, crash or unparseable reply sets
+   `Unknown` and exits 9 (FFOREST-REF-506). Only `fforest fa slot reconcile <key>` clears it, by querying FA for
+   an entry whose `idempotency_key` equals the key (`fa query` or `fa explain entry`). Found → `Committed`;
+   absent at a recorded FA frontier → `Prepared`. It never resends.
@@ -705,8 +715,6 @@
-```rust
-pub struct FaPin { pub repo_rev: String, pub binary_digest: Digest32, pub schema: String } // FF-FA-00 (DESIGN)
-pub struct FaKey(pub String);                                                              // FMT-FAKEY-1
-pub struct FaLeg { pub account: FaAccountRef, pub amount: Money, pub dims: FaDims, pub memo: Option<ClaimRef> }
-pub struct FaIntent { pub key: FaKey, pub book: FaBookRef, pub legs: Vec<FaLeg>, pub workpaper: CasRef }
-pub enum FaOutboxState { Prepared { plan: Digest32 }, Sent { plan: Digest32 }, Committed { fa_oid: String },
-                         PendingExposure { plan: Digest32 }, Refused { code: RefusalCode } }
-```
+Types are §25.4's. This section adds one field: `FaPin.binary_digest: Digest32` (the installed `fa` binary,
+checked before every call). `Sent` is an outbox sub-state of `PlannedAtFa`, recorded before the commit call.
@@ -722,6 +730,5 @@ ### 34.5 Invariants and refusals
 | Code | Name | Fires when | Exit | Fix |
 |---|---|---|---|---|
-| FFOREST-REF-560 | FaPinMismatch | `fa` binary digest or revision differs from FF-FA-00 | 6 | install the pinned build or amend the stack lock |
-| FFOREST-REF-561 | FaResponseUnrecognized | FA exit or JSON with no translation row | 9 after a commit call, 5 after a dry run | `fforest fa reconcile --key` |
-| FFOREST-REF-562 | FaCommitIndeterminate | commit sent, acknowledgement lost | 9 | reconcile by key; never resend |
 | FFOREST-REF-563 | FaLinkRefused | an FA crate is added to a forestry graph | 8 | use the bridge |
+
+Pin or digest mismatch and an unrecognized reply after a dry run are §25's FFOREST-REF-505 (exit 8). A lost
+acknowledgement and an unrecognized reply after a commit are FFOREST-REF-506 (exit 9). FA unreachable is
+FFOREST-REF-504 (exit 5). Codes 560–562 are retired unissued.
@@ -734,6 +741,6 @@ ### 34.6 Verbs and what an agent sees (M4 unlock)
-| `fforest fa status` | `--json` | pinned FA revision and digest, reachability, outbox counts by state |
-| `fforest fa prepare` | `--book --period --family` | intents and dry-run plan digests; no effect |
-| `fforest fa commit` | `--plan <digest> --release <token>` | committed ids or a refusal; `Real` books need a release (§28) |
-| `fforest fa reconcile` | `--key <FaKey>` | resolves a pending exposure to committed or absent |
+| `fforest fa pin show` (§25.6) | `--json` | pinned FA revision, binary digest, exit-table digest, reachability |
+| `fforest fa slot list\|show\|prepare\|reconcile <key>` (§25.6) | as §25.6 | as §25.6 |
+| `fforest fa slot commit <key>` | `--plan <digest> --release <token>` | committed entry or a refusal; `Real` books need a release (§28) |
@@ -748,1 +755,2 @@ ### 34.7 Gates and kills
 | GATE-FA-01 | acceptance at the FA pin: … | … | M4 |
+| GATE-FA-02 | `xtask check-runtime-ids` over every workspace; planted negative: an `fa-*` dependency in `fforest-market` | 0 FA packages in any forestry `Cargo.lock`; the planted case fails with FFOREST-REF-563 | M0 (commit 1), every PR |
```

---

### CC-04 — Data-lane refusals: block discipline, duplicates and over-broad codes

**Analysis.**

- **551, 552 and 554 carry data-lane meanings in the 5xx block.** Spine 5xx is "integration: FA bridge,
  FrankenSim worker, external oracles, MCP sidecar"; 2xx is "evidence, data, licence, confidentiality,
  provenance, staleness". INTEGRATION 14 already flags this.
- **Three P5B codes duplicate P2 codes.**
  - 552 ArtifactDigestMismatch (exit 8) duplicates P2 218 DigestMismatch (exit 8; G-LEDGER "a digest fails").
  - 263 UnderpoweredCalibrationClaim duplicates P2 226 LanePowerInsufficient (G-FCST-3; "226 shows n_eff, n_req
    and the date n_req is projected").
  - 258's first half ("lacks hashed first-publication snapshot") duplicates P2 227 ResolutionSnapshotUnpinned,
    whose fix already points at `fforest data mirror` (§33).
  The R1 ownership rule gives the code to the subject's owner: CAS digests and forecast lanes are P2's.
- **252 bundles four conditions behind one fix.** It covers the statutory FIA/TPO re-identification, parcel PII,
  real-entity attribution and Nation attribution. R-04 says "252 is exit 7, statutory under 7 U.S.C. 2276". Parcel
  PII is not covered by § 2276. Nation attribution is P3C FFOREST-REF-411 RealNationInSyntheticWorld (exit 3).
- **261 mixes quarantine row drops with unit pooling.** Units belong to P2 §8 (105 BasisMismatch, 106 LogRuleMix).
- **Placeholders and wrong citations.**
  - "FFOREST-REF-4xx" for OCAP should be P3C 410 SovereignDataWithoutAgreement.
  - "FFOREST-REF-6xx" for sealed truth should be P4 601 (truth access outside the sealer) and 618 (separation
    absent).
  - F.3 cites 301..303 for G-PUBAUTH, but P4 has 320 PublicLaneAuthorshipBarred and 319 UseRestriction.

**Rationale.** An agent's `fix` must be specific, and P2's duplicates must be retired before Appendix I is built.
Moving 551 and 554 into 2xx keeps every data-lane refusal in one block, so `fforest robot-docs refusals` groups them
for the agent. Codes 265–268 are unused in every part (FACT: grep over all parts).

```diff
--- a/planning/plan_parts/P5B.md
+++ b/planning/plan_parts/P5B.md
@@ -266,2 +266,4 @@ ### 33.6 Refusals
-Allocated inside spine §S10 blocks `200–299` (sub-block `251–264`, avoiding collision with Part II's `201–250`) and
-`500–599` (sub-block `551–554`, avoiding collision with P5A's `501–550`). All exit codes strictly match spine §S10.
+Allocated inside spine §S10 block `200–299` (sub-block `251–269`; Part II owns `201–250`), plus one external-oracle
+code in `5xx` (`553`). Retired in favour of their owners: digest mismatch → P2 218; lane power → P2 226; unpinned
+resolution snapshot → P2 227; unit or log-rule pooling → P2 105/106; real Nation in a synthetic world → P3C 411.
@@ -272 +274,3 @@
-| `FFOREST-REF-252` | `ConfidentialityOrPiiViolation` | 7 | FIA de-fuzzing join (`7 U.S.C. § 2276`), unstripped parcel PII token, TPO mill inversion, or real-entity/Nation attribution on synthetic data. | Strip PII in quarantine; aggregate to analog stand (`Analog-*`); drop `PLT_CN` join. |
+| `FFOREST-REF-252` | `StatutoryConfidentialityJoin` | 7 | Join or render that could recover FIA plot locations (perturbed `PLT_CN` to 3DEP/NAIP/parcel/pixel), TPO mill-level values, or NWOS microdata (`7 U.S.C. § 2276`). A sub-radius join that is not a recovery attempt is P2 120. | Aggregate to an analog stand or county; drop the join. |
+| `FFOREST-REF-265` | `ParcelPiiUnstripped` | 7 | Parcel owner name or mailing-address token detected after quarantine. | Re-run `fforest data quarantine` with the parcel dialect's strip list. |
+| `FFOREST-REF-266` | `RealEntityAttribution` | 7 | A synthetic artifact names or brands a real company (Nations: P3C 411). | Use the registered `Analog-*` alias. |
@@ -278 +282 @@
-| `FFOREST-REF-258` | `VintageOrRevisionConflict` | 6 | Resolution target lacks hashed first-publication snapshot, or retroactive modification conflicts with `OutcomeVintageRule`. | Resolve against pinned `snapshot_sha256`; log revision as separate event. |
+| `FFOREST-REF-258` | `VintageRevisionConflict` | 6 | A retroactive source revision (e.g. FIADB `MODIFIED_DATE`) conflicts with the stream's bound `OutcomeVintageRule`. A missing snapshot is P2 227. | Log the revision as a separate event; resolve on the bound vintage. |
@@ -281 +285 @@
-| `FFOREST-REF-261` | `QuarantineDropOrUnitMix` | 8 | Quarantine parser dropped rows (`rows_dropped > 0`) or attempted silent unit/basis pooling (e.g. Doyle MBF + short tons). | Fix dialect row; keep native `Qty` bases separate (`E234`). |
+| `FFOREST-REF-261` | `QuarantineRowDrop` | 8 | `rows_dropped > 0`. Silent unit or log-rule pooling is P2 105/106. | Fix the dialect row; re-run quarantine. |
@@ -283 +287 @@
-| `FFOREST-REF-263` | `UnderpoweredCalibrationClaim` | 3 | … | … |
+(263 retired unissued: P2 FFOREST-REF-226 LanePowerInsufficient.)
@@ -285,4 +289,3 @@
-| `FFOREST-REF-551` | `MissingRegisteredArtifact` | 8 | Registered mirror file or corpus member absent from CAS/mirror root (blocks silent stand-ins, `E066`). | Run `fforest data mirror --source <id>` or restore pinned CAS object. |
-| `FFOREST-REF-552` | `ArtifactDigestMismatch` | 8 | File SHA-256 differs from `DataSourceRecord.content_sha256` on open. | Re-verify mirror integrity; never overwrite a pinned vintage in place. |
+| `FFOREST-REF-267` | `MissingRegisteredArtifact` | 8 | Registered mirror file or corpus member absent (blocks silent stand-ins, `E066`). A digest mismatch on open is P2 218. | Request `fforest data mirror --source <id>` (mirror account, §33.7) or restore the pinned CAS object. |
 | `FFOREST-REF-553` | `OracleLanePreprocessorFailure` | 5 | … | … |
-| `FFOREST-REF-554` | `ResolverEndpointUnavailable` | 5 | Scheduled public resolver fetch returned HTTP 4xx/5xx or exceeded retry budget (e.g., broken URL, rate limit). | Record missed-release event; check `KILL-DATA-01/02` trigger window. |
+| `FFOREST-REF-268` | `ResolverEndpointUnavailable` | 5 | Scheduled resolver fetch returned HTTP 4xx/5xx or exceeded its retry budget. | Record a missed-release event; check the `KILL-DATA-01/02` window. |
@@ -257 +260 @@ (G-DATA-CONF row)
-| `G-DATA-CONF` | … | Refuse (`FFOREST-REF-252`, exit 7; OCAP cross-ref `FFOREST-REF-4xx`) |
+| `G-DATA-CONF` | … | Refuse (`FFOREST-REF-252`, `265`, `266`, exit 7); missing OCAP token → P3C `FFOREST-REF-410` (exit 7); real Nation label → P3C `411` (exit 3) |
@@ (ADR-DATA-10, INV-DATA-6, F.4: every `551`/`552` becomes `267`/P2 `218`)
@@ -721 +721 @@ (F.3 MNPI row)
-| … | `FFOREST-REF-301..303` (exit 7); … |
+| … | `FFOREST-REF-301..303` walls, `319` use restriction, `320` public-lane authorship (G-PUBAUTH) (exit 7); … |
@@ -722 +722 @@ (F.3 sealed-truth row)
-| … | Enforced by `GATE-SEAL-01` and `FFOREST-REF-6xx`; … |
+| … | Enforced by `GATE-SEAL-01`, `FFOREST-REF-601` (truth access outside the sealer) and `618` (separation absent); … |
--- a/planning/plan_parts/P5A.md
+++ b/planning/plan_parts/P5A.md
@@ -200,3 +200,3 @@ ### 30.9 Refusals
-The 5xx block (spine §S10) is shared inside Part V and with §25. Sub-ranges: 501–512 §25 (FA content, declared by
-that part); 515–525 and 530–538 this part; 550–554 §33 (data lane); 560–563 §34 (FA transport). B5's draft 502/505
-meanings are not reissued here.
+(Replaced by the sub-range table in CC-12.)
```

---

### CC-05 — Mirrors and resolver snapshots must be written by a non-agent account; INV-DATA-7 overclaims

**Analysis.** P2 §10.6 says resolution inputs come "only from mirrored snapshots in the ingest closure (§33), which
the agent account cannot write". P5B lists `fforest data mirror` and `fforest resolver snapshot` as M0 verbs. Its
"may / may not" list neither grants nor forbids them, and no verb row says which OS user runs it. If an agent can run
`resolver snapshot`, it writes the outcome it is scored against, and the honesty loop (INV-P4) is void.

INV-DATA-7 claims held-out VAL partitions "compiled from public corpora reside under `fforest-sealer`". But the
*values* are public: an agent with network access can fetch FIADB. What can be sealed is the *selection*: which
plots, periods or regions are held out, plus the generator seeds. ADJ X1 ruling 5 already says obfuscation proves
nothing, and P4 has no network-egress rule for confirmation sessions (grep: none).

**Rationale.** This keeps the data lane consistent with INV-P1, INV-P4 and P2 §10.6, and it states only what the
design can deliver.

```diff
--- a/planning/plan_parts/P5B.md
+++ b/planning/plan_parts/P5B.md
@@ -249,2 +249,6 @@ ### 33.5 Invariants and guards
-- **INV-DATA-7 (Sealed-truth partition, `INV-P1`).** Held-out `VAL` partitions and sealed confirmation world seeds
-  compiled from public corpora reside under `fforest-sealer`, unreadable by the agent OS account.
+- **INV-DATA-7 (Selection-sealed holdouts, `INV-P1`).** The *selection* of held-out units, the generator seeds and
+  the confirmation-world parameters derived from public corpora reside under `fforest-sealer`. The underlying
+  public values are not secret. A gate on public data is therefore valid only if it is prospective
+  (register-before-resolve, P2 §10) or scores sealed generator worlds with held-out lineage (ADR-GYM-10). Whether
+  confirmation sessions run without network egress is OPEN-DATA-9 (owner: §27/§28; default: no egress).
+- **INV-DATA-9 (Mirror writers).** `mirror/`, `exchange/` and resolver snapshots are written only by the
+  `fforest-mirror` role: a human-run job, or a service running under a non-agent OS user (the host setup that
+  P7 M0 already requires). The agent account has read-only access to them.
@@ -300,1 +304,1 @@ ### 33.7 Agent surface and verbs
-| Verb | Milestone | Key flags | What an agent sees / returns |
+| Verb | Milestone | Runs as | Key flags | What an agent sees / returns |
@@
-| `fforest data mirror` | M0 | `--manifest <toml>`, … |
+| `fforest data mirror` | M0 | mirror role (`kind = admin`, `mcp.excluded`) | `--manifest <toml>`, … |
@@
-| `fforest resolver snapshot` | M0 | `--stream <id>`, … |
+| `fforest resolver snapshot` | M0 | mirror role (`kind = admin`, `mcp.excluded`) | `--stream <id>`, … |
@@ -318,1 +322,3 @@
-- **May not:** Bypass `T4Banned` refusals; run `PLT_CN`-to-pixel/lidar/NAIP joins; …
+- **May not:** run `data mirror` or `resolver snapshot`, or write under `mirror/` or `exchange/` (P4 FFOREST-REF-304:
+  a missing human authority token; an agent may *request* a mirror run, and the request is logged); bypass
+  `T4Banned` refusals; run `PLT_CN`-to-pixel/lidar/NAIP joins; …
```

---

### CC-06 — Transitive hazards of fsci 0.5.1 and fnx 0.4.1 that INV-CX-1 and P-2 cannot see

**Analysis (FACT, crates.io API 2026-11-28 and `git show v0.4.1:` / `v0.5.1:`):**

| Crate @ pin | Non-optional dependency | Consequence in main |
|---|---|---|
| `fsci-runtime 0.5.1` (under every fsci crate) | `serde_json ^1.0.154` with features `preserve_order`, `float_roundtrip` | Cargo unifies features. Once any fsci crate is in the graph, forestry's `serde_json::Map` becomes insertion-ordered, so canonical JSON that relies on Map order changes its digests (INV-P5; P2 FMT-CLAIM-1 ids; P4 canonical-JSON byte budgets) |
| `fsci-sparse 0.5.1` (under `fsci-opt`, so under `linprog`/`milp`) | `rayon ^1.12.0`, `nalgebra ^0.35`, `sha2 ^0.10.9` | a global thread pool outside `fforest-runtime`; sha2 0.10 next to asupersync's sha2 0.11 |
| `fnx-algorithms 0.4.1` | `rayon 1.10`, `mt19937`, `rand_core 0.10.1` | same thread-pool concern at M2 |
| `fnx-runtime 0.4.1` | `sha2 0.10.9`; optional `asupersync >=0.3.4, <0.7` behind `asupersync-integration` | the feature is on fnx-runtime, not fnx-algorithms; turning it on would add a second runtime id |
| `asupersync 0.7.0` | `sha2 0.11` (and about 30 others, CC-07) | with fsci or fnx present, `multiple-versions = "deny"` fails on sha2 unless a skip is pre-registered |

**Rationale.** These failures are silent: digests drift, threads appear and duplicate versions show up only when a
crate is first admitted. They should be found at admission, not by bisecting a replay mismatch at M2.

```diff
--- a/planning/plan_parts/P5A.md
+++ b/planning/plan_parts/P5A.md
@@ -103,2 +103,2 @@ (stack-lock rows)
-| FF-SCI-00 | frankenscipy | Consume | main, ingest | `=0.5.1`, per crate imported | named modules | first use |
-| FF-NX-00 | franken_networkx | Consume | main | fnx-algorithms `=0.4.1`, `asupersync-integration` off (ADJ X3 ruling 8) | `fforest-market::woodflow` | M2 |
+| FF-SCI-00 | frankenscipy | Consume | main, ingest | `=0.5.1`, per crate imported; transitive `serde_json` features, `rayon`, `nalgebra`, `sha2 0.10.9` recorded at admission | named modules | first use |
+| FF-NX-00 | franken_networkx | Consume | main | fnx-algorithms `=0.4.1`; fnx-runtime's `asupersync-integration` off (it requires asupersync `<0.7`: a second id) | `fforest-market::woodflow` | M2 |
@@ -126,0 +127,12 @@ (after P-3)
+- **P-7. Admission records transitive effects.** A Consume row is `admitted` only with three facts recorded.
+  (a) Feature unification: every feature a dependency forces on a crate forestry also uses. Today fsci-runtime
+  forces `serde_json/preserve_order` and `float_roundtrip`. (b) Thread pools: rayon in fsci-sparse and
+  fnx-algorithms. (c) Duplicate versions, each with a `deny.toml` skip pair. Today sha2 0.10.9 (fsci-sparse,
+  fnx-runtime) next to 0.11 (asupersync).
+- **P-8. Canonical bytes never come from a dependency's container order.** Canonical JSON (claim ids, envelopes,
+  briefs) is written by `fforest-core::canonical`: keys sorted bytewise, floats in a fixed shortest-round-trip
+  format, integers as written. It never relies on `serde_json::Map` iteration.
+- **P-9. Thread pools in dependencies.** Each fsci or fnx entry point a kernel calls is listed in its CONTRACT
+  with its rayon use (grep at the pin) [U: which entry points use rayon]. Its replay digest must be equal at
+  `RAYON_NUM_THREADS=1` and `=4`. If not, the call carries P2 §12's weaker determinism class.
@@ -237,1 +249,3 @@ (GATE-SUB-01 arithmetic)
-- **Arithmetic.** Deterministic checks; the record lists planted negatives that must fail CI: fsqlite added to
+- **Arithmetic.** Deterministic checks. Admission probes for FF-SCI-00 (first use) and FF-NX-00 (M2): the
+  canonical-JSON goldens are byte-equal with and without an fsci crate in the graph; the replay digest of each
+  listed entry point is equal at 1 and 4 rayon threads. The record lists planted negatives that must fail CI: fsqlite added to
```

---

### CC-07 — asupersync 0.7.0's real dependency closure; pin the slim profile

**Analysis (FACT).** At `v0.7.0`, asupersync's `[dependencies]` holds **31 non-optional crates**:

- thiserror, portable-atomic, crossbeam-queue, parking_lot, slab, smallvec, pin-project;
- rmp-serde, serde, serde_json, memchr, getrandom, hex, unicode-normalization, bincode-next;
- **franken-decision, franken-evidence, franken-kernel**;
- tempfile, base64, nkeys, sha1, sha2, hmac, subtle, zeroize, crc32fast, hashbrown, futures-lite, sysinfo, prost.

`franken_kernel/src/lib.rs:528` defines `pub struct Cx`. So:

1. "memchr, portable-atomic, slab, smallvec (pulled by asupersync with defaults off)" is wrong (CC-02 fixes the
   allowlist sentence).
2. franken-kernel, -evidence and -decision are **in main's graph by construction**. "Never in main:
   `franken_kernel::Cx`" and ADR-SUB-08's "Pattern" can only mean "never imported or named by a forestry crate".
3. REF-522 ClosureCrossing ("a sibling crate banned from main") and GATE-SUB-01's "a licence row per rider crate"
   will fire on asupersync's own dependencies unless the rows exist.
4. Features. `runtime-core` and `native-runtime` are empty features (`Cargo.toml:173–174`). The module gates
   apply only under `slim-runtime-profile` (`:199`; e.g. `src/lib.rs:212`
   `#[cfg(any(not(feature = "slim-runtime-profile"), feature = "service-protocols"))] pub mod http;`). Naming
   only `runtime-core` and `native-runtime` with defaults off still compiles HTTP, WebSocket, gRPC and process.
   LabRuntime is not gated (`src/lib.rs:215`, `:455`), so GATE-SUB-01's LabRuntime test is unaffected.

**Rationale.** The facts have to be right before the first `cargo metadata` gate runs. Otherwise GATE-SUB-01 fails on
day one, or someone weakens the check to make it pass.

```diff
--- a/planning/plan_parts/P5A.md
+++ b/planning/plan_parts/P5A.md
@@ -86,2 +86,3 @@ ### 30.5 Closures
-- **Never in main:** any FrankenSim crate, fsqlite, fastmcp, any FA crate, external geo crates, PROJ/GDAL/PDAL
-  FFI, `franken_kernel::Cx`, `fs_exec::Cx`, `fsqlite_types::cx::Cx`.
+- **Never in main:** any FrankenSim crate, fsqlite, fastmcp, any FA crate, external geo crates, PROJ/GDAL/PDAL
+  FFI. **Never named by a forestry crate:** `franken_kernel::Cx`, `franken_decision`, `franken_evidence` (all three
+  are non-optional dependencies of asupersync 0.7.0 and so are present in the graph), `fs_exec::Cx`, `fsqlite_types::cx::Cx`.
@@ -102 +103 @@ (FF-AS-00)
-| FF-AS-00 | asupersync | Consume | main | `=0.7.0`, defaults off, `runtime-core` + `native-runtime` [U: set fixed at admission] | `fforest-runtime` | M0 WP-00 |
+| FF-AS-00 | asupersync | Consume | main | `=0.7.0`, `default-features = false`, `features = ["slim-runtime-profile"]` (`Cargo.toml:199`; gates http and process, `src/lib.rs:212`), plus `process` only if `fforest-runtime` spawns through asupersync; 31 non-optional transitive crates recorded with licence rows | `fforest-runtime` | M0 WP-00 |
@@ -105 +106 @@ (FF-FK-00)
-| FF-FK-00 | franken-kernel/-evidence/-decision | Pattern | — | `=0.7.0` if admitted | — | ADR-SUB-08 |
+| FF-FK-00 | franken-kernel/-evidence/-decision | Pattern for design; present transitively via FF-AS-00 | main (transitive) | `=0.7.0` (asupersync's) | importable by no forestry crate (`xtask check-caps`) | ADR-SUB-08; direct admission is OPEN-SUB-FK |
@@ -180,3 +181,3 @@ ### 30.8
-- **INV-CX-4.** `franken_kernel::Cx` and `fs_exec::Cx` never appear in main. `fsqlite_types::cx::Cx` appears only in
-  ingest, behind `fsqlite::blocking` (a current-thread runtime owned by the calling thread,
+- **INV-CX-4.** No forestry crate names `franken_kernel::Cx` (present transitively, `franken_kernel/src/lib.rs:528`)
+  or `fs_exec::Cx` (absent from main). `fsqlite_types::cx::Cx` appears only in ingest, behind `fsqlite::blocking` (a current-thread runtime owned by the calling thread,
@@ -213 +214 @@ (REF-522)
-| FFOREST-REF-522 | ClosureCrossing | main crate depends on an ingest, worker or mcp crate, or a sibling crate banned from main | 8 | exchange a content-addressed artifact |
+| FFOREST-REF-522 | ClosureCrossing | a main crate depends on an ingest, worker or mcp crate; a banned sibling crate appears in main other than through FF-AS-00's recorded transitive set; or a forestry crate names a never-named path | 8 | exchange a content-addressed artifact (INV-SUB-1) |
```

---

### CC-08 — MVC-0 must contain what its M0–M1 consumers read

**Analysis.**

1. **DEM.** R-09: "MVC-0 is DEM-only; the CHM comes with MVC-1." P3A §13 step 6: "Derive terrain from 3DEP: 30 m
   everywhere, 10 m sparse tiles where an SMZ or slope rule reads it." R-10 stores slope·cos and slope·sin of
   aspect, and the M-FVS-SN `DGCONS` term reads slope and aspect. P5B's MVC-0 says "No 3DEP CHM/lidar", and its
   E.3 3DEP row is tagged `MVC-1` only. So **no DEM is in MVC-0**.
2. **FIADB MS and AL.** P3A GATE-GROW-HOLDOUT-01 is **M1 [month 6]** on "multi-state Gulf South (TX, LA, MS, AL)".
   MVC-0 has FIADB TX and LA only; MS and AL sit in MVC-1, although the M0 Week-1 mirror already fetches them.
3. **ECOMAP.** R-05 makes the USFS ECOMAP subsections the EcoUnitCode source and asks for an Appendix E row; P5B has
   none (P3A step 8: "[U: source pinned in §33]"). FACT: the EDW datasets page lists both "Ecomap Subsections 2007"
   and "Ecomap 2025". FVS-SN's `sn/dgf.f` says "THE ORIGINAL ASSIGNMENT WAS UPDATED TO INCLUDE 1995 AND 2007
   ECOUNIT CODES" (GitHub `main`; P3A cites the block at `:1039–1112` at `5315d09e`). The pin must be the **2007**
   edition until a 2025↔2007 crosswalk is checked [U: whether 2025 changed codes].
4. **Roads and diesel.** "TIGER/USFS EDW roads" and "EIA diesel" appear in MVC-0 with no Appendix E row or
   endpoint. EDW roads cover only National Forest System roads, so private East-Texas haul cells need TIGER/Line.
5. **Milestone labels.** "MVC-1 (M2–M3, Months 6–18)" contradicts the spine calendar (M1 = month 6, M2 = 12). Full
   FS-1 at M2 means MVC-1 is built during months 6–12.

**Rationale.** Every M0–M1 gate must have a source in the corpus that is pinned for its milestone. Otherwise the
implementing agent either fetches ad hoc, against ADR-DATA-04, or the gate cannot run.

```diff
--- a/planning/plan_parts/P5B.md
+++ b/planning/plan_parts/P5B.md
@@ -348 +348 @@ (MVC-0 row; unchanged text elided as …)
-| **`MVC-0`** *(M0–M1, Months 0–6, Wedge 1)* | **FIADB** SQLites (`TX, LA`, pinned `EVALID`, `STDORGCD=1` planted + `0` natural loblolly); … **TIGER/USFS EDW** roads; … **EIA diesel**; … *No 3DEP CHM/lidar (moved to `MVC-1`; synthetic cruise obs model in `MVC-0`, `ADJ X4 #7`); …* | … |
+| **`MVC-0`** *(M0–M1, months 0–6, Wedge 1)* | **FIADB** SQLites (`TX, LA, MS, AL`, pinned `EVALID`, `STDORGCD=1` planted + `0` natural loblolly; MS/AL for GATE-GROW-HOLDOUT-01 at M1); **3DEP DEM** (1 arc-second ≈ 30 m everywhere; 1/3 arc-second ≈ 10 m tiles only where an SMZ or slope rule reads them; R-09, P3A §13 step 6); **ECOMAP Subsections 2007** (EcoUnitCode, R-05; the edition FVS-SN `dgf.f` codes); … **Census TIGER/Line** roads (private land) + **USFS EDW** roads (NFS only); … **EIA weekly retail diesel, PADD 3 Gulf Coast**; … *No 3DEP lidar point clouds or CHM (MVC-1; synthetic cruise obs model in `MVC-0`, `ADJ X4 #7`); …* | … |
@@ -349 +349 @@
-| **`MVC-1`** *(M2–M3, Months 6–18, Full FS-1 + Spatial FS-2)* | Adds **3DEP** 1 m DEM/CHM + lidar metrics (`E288`, `ADJ X4 #7`); **FIADB** (`GA, AL, MS, OR, WA`); …
+| **`MVC-1`** *(built M1→M2, months 6–12, for full FS-1 at M2; PNW/BC FS-2 additions by M3, month 18)* | Adds **3DEP** lidar point clouds (COPC), 1 m DEM and CHM + lidar metrics (`E288`, `ADJ X4 #7`); **FIADB** (`GA, OR, WA`); …
@@ -507 +507 @@ (E.3 3DEP row)
-| **3DEP Lidar & DEMs** (USGS) | … | Public domain (`T1`, `E288`) | **V** (`E288`) | Yes | `SEED, CON` (`MVC-1`) | `<= 15 yr` vintage spread, mixed leaf-on/off (`E260`); deferred to `MVC-1` (`ADJ X4 #7`); never join to fuzzed FIA `PLT_CN`. |
+| **3DEP Lidar & DEMs** (USGS) | … | Public domain (`T1`, `E288`) | **V** (`E288`) | Yes | `SEED, CON`: DEM 1 and 1/3 arc-second in `MVC-0`; point clouds, 1 m DEM, CHM in `MVC-1` | `<= 15 yr` vintage spread, mixed leaf-on/off (`E260`); lidar/CHM deferred to `MVC-1` (`ADJ X4 #7`); never join to fuzzed FIA `PLT_CN`. |
@@ (E.2, new row after FACTS/EDW)
+| **ECOMAP Subsections 2007** (USFS; National Hierarchical Framework of Ecological Units) | CONUS domain → subsection polygons; `EcomapSubsections 2007` and `Ecomap 2025` both on EDW | Public domain (`T1`) | **V** (EDW page 2026-11-28) | No | `SEED, CON` (`MVC-0`) | Pin **2007**: FVS-SN `sn/dgf.f` maps "1995 and 2007 ECOUNIT codes"; 2025 only after a code crosswalk is checked (OPEN); unknown subsection → `Known::Unknown`, never defaulted (P3A step 8, R-05). |
@@ (E.3, new rows)
+| **Census TIGER/Line roads** (US Census Bureau) | All US; annual vintages; `PRIMARYROADS`/`ROADS` per county | Public domain (`T1`) | **V** (URL 2026-11-28) | Yes | `SEED` (`MVC-0`) haul network | Geometry is not a weight-limit or surface record; MTFCC class only. Pair with state DOT inventories in `MVC-1`. |
+| **EIA Gasoline and Diesel Fuel Update** (EIA) | Weekly retail on-highway diesel by PADD (PADD 3 Gulf Coast) | Public domain (`T1`) | **V** (URL 2026-11-28) | Yes | `DRV` (`MVC-0`) haul cost | Weekly and revised; resolves under `FirstPublicationHashed`. |
@@ (E.7 endpoint index additions)
+ · ECOMAP `https://data.fs.usda.gov/geodata/edw/datasets.php` · TIGER/Line
+  `https://www.census.gov/geographies/mapping-files/time-series/geo/tiger-line-file.html` · EIA diesel
+  `https://www.eia.gov/petroleum/gasdiesel/`
```

R-22 is satisfied: Daymet is already in MVC-0, so P3A's OPEN-GROW-14 can close on Daymet.

---

### CC-09 — Apply R-02 and close the FVS licence question as FACT

**Analysis.**

- **R-02 is not applied.** R-02 ruled: "M-FVS-SN (the Rust lift) is primary. FVS is an Oracle by subprocess, and
  `FVS-SN-Surrogate@digest` is the KILL-GROW-LIFT fallback." P5B ADR-DATA-08 still names the surrogate as "the
  fast action-responsive member" of the sealed truth family. GATE-DATA-03 still gates M1 on surrogate agreement.
- **The licence question is answered.** FACT: FVS `license.txt` on GitHub `main` says at lines 3–7 that the
  software is US public domain, "released without any conditions upon its use", and at lines 14–20 that
  third-party components keep their own licences. P3A cites the same lines at `5315d09e`, and INTEGRATION 1 asks
  to close OPEN-DATA-2. E.1 #4, E.6 and F.1 still say "unconfirmed".
- **The open item is duplicated.** P3A OPEN-GROW-13 already owns the third-party audit and the Linux build receipt.
- **Milestone notation.** GATE-DATA-03's "M0 M2 / M1" mixes Month 2 with milestone M2 (= month 12).
- **HiGHS.** "HiGHS MIT [U]" can drop its [U]: FACT, `LICENSE.txt` on master reads "MIT License".

**Rationale.** These fix a contradiction with a binding ruling, and remove an OPEN item whose evidence already exists.

```diff
--- a/planning/plan_parts/P5B.md
+++ b/planning/plan_parts/P5B.md
@@ -106,5 +106,6 @@ ### 33.3 Decisions
-- **ADR-DATA-08 — Offline FVS subprocess oracle and certified surrogate (`DESIGN`; `ADJ X4 #8`, `E286`).**
-  `FVS-SN` runs strictly as a pinned `T3` Linux subprocess oracle during offline fixture generation and calibration
-  until `OPEN-DATA-2` confirms its repository licence. Inside the sealed gym truth family, the fast action-responsive
-  member is explicitly named `FVS-SN-Surrogate@digest`, fitted offline to FVS-SN runs and bounded by a held-out
-  action-grid agreement gate (`GATE-DATA-03`), with surrogate residual error carried inside the family, never hidden.
+- **ADR-DATA-08 — FVS is an offline Oracle; the lift is the truth member (`DESIGN`; R1 R-02, `ADJ X7 #5/#9`).**
+  FVS (US public domain, `license.txt:3–7`; third-party components excepted `:14–20`, pin `5315d09e`) runs only as
+  a pinned Linux subprocess Oracle, outside every Cargo graph, for fixtures and parity (GATE-GROW-ORACLE-01, §14).
+  The sealed truth family uses the M-FVS-SN Rust lift. `FVS-SN-Surrogate@digest` enters only if KILL-GROW-LIFT
+  fires, and then carries its residual inside the family. The data lane supplies FVS inputs and archives outputs;
+  it owns no growth gate.
@@ -400 +401 @@ (GATE-DATA-03)
-| `GATE-DATA-03` | Gate (Corpus & Oracle) | `MVC-0` builds cleanly with `rows_dropped == 0`, `EVALID` single-evaluation checks passing, `OutcomeVintageRule` bound on all streams, oracle-lane Landbase compiled by Month 2 (`ADJ X4 #7`), and `FVS-SN-Surrogate@digest` matching offline `FVS-SN` subprocess within pre-registered MAE/bias band on held-out action grid (`ADJ X4 #8`). | Re-fit surrogate or widen truth-family residual band; never hide error. | M0 M2 / M1 |
+| `GATE-DATA-03` | Gate (Corpus) | `MVC-0` builds cleanly with `rows_dropped == 0`, `EVALID` single-evaluation checks passing, `OutcomeVintageRule` bound on all streams, every M0–M1 consumer's source present (CC-08), and the oracle-lane Landbase compiled (`ADJ X4 #7`). FVS parity is P3A's GATE-GROW-ORACLE-01. | Fix the failing source or its dialect; never substitute. | Landbase part: month 2 (inside M0). Full corpus: M1 (month 6). |
@@ -426 +427 @@ (OPEN-DATA-2)
-| `OPEN-DATA-2` | Confirm exact `LICENSE` text in `USDAForestService/ForestVegetationSimulator`, Linux `gfortran`/CMake build hash, and Sep 2026 release status (`E286`, `OPEN-B5-2`). | Substrate Lead | M0 Week 4 | Pinned commit SHA + `LICENSE` digest + container build receipt. | Isolate FVS strictly as `T3` offline subprocess oracle; never link Fortran/C into Rust. |
+| `OPEN-DATA-2` | Closed as FACT (licence: `license.txt:3–7`, US public domain; third-party carve-out `:14–20`). The build receipt and third-party audit are P3A OPEN-GROW-13. | — | — | — | — |
@@ -472,2 +473,2 @@ (E.1 #4)
-4. **FVS (`E286` vs `E256`):** Website lists `FVSxx.exe` and open-fvs GitHub without licence or Sep 2026 release note;
-   licence remains unconfirmed (`OPEN-DATA-2`).
+4. **FVS (`E286` vs `E256`):** The GitHub `license.txt` declares US public domain (`:3–7`) with a third-party
+   carve-out (`:14–20`); the third-party audit and Linux build are P3A OPEN-GROW-13.
@@ -556 +557 @@ (E.6 FVS row)
-| **FVS** (…) | … | GitHub `USDAForestService/ForestVegetationSimulator`; licence unconfirmed (`T3`, `OPEN-DATA-2`) | **P** (`E286`) | Offline Linux subprocess oracle + `FVS-SN-Surrogate@digest` (`ADJ X4 #8`); …
+| **FVS** (…) | … | GitHub `USDAForestService/ForestVegetationSimulator`; US public domain (`license.txt:3–7`), third-party components unaudited (P3A OPEN-GROW-13); posture Oracle (subprocess) | **V** | Offline Linux subprocess Oracle for parity; the truth member is the M-FVS-SN lift (R-02); surrogate only under KILL-GROW-LIFT; …
@@ -671 +672 @@ (F.1 FVS row)
-| **FVS** (…) | Pinned GitHub commit | **Unconfirmed (`E286`)** | `T3` offline subprocess oracle only; never link Fortran/C into Rust (`ADR-DATA-08`). | `OPEN-DATA-2` |
+| **FVS** (…) | `5315d09e` | US public domain (`license.txt:3–7`); third-party components under their own licences (`:14–20`) | Oracle (offline subprocess); never linked. The lifted equations carry a provenance header (P3A). | P3A OPEN-GROW-13 |
@@ -673 +674 @@ (F.1 HiGHS)
-… HiGHS MIT `[U]` …
+… HiGHS MIT (`LICENSE.txt`, verified 2026-11-28) …
```

---

### CC-10 — The licence rider must not block M0 exit; the release check needs a mechanism an agent can run

**Analysis.**

- **P5A blocks M0 exit, which nothing else does.** P5A OPEN-SUB-RIDER's fail-closed default ends with "M0 does
  not exit without the owner's recorded confirmation (REF-521)". The D-14 ruling (disagreement register: "default:
  FrankenForestry ships under the suite's licence with the rider unmodified"), P7 §40.2 ("The default holds until
  the owner decides") and R-08 (`doctor` "reports, never blocks") all keep the default and do not block.
- **P5B F.1 and F.4 still carry the superseded default.** They say "internal use only, zero redistribution …
  until written owner/counsel disposition", and F.4 makes the release job fail until OPEN-SUB-RIDER closes.
  INTEGRATION 14 calls this stale.
- **The rider range is understated.** P5A cites the rider as `LICENSE:12–44`. FACT: it runs from `:12`
  ("ADDITIONAL RIDER") to `:62`: termination at `:46–49`, injunctive relief and fees at `:51–56`, the "Affiliate"
  definition at `:58–62`. `:64–73` is the ordinary MIT notice and disclaimer. Lines 12–73 are byte-equal across
  asupersync, frankensqlite, frankenscipy, frankensim, franken_networkx, franken_accounting and fastmcp_rust (FACT,
  `shasum`).
- **"A distribution target that is a Restricted Party" cannot be checked mechanically.** No registry of
  distribution targets exists. A fail-closed **allowlist** of distribution targets, owner-signed, is checkable.

**Rationale.** These changes remove a block on M0 that contradicts the lead, the ruling and the milestone plan, and
make G-RIDER something an agent can run. The plan still offers no reading of the licence.

```diff
--- a/planning/plan_parts/P5A.md
+++ b/planning/plan_parts/P5A.md
@@ -140,3 +140,4 @@ ### 30.7 The licence rider (ruling D-14)
-- **FACT.** The rider (`asupersync/LICENSE:12–44`) defines "Restricted Parties" (`:18`); defines "use" to include
-  executing, benchmarking, testing and incorporation into an "evaluation harness, or pipeline for machine learning
-  or other automated systems" (`:34–39`); and requires any distribution to include the rider unmodified (`:41–44`).
+- **FACT.** The rider (`asupersync/LICENSE:12–62`) defines "Restricted Parties" (`:18–22`); defines "use" to include
+  executing, benchmarking, testing and incorporation into an "evaluation harness, or pipeline for machine learning
+  or other automated systems" (`:34–39`); requires any distribution to include the rider unmodified (`:41–44`);
+  and sets termination (`:46–49`), remedies (`:51–56`) and "Affiliate" (`:58–62`).
@@ -151,4 +152,6 @@
-- **G-RIDER (DESIGN).** `xtask check-licences` reads each dependency's `LICENSE` text, not only its SPDX field,
-  needs a licence row per rider crate, and checks that FrankenForestry's own `LICENSE` and every release artifact
-  carry the rider byte-equal to the pinned asupersync text. A release that omits or alters the rider, or a
-  distribution target that is a Restricted Party, is refused (FFOREST-REF-521).
+- **G-RIDER (DESIGN).** `xtask check-licences` reads each dependency's `LICENSE` text, not only its SPDX field,
+  needs a licence row per rider crate (including asupersync's transitive franken-* crates, CC-07), and checks that
+  FrankenForestry's own `LICENSE` and every release artifact contain `asupersync/LICENSE:12–62` byte-equal.
+  Distribution targets come from `registries/distribution_targets.toml`, an owner-signed allowlist that starts
+  empty. A release that omits or alters the rider, or names a target not on the allowlist, is refused
+  (FFOREST-REF-269, CC-12).
@@ -252 +255 @@ (OPEN-SUB-RIDER)
-| OPEN-SUB-RIDER | … | owner (copyright holder, `LICENSE:3` [U: same person]) | M0 | ship under the suite's licence with the rider unmodified; no distribution to Restricted Parties; M0 does not exit without the owner's recorded confirmation (REF-521) |
+| OPEN-SUB-RIDER | … | owner (copyright holder, `LICENSE:3` [U: same person]) | M0 (decision due; does not gate M0 exit, R1 R-08, P7 §40.2) | ship under the suite's licence with the rider unmodified; the distribution allowlist stays empty; `fforest doctor` reports the item until the owner records a decision |
--- a/planning/plan_parts/P5B.md
+++ b/planning/plan_parts/P5B.md
@@ -659,3 +659,3 @@ ### F.1
-… Distribution posture is
-governed by `OPEN-SUB-RIDER` (`ADJ X2`): **fail-closed default = internal use only, zero redistribution of compiled
-binaries, and zero public hosted MCP endpoints until written owner/counsel disposition.**
+… Distribution posture is
+governed by `OPEN-SUB-RIDER` (ruling D-14, P5A §30.7): **default = ship under the suite's licence with the rider
+unmodified; distribution only to targets on the owner-signed allowlist (empty until the owner decides).**
@@ -736 +736 @@ (F.4 last row)
-| Sibling `MIT + OpenAI/Anthropic Rider` | `xtask check-licences` | Policy block (`OPEN-SUB-RIDER`) | Release pipeline gate | Release/MCP publish job fails closed until owner/counsel disposition closes `OPEN-SUB-RIDER`. |
+| Sibling `MIT + OpenAI/Anthropic Rider` | `G-RIDER` (`xtask check-licences`) | `FFOREST-REF-269` (exit 7) | GATE-SUB-01 + release pipeline | A release missing `LICENSE:12–62`, or naming a target off `distribution_targets.toml`, fails CI. |
```

---

### CC-11 — Calibration and power rules belong to P2 §10; P5B describes data only

**Analysis.**

- **`gate_eligible_24m` is hand-set.** `ForecastStreamSpec.gate_eligible_24m: bool // true ONLY for FIA plot
  panels & WA DNR/BCTS auctions` contradicts P2 INV-FCST-7 ("`gate_eligible` … computed from the record and lane
  power only").
- **REF-263 and GATE-DATA-04 mix inference regimes.** They use the fixed-n floor `6.18/δ²`, while the honesty loop
  publishes e-process paths. P2 G-FCST-5 refuses studies that mix anytime-valid and fixed-n inference (230
  MixedTestRegime). INTEGRATION 17b notes 155 is the fixed-n figure and ≈ 325 the anytime-valid one.
- **`fforest resolver list` duplicates P2.** It shows "lag bounds, … 24-month power eligibility", which is P2
  `forecast lanes` ("n, ρ̂, n_eff, n_req, MDE and projected date per lane").
- **`baseline_id` duplicates P2.** It sits in the data spec, but P2 INV-FCST-4 registers baselines at forecast
  time.
- **The arithmetic itself is right.** §33.9's numbers reproduce exactly. FACT, `python3`: fixed-n 618.3, 154.6,
  68.7 and 24.7; telescoping factors 1.27, 2.31, 2.80 and 3.97; coverage power 0.208 at n = 6, 0.389 at 12, 0.741
  at 24 and 0.890 at 36; 0.927 against 55% at n = 35. The arithmetic belongs in Appendix D, and the thresholds
  belong in P2.

**Rationale.** One owner for gate eligibility, so the data lane cannot declare a lane powered by fiat.

```diff
--- a/planning/plan_parts/P5B.md
+++ b/planning/plan_parts/P5B.md
@@ -196,11 +196,10 @@ ### 33.4 Types and interfaces
-pub struct ForecastStreamSpec {            // Joins to fforest-ledger ForecastCohort (P02-C11, X4 §3.2)
+pub struct ResolverSourceSpec {            // data side of a P2 §10.4 lane; P2 owns power and eligibility
     pub stream_id: String,                 // "tx.ttpt.pine_saw" | "ga.fia.plot_grm" | "wa.dnr.auction"
     pub region_domain: String,             // Per-domain reporting key; cross-domain pooling banned
     pub cluster_unit: String,              // "release_epoch" | "county_panel" | "business_area_quarter"
     pub unit_basis: String,                // Explicit Qty basis (e.g. "USD/green_short_ton", "USD/MBF_Doyle")
-    pub registration_rule: RegistrationRule,
     pub outcome_vintage_rule: OutcomeVintageRule,
     pub expected_lag_days: (u32, u32),     // Verified min/max lag window (P02 Table)
-    pub gate_eligible_24m: bool,           // true ONLY for FIA plot panels & WA DNR/BCTS auctions
-    pub baseline_id: String,               // Registered in same transaction with identical info set
+    pub cadence: Cadence,                  // monthly | bimonthly | quarterly | annual
+    pub prior_rho: Option<(f64, f64)>,     // ICC range, ASSUMED until P2 measures ρ̂
 }
@@ -310 +309 @@ (§33.7)
-| `fforest resolver list` | M0 | `--domain <region>`, `--gate-eligible-only` | Lists `ForecastStreamSpec` rows with lag bounds, `OutcomeVintageRule`, cluster unit, and 24-month power eligibility. |
+| `fforest resolver list` | M0 | `--domain <region>` | Lists `ResolverSourceSpec` rows (cadence, lag bounds, vintage rule, cluster unit, unit basis). Power, n_req and eligibility: P2 `fforest forecast lanes`. |
@@ -401 +400 @@ (GATE-DATA-04)
-| `GATE-DATA-04` | Gate (Resolution & Power) | Per-domain prospective ledger active from M0 …; `0` positive calibration claims below `n_eff = 35` (`92.7%` power vs `55%`, `b5_gate_arithmetic.py §3`) or positive skill claims below `6.18/δ²` adjusted (`P02`); … | … | M2 (M12) / M4 |
+| `GATE-DATA-04` | Gate (Resolution supply) | Every MVC-0/1 resolver source captured on its cadence with first-publication snapshots and an external anchor; `0` cross-domain pools (`FFOREST-REF-262`); missed releases logged (`268`). Claim thresholds are P2's (G-FCST-3, GATE-FCST-03, anytime-valid n_req). | Any lane below n_req stays `Uncalibrated` (P2 226). | M2 (month 12) / M4 (month 24) |
```

Move §33.9's derivations to Appendix D and keep a pointer here (INTEGRATION 10).

---

### CC-12 — The 5xx sub-range table: MCP transport, 523 vs P4 322, and the licence refusal block

**Analysis.**

- **No MCP transport range exists.** P4 §29.9: "Transport refusals use Part V's 5xx block". Spine 5xx lists "MCP
  sidecar", but P5A allocates no MCP range.
- **523 overlaps P4 322.** P5A 523 NotOnAllowlist ("a crate, member or verb belongs to a later milestone", exit 8)
  overlaps P4 322 ("Verb outside milestone allowlist or world", exit 2). They should be split by time of check:
  build-time registry rows for 523, runtime invocation for 322.
- **521 is a licence refusal outside the licence block.** RiderConditionUnmet is a licence refusal, and spine 2xx
  is the block that names "licence". Moving it next to P5B's G-DATA-LIC codes puts every licence refusal in one
  family.
- **Some 5xx codes fit no spine meaning.** 515–525 (substrate and scope) are build discipline, which spine 5xx
  does not name. Add the words, or move them.

```diff
--- a/planning/plan_parts/P5A.md
+++ b/planning/plan_parts/P5A.md
@@ -200,3 +200,14 @@ ### 30.9 Refusals
-The 5xx block (spine §S10) is shared inside Part V and with §25. …
+The 5xx block (spine §S10, whose wording gains "build discipline: substrate, scope, layers, contracts"):
+
+| Range | Owner | Meaning |
+|---|---|---|
+| 501–512 | §25 (P3C) | FA content and exit translation, incl. transport outcomes 504–506 |
+| 515–525 | §30–§31 | substrate, closures, pins, scope, layers, contracts (521 retired → 2xx 269) |
+| 530–538 | §32 | cards, surfaces, worker |
+| 553 | §33 | external GIS or FVS Oracle failure (other data-lane codes are 2xx) |
+| 563 | §34 | FA crate linked into a forestry graph (560–562 retired → 504–506) |
+| 570–579 | §29.9 (P4 allocates) | MCP sidecar transport |
+| 513–514, 526–529, 539–552, 554–562, 564–569, 580–599 | — | reserved; never reissue a retired number |
@@ -212 +223 @@ (REF-521)
-| FFOREST-REF-521 | RiderConditionUnmet | a release omits or alters the rider, or a distribution target is a Restricted Party | 7 | include the rider unmodified; OPEN-SUB-RIDER is the owner's |
+(521 retired unissued → FFOREST-REF-269 RiderConditionUnmet, 2xx licence block, exit 7: a release omits or alters `LICENSE:12–62`, or names a target off `distribution_targets.toml`.)
@@ -405 +416 @@ ### 31.9 (REF-523)
-| FFOREST-REF-523 | NotOnAllowlist | a crate, member or verb belongs to a later milestone | 8 | wait for the unlock, or draft an allowlist amendment for owner ratification |
+| FFOREST-REF-523 | NotOnAllowlist | build time: a workspace member, crate directory, bin target or `verbs.toml` row belongs to a later milestone (runtime invocation of an absent verb is P4 322) | 8 | wait for the unlock, or draft an allowlist amendment for owner ratification |
```

---

### CC-13 — FrankenSim's lock already has one asupersync id; graduation should key on version equality

**Analysis (FACT).** `git show <rev>:Cargo.lock | grep -n -A1 '^name = "asupersync'` gives the same result at
`f2cc89fb85` (P5A's read), `3da30373cc` (P5B's) and HEAD `17e9a9d6f8`: exactly one `asupersync` 0.6.2 at
`:117–118`, plus `asupersync-macros` 0.6.0 at `:172–173`.

So the claims "its lock holds 0.6.2 and 0.7.0 (`Cargo.lock:117–118,169–170`)", "FrankenSim's (two ids today)",
ADR-FSIM-06's "two asupersync ids" and UA-FSIM-12's "one asupersync id" ask are all stale. GATE-FSIM-01's first
criterion is already **met on count** and **unmet on version**: 0.6.2 is not main's 0.7.0, so the version is what
actually blocks a simbridge in main.

FrankenSim HEAD has also moved twice since `f2cc89fb85` (`git rev-list --count f2cc89fb85..HEAD` = 2), so
INTEGRATION 14's "HEAD `93cb0d8678`" is already stale too.

**Rationale.** A graduation gate keyed on a condition that already holds teaches nothing. Keyed on version equality,
it tracks the real blocker.

```diff
--- a/planning/plan_parts/P5A.md
+++ b/planning/plan_parts/P5A.md
@@ -17 +17 @@ ### 30.1
-| FrankenSim (`f2cc89fb85`) is path-only on nightly-2026-07-06; its lock holds 0.6.2 and 0.7.0 | `frankensim/rust-toolchain.toml:15`; `Cargo.lock:117–118,169–170` |
+| FrankenSim (read at `f2cc89fb85`; HEAD `17e9a9d6f8` on 2026-11-27) is path-only on nightly-2026-07-06; its lock holds one asupersync, 0.6.2 | `frankensim/rust-toolchain.toml:15`; `Cargo.lock:117–118` |
@@ -82 +82 @@ ### 30.5 (worker-fsim row)
-| **worker-fsim** | `worker-fsim/` | nightly-2026-07-06 | FrankenSim's (two ids today) | …
+| **worker-fsim** | `worker-fsim/` | nightly-2026-07-06 | FrankenSim's (one id, 0.6.2, today) | …
@@ -107 +107 @@ (FF-SIM-00)
-| FF-SIM-00 | frankensim | Lift + Data + Worker | main, worker-fsim | git rev at WP-00 (plan read `f2cc89fb85`) | …
+| FF-SIM-00 | frankensim | Lift + Data + Worker | main, worker-fsim | one git rev, fixed at WP-00 and recorded in FMT-CARDPIN-1 and `lifts.toml` (plan read `f2cc89fb85`; App. F.1 cites this row, not its own rev) | …
@@ -485,2 +485,2 @@ ### 32.3 (ADR-FSIM-06)
-  GATE-FSIM-01.** Why: Component v0, two asupersync ids, another nightly, nothing above L2.
+  GATE-FSIM-01.** Why: Component v0, asupersync 0.6.2 (not main's 0.7.0), another nightly, nothing above L2.
@@ -573 +573 @@ ### 32.9
-GATE-FSIM-01 opens direct consumption only when FrankenSim's lock has one asupersync id, its toolchain is the suite
+GATE-FSIM-01 opens direct consumption only when FrankenSim's lock resolves exactly main's asupersync version (`=0.7.0` today), its toolchain is the suite
@@ -631 +631 @@ (GATE-FSIM-01 row)
-| GATE-FSIM-01 | simbridge admission | one asupersync id in FrankenSim's lock; suite or stable toolchain; Component v1 | M4 earliest |
+| GATE-FSIM-01 | simbridge admission | FrankenSim's lock resolves one asupersync equal to FF-AS-00's version; suite or stable toolchain; Component v1 | M4 earliest |
@@ -783 +783 @@ (UA-FSIM-12)
-| UA-FSIM-12 | frankensim | reconvergence: one asupersync id, suite toolchain, Component v1 | lock, toolchain, `fs-ports/CONTRACT.md:102` | …
+| UA-FSIM-12 | frankensim | reconvergence: asupersync 0.7.x (one id already holds at 0.6.2), suite toolchain, Component v1 | `Cargo.lock:117–118`, toolchain, `fs-ports/CONTRACT.md:102` | …
```

---

### CC-14 — Free US and Canadian sources missing from Appendix E

**Analysis.** I checked the catalogue against what a timberland manager and this wedge need. These free sources
are absent, and each one serves a named consumer. All URLs returned HTTP 200 on 2026-11-28 unless marked otherwise.

| Source | Why it matters here | Consumer |
|---|---|---|
| **FPA-FOD** (Short; USFS RDS-2013-0009.6, 6th ed., 1992–2020) | MTBS maps only fires ≥ 500 ac in the East (E.2), so most Southern pine wildfires are missing; FPA-FOD lists all reported wildfires with size, cause and discovery date | P3C §21 hazard backbone, East-TX frequency |
| **Forest ownership of the CONUS** (USFS RDS-2020-0044, circa 2017, eight owner types incl. TIMO/REIT) | wood-basket competitor and owner-class structure from a public raster instead of an assumption | B3 MarketStructure and league worlds; NWOS-consistent seeding |
| **Texas A&M Forest Service Harvest Trends** (`tfsweb.tamu.edu/harvest-trends/`) | annual Texas removals by county and product, and delivered value; the wedge's own state agency | §19 wood-basket demand; a TPO cross-check on a faster cadence |
| **TX Comptroller timber productivity values; Louisiana Tax Commission timberland use values** | property tax on timberland under productivity or use valuation is the largest recurring carry cost. ADJ X4 shows LEV flips sign on carry (333.5 − 35/0.05 = −366.5) with carry ASSUMED; these tables make it public-data DERIVATION | KA-1a/1b carry (R-18); §20 valuation; §25 tax |
| **US Drought Monitor** (UNL) | weekly county drought classes since 2000, for drought → beetle → salvage lags (ADJ X6 block bootstrap) | P3C §21 event-set covariates |
| **BC BEC map (OGL-BC) and SIBEC site index** | BC's counterpart of ECOMAP; TIPSY and VDYP site index keys on BEC | FS-2 strata (M3); a BC EcoUnit equivalent |
| **Québec permanent sample plots (PEP, 1970–present)** | the largest open remeasured plot network in Canada; a FIA-equivalent panel | M3+ VAL; a Canadian remeasurement court |
| **NTAD (BTS)** rail, ports, intermodal | export and pellet logistics; the haul network beyond county roads | §17 woodflow (MVC-1) |

Not added because nothing free and redistributable was found: BC Assessment managed-forest values (paid), and
state forestry-commission stumpage series in GA, MS and AR (TMS-tainted or absent, E281).

**Rationale.** Each row closes a gap that the plan currently fills with an ASSUMED number (carry, competitor
structure) or with a biased source (MTBS in the East).

```diff
--- a/planning/plan_parts/P5B.md
+++ b/planning/plan_parts/P5B.md
@@ (E.2, new rows)
+| **FPA-FOD 6th ed.** (USFS RMRS, RDS-2013-0009.6) | US wildfire records 1992–2020, all sizes (point, size, cause, dates) | Public domain (`T1`) [U: terms page snapshot] | **P** (URL 200; newer edition [U]) | Yes | `CAL` (`MVC-1`; `MVC-0` for the East-TX frequency check) | Points, not perimeters; reporting completeness varies by agency and year; join to MTBS by fire id where both exist. |
+| **Forest ownership circa 2017** (USFS NRS, RDS-2020-0044) | CONUS 250 m, eight ownership types incl. corporate, TIMO/REIT, family | Public domain (`T1`) [U: terms page snapshot] | **P** (URL 200) | No (modelled) | `SEED` (`MVC-0`) | Modelled from FIA and parcels; never a per-parcel owner claim (`is_observation = false`). |
@@ (E.4, new rows)
+| **TX A&M Forest Service Harvest Trends** | Annual Texas timber removals and value by county and product | State PDF (`T3` facts-only) | **P** (URL 200) | Yes | `CAL, VAL` (`MVC-0`) | Annual; check for TMS-derived tables before ingest; volumes vs value bases are separate dialect rows. |
+| **TX Comptroller timber productivity values; LA Tax Commission timberland use values** | Per-acre productivity/use values by region and soil or site class; annual | State public (`T3` facts-only) [U: exact documents] | **U** (portals 200) | Yes | `DRV` (`MVC-0`) carry cost | Values are tax bases, not market prices; millage is per taxing unit; record the statute edition. |
+| **US Drought Monitor** (NDMC/UNL, USDA, NOAA) | Weekly county drought classes D0–D4, 2000–present | Free with credit (`T3` until terms snapshot, CC-15) | **P** (URL 200) | Yes (expert-blended) | `DRV` (`MVC-1`) | Categorical, expert-blended; never a continuous moisture measurement. |
+| **NTAD** (USDOT BTS) | Rail lines, ports, intermodal terminals | Public domain (`T1`) | **P** (URL 200) | Yes | `SEED` (`MVC-1`) | Network geometry only; no tariffs. |
@@ (E.5, new rows)
+| **BC BEC map + SIBEC** (BC Gov) | Biogeoclimatic zones/subzones/variants; site index by site series | `OGL-BC` (`T2`) for BEC; SIBEC [U] | **V/U** (BEC catalogue 200; SIBEC old URL 404) | No | `SEED, CAL` (`MVC-1`, FS-2) | Pin the BEC version to TIPSY/VDYP's expectation; SIBEC values are estimates. |
+| **Québec PEP** (MRNF, Données Québec) | Permanent sample plots, 1970–present, remeasured | [U: licence on page; Données Québec is usually `CC BY 4.0`] | **P** (URL 200) | Yes | `VAL` (`M3+`) | French schema; plot coordinates may be generalized; check the confidentiality terms. |
@@ (E.7 endpoint additions)
+ · FPA-FOD `https://www.fs.usda.gov/rds/archive/catalog/RDS-2013-0009.6` · Forest ownership
+  `https://www.fs.usda.gov/rds/archive/catalog/RDS-2020-0044` · TFS Harvest Trends `https://tfsweb.tamu.edu/harvest-trends/`
+  · TX Comptroller `https://comptroller.texas.gov/taxes/property-tax/` · LA Tax Commission `https://www.latax.state.la.us/`
+  · US Drought Monitor `https://droughtmonitor.unl.edu/DmData/DataDownload.aspx` · BC BEC
+  `https://catalogue.data.gov.bc.ca/dataset/bec-map` · Québec PEP
+  `https://www.donneesquebec.ca/recherche/dataset/placettes-echantillons-permanentes-1970-a-aujourd-hui` · NTAD
+  `https://geodata.bts.gov/`
```

---

### CC-15 — Licence tiers must fail closed and be single-valued per source

**Analysis.** F.2 says "Every dataset in Appendix E maps to one `LicenseTier`", but several rows violate it or fail
open:

| Row | As written | Problem | Fail-closed tier |
|---|---|---|---|
| PRISM 800 m (E.3, F.2) | `T2` | P5B itself says "Check PRISM raw redistribution terms (`R6:120`)"; T2 means "redistributable with notice" before that check | `T3 FactsOnlyNoRawExport` until the terms snapshot shows raw redistribution is allowed |
| SILVIS WUI (E.2) | `T2`, status **U** | a tier asserted on an unverified licence | `T3` until verified |
| gridMET (E.3) | "free" | no tier at all | `T3` [U] |
| WA DNR / FPARS / WA DOR (E.4) | "`T2`/`T3`" | two tiers for one row | split rows; `T3` for trust-sale PDFs and DOR tables, `T2` only where a stated open licence exists |
| Statewide parcels (E.4) | "Varies (`T2`/`T3`)" | not a tier | one row per state source; default `T3` + `ParcelPiiStrippedRequired` |
| SK SFVI | E.5 "`T3/B`" vs F.2 `T4Banned` | contradiction | `T4Banned` (as F.2), until a licence is obtained |
| Cell2Fire, W.I.S.E., FireSTARR (E.6) | "check lic." | no tier | `T3` subprocess until verified |
| CBM-CFS3 / `libcbm` | "Open source (`T3` … until licence pinned)" | fine, but `[U]` | keep; pin the licence text at first use |
| FVS (E.6, F.1) | `T3`, unconfirmed | verified public domain (CC-09) | code `T1`; posture stays Oracle subprocess |

The §33.4 type also cannot carry a derived artifact's licences. A join of a CC BY source and an OGL-BC source must
keep *both* notices. F.3's lattice already says `licences ⊆ LicenseTier`, but `DataSourceRecord.license` and the
corpus manifest hold one tier each.

**Rationale.** The catalogue is meant to drive a mechanical guard (`G-DATA-LIC`). A guard can only fail closed if
the registry does: "unknown ⇒ restrictive" and "one tier per `source_id`".

```diff
--- a/planning/plan_parts/P5B.md
+++ b/planning/plan_parts/P5B.md
@@ -456,7 +456,11 @@ ### E.1 Catalog conventions
 … `Obs?` distinguishes observations (`Yes`) from modelled priors (`No`, `G-DATA-OBS`).
+
+**Tier rules (binding on `registries/sources.toml`, FMT-DATASRC-1):** (1) one `source_id`, one `LicenseTier`.
+A catalogue row naming several publishers becomes several `source_id`s. (2) Status `B` ⇒ `T4Banned`. (3) Status
+`U`, or a licence still to be checked, ⇒ `T3IsolatedOrFactsOnly { FactsOnlyNoRawExport }` until a `terms_sha256`
+snapshot shows otherwise. (4) A US federal work is `T1` by 17 U.S.C. § 105 only if its terms page names no
+third-party restriction (E279: never infer from `.gov`). (5) A derived artifact carries the *set* of input tiers
+and notices (`LicenceSet`, CC-20), never their maximum alone.
@@ (E.3 PRISM/gridMET row)
-| **Daymet V4 R1, PRISM 800 m, gridMET & FIRMS** | … | Daymet/FIRMS (`T1`); PRISM (`T2` attr.); gridMET free | **V** (`gridMET` `U`) | …
+| **Daymet V4 R1, PRISM 800 m, gridMET & FIRMS** | … | Daymet/FIRMS (`T1`); PRISM (`T3` until raw-redistribution terms verified); gridMET (`T3`, `U`) | **V** (`PRISM` terms, `gridMET` `U`) | …
@@ (E.5 SK)
-… SK **SFVI restricted (`T3/B`)** …
+… SK **SFVI restricted (`T4Banned` until licensed, as F.2)** …
@@ -685 +685 @@ (F.2 T2 row)
-… `PRISM` (attribution + check raw grid terms). …
+… (PRISM moved to `T3` pending its terms snapshot.) …
```

---

### CC-16 — Fix the L-06 line range; give GATE-LIFT-01 per-row milestones

**Analysis (FACT, `git show f2cc89fb85:crates/fs-rand/src/qmc.rs`).** L-06 says "Sobol + Owen part (`:65–236`); CBC
lattice (`:237–`) and its imports (`:24–28`) left out". Taken literally, that range:

- **omits** `MAX_SOBOL_DIM` (`:31`), the `JOE_KUO` direction table (`:47–59`) and `BITS` (`:61`), which the
  generator needs;
- **includes** lattice code: the section header at `:219–221` and the `ExactNat` struct at `:223–236`.

The Sobol + Owen code is `:30–31` and `:47–217`. The CBC compatibility envelope (`:33–45`) belongs to the lattice
and is left out. A literal lift does not compile, so BET-B1-4 and GATE-LIFT-01 fail at M0 for a bookkeeping reason.

Separately, GATE-LIFT-01 is an M0 exit gate (P7 §40.2) over *every* row, including L-05 in
`fforest-geo::vector::predicates`. ADJ X4 #7 takes `fforest-geo` off the M0 gate, and P5B ADR-DATA-07 has it
"mature in parallel".

```diff
--- a/planning/plan_parts/P5A.md
+++ b/planning/plan_parts/P5A.md
@@ -364 +364 @@ ### 31.7 The lift registry
-| Id | Origin (FrankenSim `f2cc89fb85`) | Target | Closure facts | Golden |
+| Id | Origin (FrankenSim `f2cc89fb85`) | Target | Closure facts | Golden | Gate milestone |
@@ -366,6 +366,6 @@ (append a milestone cell to every row: L-01 M0, L-02 M0, L-03 M0, L-04 M0, L-05 M1, L-06 M0)
-| L-06 | `fs-rand/src/qmc.rs` Sobol + Owen part (`:65–236`); CBC lattice (`:237–`) and its imports (`:24–28`) left out | `lift::qmc` | …
+| L-06 | `fs-rand/src/qmc.rs` `:30–31` (`MAX_SOBOL_DIM`) and `:47–217` (`JOE_KUO`, `BITS`, `Sobol`, `owen_scramble`); left out: imports `:24–28`, CBC envelope `:33–45`, lattice `:219–` | `lift::qmc` | … | … | M0 |
@@ -422 +422 @@ ### 31.10
-| GATE-LIFT-01 | lifts against origin blob ids and goldens at the pin | every row equal | M0, each re-pin |
+| GATE-LIFT-01 | lifts against origin blob ids and goldens at the pin | every row whose gate milestone ≤ the active milestone is equal | per row (L-05 at M1, with `fforest-geo`; the rest at M0); each re-pin |
```

---

### CC-17 — Atlas corrections: sealer row, `fforest-belief`, bin targets, spine module lists, OPEN-GEO-TIFF

**Analysis.**

- **The sealer row is missing.** §31.4 is titled "The atlas (spine §S9, verbatim; ruled)" but drops the spine's
  `main (bin) | fforest-sealer | bin target of fforest-gym` row. GATE-SEAL-01's first run is at M0 (INTEGRATION
  17c; P7).
- **Bin targets are invisible to the allowlist.** `MilestoneAllowlist` lists crates per closure but no bin targets,
  so `fforest-sealer` (M0) and `fforest-authd` (M2) cannot be allowlisted, and INV-SCOPE-1 fails to say whether
  they count.
- **`fforest-belief` is missing.** INTEGRATION 11 accepted `fforest-belief` into the M2 unlock row; it is absent.
- **The spine module lists are incomplete.** Spine §S9's `fforest-core` row lists `ids, units, time, money,
  refusal, kernelctl, authz`, but P5A puts lifts in `fforest-core::lift`. P5B puts data-contract types in
  `fforest-core::data_contract`. CC-02 adds `registry`, `hash::sha256` and `canonical`.
- **OPEN-GEO-TIFF appears twice.** INTEGRATION 16 gives it to P3A (deadline M0), but P5A §30.12 still lists it
  (deadline "M0 week 4").

```diff
--- a/planning/plan_parts/P5A.md
+++ b/planning/plan_parts/P5A.md
@@ -254 +254 @@ ### 30.12
-| OPEN-GEO-TIFF | Admit `tiff` inside ingest only (`tiff-0.11.3` is in the local cargo cache, X-B1-16); ADR-LB-06 consumes it | owner | M0 week 4 | own minimal GeoTIFF/COG reader |
+(OPEN-GEO-TIFF is owned by §13, P3A; cited here only.)
@@ -312 +312 @@ ### 31.4 (fforest-core row)
-| main | `fforest-core` | `ids`, `units`, `time`, `money`, `refusal`, `kernelctl`, `authz` (→ `fforest-authz` M2) | …
+| main | `fforest-core` | `ids`, `units`, `time`, `money`, `refusal`, `kernelctl`, `authz` (→ `fforest-authz` M2), `lift`, `hash`, `canonical`, `registry`, `data_contract` | … persisted data-contract types (§33.4) …
@@ -321,1 +321,2 @@ (after the fforest-cli row)
 | main | `fforest-cli` | `verbs` (generated from `registries/verbs.toml`), `envelope`, `robot_docs` | binary `fforest` |
+| main (bin) | `fforest-sealer` | bin target of `fforest-gym`, not a separate crate | separate-OS-user process holding sealed worlds, seeds and scorer secrets (INV-P1) |
@@ -324 +325 @@ (M2 unlock row)
-| M2 unlock | `fforest-schedule`, `fforest-mill`, … `fforest-value`, `fforest-score` | | |
+| M2 unlock | `fforest-schedule`, `fforest-belief` (INTEGRATION 11), `fforest-mill`, … `fforest-value`, `fforest-score` | | |
@@ -329,1 +330,1 @@
-Counts: M0–M1 main has 11 crates (≤ 12; one slot held, OPEN-SCOPE-1), ingest 2; M2 unlocks 12 main crates plus
+Counts: M0–M1 main has 11 crates and 1 bin target (≤ 12 crates; one slot held, OPEN-SCOPE-1), ingest 2; M2 unlocks 13 main crates plus
@@ -388,4 +389,5 @@ ### 31.8
 pub struct MilestoneAllowlist {                  // FMT-ALLOW-1: registries/allowlist.toml (DESIGN)
     pub milestone: Milestone, pub crates: BTreeMap<ClosureId, Vec<CrateName>>,
+    pub bins: Vec<(CrateName, BinName)>,         // M0: (fforest-gym, fforest-sealer); M2: fforest-authd
     pub max_main_crates: Option<u16>,            // Some(12) for M0 and M1
--- a/planning/PLAN_SPINE.md
+++ b/planning/PLAN_SPINE.md
@@ §S9 fforest-core row
-| main | `fforest-core` | `ids`, `units`, `time`, `money`, `refusal`, `kernelctl`, `authz` (→ `fforest-authz` M2) | …
+| main | `fforest-core` | `ids`, `units`, `time`, `money`, `refusal`, `kernelctl`, `authz` (→ `fforest-authz` M2), `lift`, `hash`, `canonical`, `registry`, `data_contract` | …
```

---

### CC-18 — Every P5A and P5B verb needs a milestone, `kind` and runs-as; list the registries (R-09)

**Analysis.** R-09: "§29.4 lists every sibling registry, and §29.11 scopes M0 verbs per part." P4 §29.11's M0 list
contains none of the P5A or P5B verbs. INTEGRATION 6 names `data mirror|verify|license-check` as canonical.

P5A's verb tables in §30.10, §31.9 and §32.12 have **no milestone column**, so `verbs.toml` rows cannot be generated
and GATE-SCOPE-01 has nothing to check. P4 §29.4's sibling-registry list also omits several files that P5A and P5B
define:

- `lifts.toml`, `allowlist.toml`, `upstream_asks.toml` and `franken-stack.lock`;
- the sources registry behind `fforest data catalog`, which P5B never names as a file. Spine §S8 Appendix H lists
  "sources";
- `m0_week1_mirror.toml`;
- `distribution_targets.toml` (CC-10).

```diff
--- a/planning/plan_parts/P5A.md
+++ b/planning/plan_parts/P5A.md
@@ -217,5 +217,5 @@ ### 30.10
-| Verb | Flags | Returns |
+| Verb | Milestone, kind | Flags | Returns |
-| `fforest substrate status` | `--closure <id>`, `--json` | …
+| `fforest substrate status` | M0, read | `--closure <id>`, `--json` | …
-| `fforest substrate drift` | `--record`, `--since <date>` | …
+| `fforest substrate drift` | M0, read (`--record`: prepare) | `--record`, `--since <date>` | …
-| `fforest lift list` / `verify` | `--id L-03` | …
+| `fforest lift list` / `verify` | M0, read | `--id L-03` | …
@@ ### 31.9 — `fforest scope status` [M0, read]; `fforest crate contract` [M0, read]
@@ ### 32.12 — `card show|explain|verify` [M0, read]; `card contribute --prepare` [M1, prepare]; `surface show|query` [M2, read]; `ask list` [M0, read]
@@ ### 34.6 — `fa *` [M4] as merged in CC-03
+
+Registries this part adds to P4 §29.4: `registries/lifts.toml` (FMT-LIFT-1), `registries/allowlist.toml`
+(FMT-ALLOW-1), `registries/upstream_asks.toml` (FMT-ASK-1), `registries/distribution_targets.toml`, and
+`franken-stack.lock` (FMT-STACK-1).
--- a/planning/plan_parts/P5B.md
+++ b/planning/plan_parts/P5B.md
@@ ### 33.7 (after the verb table)
+Registries this part adds to P4 §29.4: `registries/sources.toml` (FMT-DATASRC-1 rows; the Appendix E catalogue is
+generated from it, never the reverse), `registries/dialects.toml` (FMT-DIALECT-1), `registries/m0_week1_mirror.toml`.
+Kinds: `data catalog|verify|license-check|notice`, `corpus audit` and `resolver list` are `read`; `data quarantine`
+and `corpus build` are `prepare`; `data mirror` and `resolver snapshot` are `admin`, run by the mirror role and
+excluded from MCP (CC-05).
```

---

### CC-19 — KILL-DATA-01's second-order fallback contradicts ADJ X4 #9 and P7

**Analysis.**

- **The fallback contradicts the ruling.** ADJ X4 ruling 9: "KILL-FF-DATA keys on TTPT continuity; fallback is
  East-TX-only, not WA FS-2 Lite." P7 §40.2: "The fallback is an East-Texas-only wedge." P5B keeps "Western WA
  (`WA DNR` + `WA DOR` + `WA FIADB`)" as the second-order fallback.
- **The gap behind it is real.** If *TX* planted FIA fails OPEN-DATA-1, an East-TX-only wedge fails with it.
- **A fallback exists without leaving the South.** It keeps the price anchor: pool planted loblolly across the
  Gulf South (TX, LA, MS, AL). Those states are already mirrored in Week 1, and GATE-GROW-HOLDOUT-01 already
  stratifies on them (ADJ X7 ruling 7).

```diff
--- a/planning/plan_parts/P5B.md
+++ b/planning/plan_parts/P5B.md
@@ -402 +402 @@ (KILL-DATA-01)
-| `KILL-DATA-01` | Kill (`ADJ X4 #9`) | … | Primary fallback: **East-Texas-only** (drop W. LA). Second-order fallback (only if TX planted FIA fails `OPEN-DATA-1`): Western WA (`WA DNR` + `WA DOR` + `WA FIADB`), accepting 10-yr FIA lag explicitly. | M0 Wk3 / M1 |
+| `KILL-DATA-01` | Kill (`ADJ X4 #9`) | … | Primary fallback: **East-Texas-only** (drop W. LA). If TX planted FIA itself fails `OPEN-DATA-1`: fit growth on pooled Gulf South planted loblolly (`TX, LA, MS, AL` FIADB, already mirrored), keep TTPT as the price anchor, and state the transfer in every claim (`Transferred`). Any change of region class goes to the lead. | M0 week 3 / M1 |
@@ -425 +425 @@ (OPEN-DATA-1 default)
-… | Trigger `KILL-DATA-01` (East-TX-only first; WA second-order if TX FIA fails). |
+… | Trigger `KILL-DATA-01` (East-TX-only first; pooled Gulf South FIA if TX FIA fails). |
```

---

### CC-20 — P5B type home, layer label and names aligned with F.3 and R-07

**Analysis.**

- **Wrong layer label.** §33.1 puts the persisted types in "K-layer `fforest-core` and `fforest-ledger`", but P5A
  §31.5 puts `fforest-core` in S0 (std only).
- **`fforest-ledger` is not reachable from ingest.** INV-SUB-1's path-dependency rule lets ingest reach only
  `fforest-core`, `fforest-claim` and the Landbase format modules. Ingest must write these types, so they all
  belong in `fforest-core::data_contract`.
- **Names drift between §33.4 and F.3.**
  - `IndigenousOcap { reference_only: bool }` vs F.3 `PossessionMode`; R-07 adopts
    `PossessionMode::ReferenceOnly`.
  - `StatutoryFiaTpoProtected` vs `FiaTpoProtected`.
  - `ParcelPiiStrippedRequired` vs `ParcelPiiStripped`.
  - `RealEntityNonAttribution` vs `RealEntityAnalog`.
- **Time type.** `retrieved_utc: i64` should be P2's time type, since P2 §8 owns time.

```diff
--- a/planning/plan_parts/P5B.md
+++ b/planning/plan_parts/P5B.md
@@ -9,3 +9,3 @@ ### 33.1
-`ingest/` workspace (`PLAN_SPINE §S9`, `INV-P7`). Persisted schema types (`DataSourceRecord`, `LicenseTier`,
-`ConfidentialityClass`, `OutcomeVintageRule`, `ValidationCorpusManifest`) live in K-layer `fforest-core` and
-`fforest-ledger` so main-closure crates read compiled corpora without linking `fsqlite =0.5.1` (`H-B1-C`, `ADJ X2`).
+`ingest/` workspace (`PLAN_SPINE §S9`, `INV-P7`). Persisted schema types (`DataSourceRecord`, `LicenseTier`,
+`LicenceSet`, `ConfidentialityAxis`, `OutcomeVintageRule`, `ValidationCorpusManifest`) live in the S0 module
+`fforest-core::data_contract`, which both closures may path-depend on (P5A INV-SUB-1), so main-closure crates read compiled corpora without linking `fsqlite =0.5.1` (`H-B1-C`, `ADJ X2`).
@@ -157,8 +157,10 @@ ### 33.4
-pub enum ConfidentialityAxis {
+pub enum ConfidentialityAxis {                      // the `statutory` and `ocap` components of F.3's Label
     PublicUnrestricted,
-    StatutoryFiaTpoProtected,              // 7 U.S.C. § 2276 / 16 U.S.C. § 1642(e) [U] (E293–E294)
-    ParcelPiiStrippedRequired,             // Strip owner names/addresses pre-staging (E282)
-    IndigenousOcap { nation: String, agreement_token: Option<[u8; 32]>, reference_only: bool },
-    RealEntityNonAttribution { analog_alias: String }, // Never brand synthetic outputs as real issuer (E284)
+    FiaTpoProtected,                       // 7 U.S.C. § 2276 / 16 U.S.C. § 1642(e) [U] (E293–E294)
+    ParcelPiiStripped,                     // Strip owner names/addresses pre-staging (E282)
+    IndigenousOcap { nation: NationId, agreement: Option<AgreementToken>, possession: PossessionMode }, // R-07
+    RealEntityAnalog { analog_alias: String }, // Never brand synthetic outputs as real issuer (E284)
     PrivateWalled { tenant_id: String, wall_id: String, nda_deal: Option<String> }, // MVC-2 / B7 §6.6
 }
+pub struct LicenceSet { pub tiers: BTreeSet<LicenseTierKey>, pub notices: Vec<NoticeEntry> } // join = union
@@ -182 +184 @@
-    pub retrieved_utc: i64,                // QuadTemporalStamp record time (E030)
+    pub retrieved: RecordTime,             // P2 §8 time type (record time of the fetch)
@@ -216,4 +218,4 @@
 pub struct ValidationCorpusManifest {      // FMT-CORPUS-1; signed/hashed input to Landbase & gym
     pub corpus_id: String, pub tier: MvcTier, pub synthetic: bool,
-    pub sources: Vec<DataSourceRecord>, pub notice_bundle_sha256: [u8; 32],
+    pub sources: Vec<DataSourceRecord>, pub licences: LicenceSet, pub notice_bundle_sha256: [u8; 32],
     pub compiled_landbase_digests: Vec<[u8; 32]>,
```

---

### CC-21 — GATE-INT-FSQL-02 needs declared size, time and memory budgets

**Analysis.** GATE-INT-FSQL-02 (M0 exit, P7) checks row counts and row hashes for the TX and LA FIADB SQLites. It sets
no time or memory bound.

FrankenSQLite's README says its in-memory execution image `MemDatabase` "remains in selected compatibility/fallback
paths" (`v0.5.1:README.md:199`). Reading a multi-gigabyte state database [U: FIADB state SQLite sizes, to be recorded
at mirror time] could exhaust memory on the loaded host or run for hours. Without a budget, the failure mode is an
M0 stall, not a clean KILL-SUB-FSQL hand-over.

```diff
--- a/planning/plan_parts/P5A.md
+++ b/planning/plan_parts/P5A.md
@@ -234 +234 @@ ### 30.11
-| GATE-INT-FSQL-02 | `fsqlite::blocking` reads the mirrored FIADB SQLite for TX and LA and one GeoPackage | per table, row count and canonical row hash equal a pinned `sqlite3` export [U: version] | M0 |
+| GATE-INT-FSQL-02 | `fsqlite::blocking` reads the mirrored FIADB SQLite for TX and LA and one GeoPackage | per table, row count and canonical row hash equal a pinned `sqlite3` export [U: version]; per state file, wall time ≤ 30 min and peak RSS ≤ 8 GiB (ASSUMED budgets; the file sizes are recorded in the `MirrorReceipt`) | M0; a budget breach on two runs triggers KILL-SUB-FSQL automatically |
```

---

### CC-22 — GATE-CARD-01a should verify offline; git blob ids are re-derived only at sync and drift time

**Analysis.** §32.5: "GATE-CARD-01a re-derives every blob id from the sibling repository". At M0 every PR then needs
a FrankenSim checkout at the pinned rev, which CI hosts or a remote builder may not have. Git blob ids are SHA-1 over
`blob <len>\0<bytes>`, so recomputing them offline needs a SHA-1 implementation.

Recording a BLAKE3 digest of each cached file in FMT-CARDPIN-1 at sync time makes per-PR verification offline with
the already-lifted L-01. Blob-id re-derivation then moves to `xtask cards sync` and the quarterly drift record
(GATE-SUB-02), where the sibling is present.

```diff
--- a/planning/plan_parts/P5A.md
+++ b/planning/plan_parts/P5A.md
@@ -510,3 +510,4 @@ ### 32.5
-- **Pin.** `xtask cards sync --pin <rev>` reads bundles with `git show <rev>:<path>` and writes FMT-CARDPIN-1 (path,
-  blob id, rows used). The cache under `corpus/fsim-seed-v1/<rev>/` is never edited; GATE-CARD-01a re-derives every
-  blob id from the sibling repository.
+- **Pin.** `xtask cards sync --pin <rev>` reads bundles with `git show <rev>:<path>` and writes FMT-CARDPIN-1 (path,
+  git blob id from `git rev-parse <rev>:<path>`, BLAKE3 of the bytes, rows used). The cache under
+  `corpus/fsim-seed-v1/<rev>/` is never edited. GATE-CARD-01a checks the BLAKE3 digests offline on every PR; blob
+  ids are re-derived against the sibling at sync and in each GATE-SUB-02 drift record.
@@ -580 +581 @@ ### 32.10
-pub struct CardPin { pub fsim_rev: String, pub bundles: Vec<(String, GitBlobId)> }        // FMT-CARDPIN-1
+pub struct CardPin { pub fsim_rev: String, pub bundles: Vec<(String, GitBlobId, Digest32)> } // FMT-CARDPIN-1
```

---

## Cross-part inconsistencies

1. **P3C §25 vs P5A §34.** The FA bridge has two `FaIntent`s, two `FaPin`s, two state machines, two verb trees and
   overlapping codes (504–506 vs 560–562). Pin mismatch is exit 8 in P3C and exit 6 in P5A. → CC-03.
2. **P7 §40.2 vs P5A.** P7 makes GATE-FA-02 an M0 exit gate; P5A defines no GATE-FA-02. → CC-03.
3. **P7 §40.2, R-08 and D-14 vs P5A OPEN-SUB-RIDER** ("M0 does not exit without the owner's recorded
   confirmation"). → CC-10.
4. **P5B F.1 and F.4 rider default** ("internal use only … until … disposition") vs the D-14 default
   (INTEGRATION 14). → CC-10.
5. **P2 §10.6 vs P5B §33.7.** P2 says the agent cannot write mirrored resolution inputs; P5B leaves `data mirror`
   and `resolver snapshot` agent-reachable. → CC-05.
6. **P2 INV-FCST-7 vs P5B `ForecastStreamSpec.gate_eligible_24m`** (hand-set). → CC-11.
7. **P2 G-FCST-5 (230 MixedTestRegime) vs P5B REF-263 and GATE-DATA-04** (fixed-n `6.18/δ²` floor in an
   e-process loop). → CC-11.
8. **Duplicate refusals with P2.** 552 ≡ 218; 263 ≡ 226; half of 258 ≡ 227; half of 261 ≡ 105/106. → CC-04.
9. **Duplicate refusals with P3C.** 252's Nation half ≡ 411; the OCAP placeholder "4xx" should be 410. → CC-04.
10. **P4 vs P5B F.3.** P4's G-PUBAUTH code is 320, not 301..303; sealed-truth "6xx" should be 601/618. → CC-04.
11. **P4 §29.9 vs P5A.** P4 says MCP transport codes are in Part V 5xx; P5A allocates none. → CC-12.
12. **P4 322 vs P5A 523** overlap. → CC-12.
13. **P4 §29.11 M0 verb list** omits every P5A and P5B verb; §29.4's registry list omits P5A and P5B registries
    (R-09; INTEGRATION 6). → CC-18.
14. **P3A §13 step 6 (3DEP terrain) and R-09 vs P5B MVC-0** (no DEM). → CC-08.
15. **P3A GATE-GROW-HOLDOUT-01 (M1; TX, LA, MS, AL) vs P5B MVC-0** (FIADB TX and LA only). → CC-08.
16. **R-05 and P3A §13 step 8 (EcoUnitCode source "[U: pinned in §33]") vs P5B** (no ECOMAP row). → CC-08.
17. **R-02 vs P5B ADR-DATA-08 and GATE-DATA-03** (surrogate treated as the truth member). → CC-09.
18. **INTEGRATION 1, P3A, P4 §27 and P6 vs P5B** (FVS licence "unconfirmed"). → CC-09.
19. **ADJ X4 #9 and P7 vs P5B KILL-DATA-01** (WA second-order fallback). → CC-19.
20. **INTEGRATION 11 vs P5A §31.4** (`fforest-belief` missing from the M2 row). → CC-17.
21. **INTEGRATION 16 vs P5A §30.12** (OPEN-GEO-TIFF still listed; deadline "M0 week 4" vs P3A "M0"). → CC-17.
22. **Spine §S9 vs P5A and P5B.** The spine's `fforest-core` module list lacks `lift` and `data_contract`; P5A's
    "verbatim" atlas drops the spine's `fforest-sealer` row. → CC-17.
23. **P5A FF-SIM-00 vs P5B F.1** (FrankenSim pin `f2cc89fb85` vs `3da30373cc`). HEAD is now `17e9a9d6f8`, so
    INTEGRATION 14's "HEAD `93cb0d8678`" is stale too. → CC-13.
24. **P5B F.1 vs P5A ADR-SUB-08.** F.1 lists franken-kernel, -evidence and -decision as "Consume … via
    `fforest-decide`"; no `fforest-decide` crate exists, and P5A says Pattern. They are in fact transitive through
    asupersync. → CC-07.
25. **P5B F.1 lists `frankentui =0.11.1`;** P5A has no stack-lock row for it, while P4 §29.9 mentions an optional
    frankentui console. Either add FF-TUI-00 (Consume, own or mcp closure, M2; ftui 0.11.1 has no asupersync
    dependency at HEAD) or drop the F.1 mention.
26. **P5B MVC labels vs the spine calendar** ("MVC-1 (M2–M3, Months 6–18)"; GATE-DATA-03 "M0 M2 / M1" mixes
    Month 2 with milestone M2). → CC-08, CC-09.
27. **P7 internal inconsistency affecting §32.** P7 §40.2 calls WP-14 "Wood-card grammar and law-analogue known
    answers" (M0); P7 later calls it "the FrankenSim worker and GATE-CARD-01b" (M2). §32 needs one WP id per
    milestone.
28. **P2 ADR-LEDGER-02 vs P5A §30.6.** P2 puts SHA-256 at the edge, and P5A gives it no implementation home.
    → CC-02.
29. **P5B §33.7 cites "PLAN_SPINE §S10" for the envelope.** The envelope is P4 §29.6 FMT-ENV-1 with P2 §11's flag
    spellings (R-01); spine §S10 is refusals and exits.

## Demonstrably wrong or stale claims, with evidence

| # | Claim (where) | Evidence | Verdict |
|---|---|---|---|
| W-1 | FrankenSim "lock holds 0.6.2 and 0.7.0 (`Cargo.lock:117–118,169–170`)" (P5A §30.1); "two ids today" (§30.5); "two asupersync ids" (ADR-FSIM-06) | `git -C ~/projects/frankensim show f2cc89fb85:Cargo.lock \| grep -n -A1 '^name = "asupersync'` → `117: asupersync / 118: 0.6.2` and `172: asupersync-macros / 173: 0.6.0`; same at `3da30373cc` and HEAD `17e9a9d6f8` | **Wrong**: one id |
| W-2 | "memchr, portable-atomic, slab, smallvec (pulled by asupersync with defaults off, X-B1-8)" (P5A §30.6) | `git -C ~/projects/asupersync show v0.7.0:Cargo.toml`, `[dependencies]` without `optional = true`: 31 crates incl. franken-kernel/-decision/-evidence, getrandom, tempfile, sysinfo, prost, nkeys, sha1, sha2, hmac | **Wrong** (incomplete by 27 crates) |
| W-3 | franken-kernel/-evidence/-decision are "Pattern" and `franken_kernel::Cx` is "never in main" (P5A ADR-SUB-08, §30.5, INV-CX-4) | same manifest: `franken-kernel = { version = "0.7.0", path = "franken_kernel" }` non-optional; `v0.7.0:franken_kernel/src/lib.rs:528` `pub struct Cx` | **Wrong as stated** (in the graph; only naming can be banned) |
| W-4 | P5B F.1: franken-* "Consume in main closure (`fforest-runtime` / `fforest-decide`)" | spine §S9 has no `fforest-decide`; P5A ADR-SUB-08 | **Wrong** |
| W-5 | "The atlas (spine §S9, verbatim; ruled)" (P5A §31.4) | spine §S9 row `main (bin) \| fforest-sealer` is absent from P5A's table | **Wrong** |
| W-6 | L-06 "Sobol + Owen part (`:65–236`); CBC lattice (`:237–`)" (P5A §31.7) | `git show f2cc89fb85:crates/fs-rand/src/qmc.rs`: `:31` `MAX_SOBOL_DIM`, `:49` `JOE_KUO`, `:61` `BITS`, `:199` `owen_scramble`, `:219–221` lattice header, `:223` `ExactNat` | **Wrong** range |
| W-7 | The rider is `asupersync/LICENSE:12–44` (P5A §30.7, OPEN-SUB-RIDER) | `git show v0.7.0:LICENSE \| cat -n`: the rider runs `:12–62` (termination `:46–49`, remedies `:51–56`, Affiliate `:58–62`); MIT notice `:64–73` | **Understated** |
| W-8 | fa-76hy at `README.md:2405,2909` (P5A §34.1) | `git -C ~/projects/franken_accounting show b91345bc:README.md \| grep -n fa-76hy` → `2397`, `2901` (same at HEAD `47a8b993`) | **Wrong** line numbers |
| W-9 | `MAX_RBF_POINTS = 4096` at `fsci-interpolate/src/lib.rs:6503` (UA-FSCI-2) | `:6503` is HEAD; at the pinned `v0.5.1` it is `:6227` | **Stale** (cites HEAD, not the pin) |
| W-10 | `asupersync-integration` is a flag on `fnx-algorithms =0.4.1` (FF-NX-00) | `git show v0.4.1:crates/fnx-algorithms/Cargo.toml` features: `default`, `bench-internals`, `dhat-heap`, `profile-pprof`; the flag is on `fnx-runtime` (`Cargo.toml:11`), with `asupersync = ">=0.3.4, <0.7"` | **Wrong** crate; the risk is understated |
| W-11 | FVS licence "unconfirmed" (P5B ADR-DATA-08, OPEN-DATA-2, E.1 #4, E.6, F.1) | `curl … ForestVegetationSimulator/main/license.txt`: lines 3–7 public domain, "released without any conditions"; lines 14–20 third-party carve-out | **Wrong** (resolved) |
| W-12 | Daymet V4 R1 "1980–2024" (P5B E.3) | ORNL DAAC `ds_id=2129` page: temporal coverage "1950-01-01 to 2025-12-31" (the pre-1980 part is Puerto Rico [U]) | **Stale** end year |
| W-13 | Persisted data-contract types in "K-layer `fforest-core`" (P5B §33.1) | P5A §31.5: `fforest-core` is S0 (std only) | **Wrong** layer |
| W-14 | "All nine consumed sibling repositories" carry the rider (P5A §30.7) | the nine `LICENSE:1` headers are verified, but frankentui and franken_mining are not consumed (no Consume row; mining is Pattern) | **Wording** ("nine sibling repositories") |
| W-15 | Mining "HEAD `1ea859e7`… `Cargo.toml:76`" (P5A §30.1) | mining HEAD is `dcc7b3c2` (5 commits later); `asupersync_pin = "=0.6.2"` is now at `:77` | **Stale anchor**, substance still true |
| W-16 | FrankenSim "HEAD `93cb0d8678`" (INTEGRATION 14) | `git -C ~/projects/frankensim log -1` → `17e9a9d6f8` (2026-11-27 21:52) | **Stale** |
| W-17 | HiGHS "MIT [U]" (P5B F.1) | `curl … ERGO-Code/HiGHS/master/LICENSE.txt` → "MIT License" | can drop [U] |
| W-18 | P5B §33.6: sub-block 551–554 "avoiding collision with P5A's 501–550" | P5A does not hold 501–550: P3C owns 501–512, and P5A uses 515–538 and 560–563 | **Wrong** premise |

**Verified as correct:**

- **asupersync.** v0.7.0 is the latest tag (2026-11-21), and HEAD `9c64d5d89` is 197 commits past it.
  `Cargo.toml:26` declares the rider licence, and `:143` makes `nightly-outcome-try` a default.
- **fsqlite.** v0.5.1 depends on asupersync 0.6.2 at `Cargo.toml:216`, and HEAD on 0.7.0 at `:216`.
  `fsqlite::blocking` exists at v0.5.1 (`lib.rs:97`). Its manifest says "NOT permissive MIT" (`:36–41`).
- **frankenscipy.** `Cargo.toml:29` says `license = "MIT"`. `fsci-linalg/src/lib.rs:1` enables `portable_simd`.
  `linprog` takes dense rows (`v0.5.1:linprog.rs:208–216`). `mip_dual_bound` occurs 0 times at v0.5.1 and 8 at
  HEAD. `fsci-stats/src/censored.rs` exists at v0.5.1.
- **fastmcp.** It is at 0.14.0 and pins `=0.6.2` (`Cargo.toml:44`) on nightly-2026-08-25.
- **FrankenSim toolchain and fs-atmo.** nightly-2026-07-06 at `rust-toolchain.toml:15`. `MAX_Z0_M = 1.0` at
  `fs-atmo/src/lib.rs:49`, enforced at `:108–112`, with d capped at `:118–123`.
- **qmc.rs.** `MAX_SOBOL_DIM = 10` at `:31`, asserted at `:83`.
- **Lift sizes and anchors (L-01 to L-05).** Line counts: 806 / 6,498; 844 / 110 / 269 / 137; 171; 1,303
  non-blank; 309 / 1,047 non-blank. The import anchors hold at the plan pin.
- **Wood cards.** The `WoodMoistureLaw` claims are at `wood_moisture.rs:151–176`, and the white-ash test at
  `:805–816`. Loblolly `properties.tsv` lines 16, 22, 35 and 40 match the plan. Douglas-fir and western hemlock
  have 0 green/Mp claims. Sitka `:49,61,64` matches, and `manifest.tsv:10` is `dimensional`. Eq. 5-3 reproduces
  10,800.000 / 9,813.452 / 8,917.023 and 119,472.6, and the SG hazard is 8.51%.
- **Other FrankenSim anchors.** `pack.rs:34` sets schema 8. `capability-maturity.json` has 27 capabilities (10 L1,
  17 L2). The `AGENTS.md:262–265, 283–293` anchors hold, and `fs-evidence/src/lib.rs` is 68,076 bytes with
  `ValidityDomain` at `:472–475`.
- **FA at `b91345bc` and HEAD.** asupersync 0.5.0 at `Cargo.lock:122–123`; 13 units; 8 dimension kinds
  (`ids.rs:444`); `MAX_CLOSE_RUN_TASKS = 16` (`limits.rs:105`); exit 4 is "environment" and there is no 9.
- **Toolchains.** Every suite repo except FrankenSim and fastmcp is on nightly-2026-08-31.
- **crates.io.** asupersync 0.7.0, fsci-* 0.5.1, fnx-algorithms 0.4.1, fsqlite 0.5.1 and fastmcp-rust 0.14.0 are
  all published.
- **P5B §33.9 power arithmetic.** It reproduces exactly (CC-11).

## Verification log

URL spot-check: `curl -sS -o /dev/null -w '%{http_code}' -A 'plan-review/0.1' -L --max-time 20 <url>`, 2026-11-28
(host clock 2026-11-27), no personal data sent.

- **Appendix E: 38 load-bearing URLs; 37 returned 200.** They were the FIA DataMart, FIADB-API, TreeMap 2023
  (RDS-2026-0038 and its DOI), LCMS, FVS software and GitHub, LANDFIRE, MTBS, 3DEP, Daymet, PRISM, Soil Data
  Access, TTPT, LDAF, WA DOR, the Federal Register CVD API and AD text, Cornell 7 U.S.C. § 2276, BC VRI, BCTS, the
  BC IAM 2026 PDF, NFI, the CanLaD readme, NRUM, the TPO factsheets, EDW TimberHarvest MapServer, WRC, HURDAT2,
  BLM Western OR, DOE BT23, Storm Events, EIA biomass, SCANFI, Annual NLCD, RPA and the RDS archive.
- **One failure:** FRED `WPU0811` returned 000 (timeout or bot block), as INTEGRATION 2 already records. Keep it
  marked "not re-fetched (bot-blocked)", or mirror it from BLS.
- **Candidate sources (CC-08, CC-14): 200 for** EDW datasets (ECOMAP 2007 and 2025), RDS-2013-0009.6, RDS-2020-0044,
  `tfsweb.tamu.edu/harvest-trends/`, TIGER/Line, EIA gasdiesel, US Drought Monitor, BC BEC catalogue, Québec PEP,
  BTS geodata, TX Comptroller property tax, `latax.state.la.us`, `timbertax.org` and EPA ecoregions.
- **Candidate failures:** SIBEC `www.for.gov.bc.ca/hre/sibec/` (404), `tfsweb.tamu.edu/harvesttrends/` (404; the
  correct path is `/harvest-trends/`), and `www.tax.louisiana.gov` (000).

Sibling and registry commands used (read-only):

- `git -C ~/projects/<repo> log -1`; `git show <rev>:<path>` with `sed -n` and `grep -n` at the revs cited above.
- crates.io API `/api/v1/crates/<name>` and `/<name>/<ver>/dependencies` for asupersync, fsci-*, fnx-algorithms,
  fsqlite, fastmcp-rust, franken-*, ftui and tempfile.
- `python3 -I` for the Eq. 5-3 values and the §33.9 power numbers.
- `shasum` over `LICENSE:12–73` across seven siblings.
