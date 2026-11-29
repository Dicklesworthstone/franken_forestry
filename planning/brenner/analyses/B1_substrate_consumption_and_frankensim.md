# B1 — Substrate, consumption, FrankenSim and matdb expansion (PQ-1 / PQ-8)

| Field | Value |
|---|---|
| Pass | **B1**, pane cc_1, session `RS-20261127-how-should-frankenforestry-be`, parent Q-001 (`bb-h4y`) |
| Pivotal question | PQ-1/PQ-8. How FrankenForestry builds on asupersync, the franken suite, FrankenSim and franken_accounting: crate map, posture per dependency, version-pin policy, how one asupersync `Cx` is reached, LOC/scope budgets (E057–E065), the geospatial substrate (E120–E123), the matdb expansion and its schema asks, and the crate prefix. |
| Inputs read | `intake/question_of_record.md`; `MO-PASS-B1-B7.md`; `MOR_CASE.md` (all parts, E001–E294); digests R3 (§0, §5, §6, §11) and R5 (§0–§3, §7). Primary: asupersync `Cargo.toml`, `CHANGELOG.md`, `src/cx/cx.rs`, `franken_kernel/src/lib.rs`, `franken_decision/src/lib.rs`; frankensqlite `Cargo.toml` (HEAD and tag `v0.5.1`), `crates/fsqlite/src/blocking.rs`, `crates/fsqlite-types/src/cx.rs`; frankenscipy `Cargo.toml`, `crates/*/Cargo.toml`, `crates/*/src/lib.rs` feature gates; franken_networkx `crates/fnx-runtime/Cargo.toml`; frankensim `AGENTS.md` §1–§4, `rust-toolchain.toml`, `enumeration-ratchet.json`, `schema-policy.json`, `docs/SCHEMA_POLICY.md`, `capability-maturity.json`, `crates/*/Cargo.toml` (closure probe), `crates/fs-matdb/src/lib.rs`, `crates/fs-qty/src/semantic.rs`, `crates/fs-material/src/wood_moisture.rs`, `crates/fs-exec/Cargo.toml`, `data/matdb/seed-v1/{pine-loblolly,spruce-sitka}-fpl-gtr282/`; franken_mining `Cargo.toml`, `Cargo.lock`, `franken-stack.lock`, `deny.toml`, `registries/lifts.toml`, `crates/fmine-crs/src/lib.rs`, `crates/fmine-io/src/las.rs`; franken_accounting `registries/units.toml`, `crates/fa-model/src/{ids,limits}.rs`, `README.md`; crates.io API (X-B1-2, -3, -11). |
| Commits checked (`git log -1`) | asupersync `9c64d5d89` (v0.7.0-197); frankensim `3da30373cc` (one commit after MOR's `6638c9d3`: kitchen/docs only); franken_mining `ac1f7c06` (working tree dirty: `Cargo.toml`, `Cargo.lock`, `deny.toml` modified); franken_accounting `b91345bc`; frankensqlite `9433883bb`; frankenscipy `f2545c6b0`; franken_numpy `9e586244`; franken_networkx `16d42659c`; frankentorch `f1acdad7`; fastmcp_rust `83e91863`; frankenlife `0ee9815`; franken_robotics `4ae4b6ee`; frankensearch `b2793dd2`; frankentui `50f14149`. |
| Beads filed | H-B1-A `bb-u74`, H-B1-B `bb-6zj`, H-B1-C `bb-3cu`, H-B1-D `bb-8fs`, H-B1-E `bb-9w6`, H-B1-F `bb-q3m` (third alternative), H-B1-G `bb-bwu`, H-B1-H `bb-oex` |
| Probe scripts | `deliverables/scripts/b1_substrate_probe.py` (lockfile and FrankenSim closure survey), `deliverables/scripts/b1_landbase_fermi.py` (cell counts, rasterization error, lidar volume). Both read-only, `python3 -I`. No cargo was run. |
| Label legend | **FACT**: verified and cited (`path:line`, E###, or execution X-B1-n in §3). **DESIGN**: proposed. **HYPOTHESIS**: testable; test named. **TARGET**: measurable goal. **OPEN**: unresolved, with a fail-closed default. **[U]**: literature or external fact not verified locally. **ASSUMED**: a stated Fermi input. |

---

## 0. Verdict

| ID | Hypothesis (one line) | Verdict | Confidence | Role in final design |
|---|---|---|---|---|
| H-B1-A | Copy mining's posture verbatim (asupersync 0.6.2 + patch, fsqlite in main graph, lift-only FrankenSim, FA subprocess, LOC-budgeted 59-crate envelope) | **DOWNGRADE** | medium | **Pattern source.** Keep stack lock, lift registry with provenance headers, `deny.toml` multiple-versions=deny, the simbridge/no-FrankenSim-type rule, FA as subprocess. Reject its pin (0.6.2), its single-graph fsqlite admission (+236 packages), and LOC ceilings as the scope control. |
| H-B1-B | Become a FrankenSim domain (path deps, nightly-2026-07-06, new fs-* crates) | **KILL** (M0–M3) | high | **Graduation path only**, after FrankenSim's Component contract reaches v1 and re-converges on one asupersync. |
| H-B1-C | Posture per dependency closure; one asupersync crate; file-level FrankenSim lifts; separate worker/ingest closures | **SURVIVE (amended)** | medium | **Core posture.** Amendments: the main closure runs on the suite toolchain `nightly-2026-08-31` (every fsci crate reaches `#![feature(portable_simd)]`), not stable; fsqlite stays out of the main closure until a release requires asupersync ^0.7; every extra closure carries a written exit condition. |
| H-B1-D | Admit external pure-Rust geo crates (geo, proj4rs, tiff, las/laz, shapefile) | **KILL** (as dependencies) | medium | External GIS tools (GDAL/PROJ/PDAL [U]) survive only as **offline oracles** outside every Cargo graph. |
| H-B1-E | Full in-kernel GIS; sim and gym operate on coordinates | **DOWNGRADE** | medium | Its code inventory survives as `fforest-geo` **inside the ingest closure**. "Kernel operates on coordinates" is rejected. |
| H-B1-F (`origin: third_alternative`) | Geometry is a compile step: an ingest compiler emits a sealed, coordinate-free **Landbase** | **SURVIVE (amended)** | medium | **Geospatial architecture.** Amendments: exact integer coverage areas (not binary cells); harvest units only as unions of whole stands or compiled candidates; free-form geometry changes are slow-lane amendments; legal and GIS areas are separate claims; an external-oracle landbase lane is admitted as `Transferred`, never gate-eligible. |
| H-B1-G | Every forestry card (incl. allometry, growth, kiln schedules) goes into FrankenSim matdb | **KILL** | high | — |
| H-B1-H | Upstream only physical-property card data with oracle tests via FrankenSim's own landing lane; biological/economic/operating cards in a forestry sealed corpus | **SURVIVE (amended)** | medium | **matdb posture.** Amendment: forestry *data-consumes* the seed-v1 TSV bundles at a pinned commit (new posture "Data"), so a card contributed upstream is read back, not copied. |

**Net answer (DESIGN).**

1. **Six postures, chosen per dependency closure.** Consume (exact crates.io pin), Lift (file-level copy with provenance), **Data** (read FrankenSim's matdb source bundles at a pinned commit), Worker (separate Cargo workspace, own toolchain, coupled by content-addressed artifacts), Oracle (dev/lab only), Pattern.
2. **Main closure:** `nightly-2026-08-31`, zero `#![feature]` in forestry code, exactly one asupersync package id (=0.7.0), owned by `fforest-runtime`. Consumed: fsci-* =0.5.1 (no asupersync in their published closure), franken-kernel/-evidence/-decision =0.7.0 (serde only). No FrankenSim crate, no fsqlite, no fastmcp, no FA crate.
3. **One `Cx`:** only `fforest-runtime` names `asupersync::Cx`. Kernels get `(PhiloxKey, ForestTime, &dyn CancelProbe, WorkBudget)` and never a `Cx`. One region task per Monte Carlo replicate, synchronous struct-of-arrays inside.
4. **Geospatial:** an **ingest closure** (`fforest-geo`, `fforest-ingest`; may link fsqlite 0.5.1 with its asupersync 0.6.2) compiles all spatial inputs into a sealed **Landbase** (tiles × 10 m cells, stands, parcels, SMZs, road/stream graph, exact integer coverage areas, adjacency with corner-contact flags, area-error claims). The kernel and gym never see a coordinate.
5. **FrankenSim:** lift the stable, runtime-free closure {fs-math, fs-blake3, fs-rand, fs-eproc, fs-atmo} file by file. Data-consume seed-v1 wood packs. Run fs-porous kiln and fs-thermal char physics in a **worker** workspace on `nightly-2026-07-06`, offline, to fit reduced-lane response surfaces.
6. **matdb:** upstream now, as card data plus oracle tests through FrankenSim's compile-and-test lane: basic specific gravity, carbon fraction and bark properties for the FS-1/FS-2 species; green MOE and Mp; then green and 12% strength completion. Downstream (forestry corpus): allometry, taper, site index, growth, mortality, fuels (until an upstream fire law exists), pulp fibre (until a pulp model needs it), log rules, prices, costs, kiln schedules. Five schema asks go to the owner, each with a fail-closed convention.
7. **Scope control by WIP, not LOC.** Mining wrote about 19.3k non-blank lines a day and still has M0 open. At most 8 crates may be open (existing but not Implemented) at once. xtask and the CLI have budget rows, and the CLI is generated from `registries/verbs.toml`.
8. **Prefix `fforest-`**, binary `fforest`, refusal codes `FFOREST-REF-nnn`. `ffor` is taken on crates.io by an unrelated crate, and `ffs-` belongs to frankenfs.

---

## 1. The paradox in B1's terms

The owner wants FrankenForestry built "on asupersync and the franken suite", leveraging and expanding FrankenSim (E002). But the substrate is not converged:

- **FACT.** Five asupersync lines resolve across siblings: 0.5.0 (FA), 0.6.2 (fastmcp, frankensearch, frankenlife, mining's working tree), 0.7.0 (fsqlite HEAD, fsci, fnp, fnx, ftorch, ftui, robotics), and both 0.6.2 and 0.7.0 in frankensim (X-B1-1).
- **FACT.** The *published* fsqlite 0.5.1 is on 0.6.x, while its HEAD is on 0.7.0 with `Cx` in its public API (X-B1-3, X-B1-4).
- **FACT.** Three toolchains are in use (X-B1-7).
- **FACT.** FrankenSim is nightly, path-only and unpublished. Its only stable, runtime-free crates are five small leaves (X-B1-6).

Consuming the substrate in-process inherits that drift: two runtime identities, two toolchains, a rewrite when a sibling moves (loss item 4). Avoiding it duplicates it (loss item 6).

The same tension appears in space. Forests are spatial and the suite has no geospatial code (E120–E122). Building a GIS is large. Yet the data's own support limits what coordinate precision can buy:

- FIA public coordinates are perturbed by up to 1 mile and up to about 20% are swapped (E253).
- TreeMap is valid only in aggregate (E255).

A coordinate-precise runtime would spend the most code where the evidence is weakest.

**Resolution mechanism (DESIGN).** Make the *closure*, not the repository, the unit of consumption. Each closure has one runtime identity and one toolchain, and each carries an exit condition. Make geometry a *compile step* whose output, the Landbase, is a sealed, coordinate-free artifact. The kernel is then built on the suite where the suite is converged, and is never hostage to it where it is not.

---

## 2. Hypotheses

Each entry gives the claim, mechanism, sharp falsifier, expected evidence and cheapest discriminating test.

**H-B1-A — Copy mining (baseline; `bb-u74`).**
- *Claim.* Adopt mining's posture unchanged:
  - asupersync `=0.6.2` with `[patch.crates-io]` (`franken_mining/Cargo.toml:76, 83-86`, working tree);
  - fsqlite 0.5.1 projection in the main graph;
  - FrankenSim lift-only (E035);
  - FA subprocess (E081);
  - own units/time/CRS crates;
  - a large crate envelope governed by LOC budgets (E037).
- *Mechanism.* Decisions already made once need not be re-made.
- *Falsifier.* (i) 0.6.2 splits from the numeric suite on 0.7.0. (ii) Mining's envelope produced 42 crates and ~560k lines with M0 open, so LOC budgets did not control scope. (iii) Mining has no raster or polygon substrate.
- *Test.* Lockfile survey; LOC count; fmine-crs/fmine-io surfaces (X-B1-1, -9, -10).

**H-B1-B — FrankenSim domain (`bb-6zj`).**
- *Claim.* Cargo path deps on fs-evidence, fs-matdb, fs-system and fs-porous; toolchain nightly-2026-07-06; forestry physics and stand Components as new fs-* crates.
- *Mechanism.* One claim/units/evidence system, no duplication.
- *Falsifier.* FrankenSim's accepted-work menu excludes new crates until Component v1 (E139, E140), or its graph links two asupersync versions (E144).
- *Test.* Read AGENTS.md and the lock; closure probe (X-B1-6).

**H-B1-C — Closure split (`bb-3cu`).**
- *Claim.* As in §0 item 1–2.
- *Mechanism.* Each closure has exactly one runtime identity and one toolchain. The kernel names no `Cx`.
- *Falsifier.* An M0–M1 inner-loop computation needs a Cx-bearing or nightly-2026-07-06 crate; the main graph cannot avoid two asupersync ids; or worker round-trips exceed the budget.
- *Test.* crates.io dependency requirements (X-B1-3), closure probe (X-B1-6), worker Fermi (§3 T-C3).

**H-B1-D — External geo allowlist (`bb-8fs`).**
- *Claim.* Consume geo, proj4rs, tiff, las/laz, shapefile and geozero.
- *Mechanism.* Tens of thousands of lines saved.
- *Falsifier.* The suite convention allows only Franken projects plus a short allowlist (MOR "Project Identity"; mining L-5, E038; `deny.toml`). Licences and maturity are unverifiable locally. Coordinates enter the kernel.
- *Test.* Local registry cache and licences (X-B1-16).

**H-B1-E — Full in-kernel GIS (`bb-9w6`).**
- *Claim.* fforest-geo with CRS, overlay, GeoTIFF/COG, LAS/LAZ, GeoPackage and shapefile; runtime on coordinates.
- *Mechanism.* Forests are spatial.
- *Falsifier.* FS decisions do not need runtime geometry, and the data's support (E253, E255) makes coordinate precision non-decisive.
- *Test.* FS decision inventory (§3 T-F1).

**H-B1-F — Landbase compiler (`origin: third_alternative`; `bb-q3m`).**
- *Claim.* As in §0 item 4.
- *Mechanism.* FS decisions consume areas, adjacency, network distances and overlays, and these change only at discrete events.
- *Falsifier.* An FS decision class needs runtime geometry not expressible as unions of landbase units or edges, or compiled area error exceeds legal tolerance.
- *Test.* Decision inventory; Monte Carlo of rasterization error (X-B1-14).

**H-B1-G — matdb maximal (`bb-bwu`).**
- *Claim.* All forestry cards go upstream.
- *Mechanism.* One corpus.
- *Falsifier.* Growth and allometry are statistical biological correlations (D6, E133); `matdb.pack` is frozen at v8 (X-B1-12); Rule 2 says behaviour is computed, never put in (`frankensim/AGENTS.md:267-282`); owner acceptance is unknown (AS-04).
- *Test.* schema-policy, AGENTS.md, fs-matdb CONTRACT.

**H-B1-H — matdb split (`bb-oex`).**
- *Claim.* Physical-property card data with oracle tests goes upstream; the rest stays downstream in a matdb-compatible format.
- *Mechanism.* Honours the menu (E139) and Rule 3 (E142) while still expanding matdb.
- *Falsifier.* Existing leaf laws cannot consume the cards; or the owner refuses; or formats diverge.
- *Test.* The property names `WoodMoistureLaw` reads; pack census (X-B1-12).

---

## 3. Tests, refuter-first

### 3.1 Executions

**X-B1-1 — asupersync per lockfile** (`b1_substrate_probe.py`):

| Version(s) | Repos |
|---|---|
| 0.7.0 | frankensqlite, frankenscipy, franken_numpy, frankenpandas, franken_networkx, frankentorch, frankentui, franken_robotics |
| 0.6.2 | fastmcp_rust, frankensearch, frankenlife, franken_mining (working tree) |
| 0.5.0 | franken_accounting |
| 0.6.2 + 0.7.0 | frankensim |

**X-B1-2 — crates.io versions** (API, 2026-11-28):

| Crate | Max version | Published |
|---|---|---|
| asupersync | 0.7.0 | 2026-11-21 |
| fsqlite | 0.5.1 | 2026-11-21 |
| franken-kernel / -evidence / -decision | 0.7.0 | 2026-11-21 |
| fsci-stats | 0.5.1 | 2026-11-23 |
| fastmcp-rust | 0.14.0 | — |

This resolves MOR unknown "are franken-kernel/-evidence/-decision 0.7.0 on crates.io": yes.

**X-B1-3 — published dependency requirements.**
- `fsqlite/0.5.1/dependencies` lists `asupersync ^0.6.2` (dev). The frankensim lock shows eight fsqlite 0.5.1 crates (fsqlite, -core, -mvcc, -pager, -types, -vdbe, -vfs, -wal) depending on asupersync 0.6.2.
- `fastmcp-rust 0.14.0` requires `asupersync =0.6.2` (normal).
- `fsci-stats 0.5.1` has no asupersync dependency.

**X-B1-4 — fsqlite tag versus HEAD.**
- Tag `v0.5.1` (2026-11-21): `Cargo.toml:216` is `asupersync = { version = "0.6.2", default-features = false }`.
- HEAD (543 commits later, still version 0.5.1): `Cargo.toml:216` is `"0.7.0"`. The comment at `:211-215` reads "Cx appears in public APIs … Allowing older runtime minors here would split those types across consumers."
- `crates/fsqlite/src/blocking.rs:1-20` provides a synchronous rusqlite-shaped API. Every call drives the engine on a current-thread runtime owned by the calling thread.

**X-B1-5 — five `Cx` types.**

| Type | Location |
|---|---|
| `asupersync::Cx<Caps = cap::All>` | `asupersync/src/cx/cx.rs:470` |
| `franken_kernel::Cx<'a, C: CapabilitySet = NoCaps>` | `asupersync/franken_kernel/src/lib.rs:528` |
| `fsqlite_types::cx::Cx<Caps>` | `frankensqlite/crates/fsqlite-types/src/cx.rs:1163`; it imports `asupersync::Cx as NativeCx` (`:46`) and attaches one via `set_native_cx` (`:1590-1592`) |
| `fs_exec::Cx<'s>` | `frankensim/crates/fs-exec/src/cx.rs:579` |
| `fmine_runtime::Cx<C>` | in-house (E056) |

`franken_decision::evaluate` takes `&C, &Posterior, &EvalContext`, not a `Cx` (`franken_decision/src/lib.rs:916-919`).

**X-B1-6 — FrankenSim closure probe** (in-workspace path deps, including target-specific tables):

| Result | Crates |
|---|---|
| Stable and runtime-free | fs-math (0 deps), fs-blake3 (0), fs-rand (1), fs-eproc (1), fs-atmo (3). fs-sparse is also free of fs-qty but pulls fnp/fnx crates. |
| Reach nightly fs-qty | fs-ivl, fs-voi, fs-robust, fs-evidence, fs-matdb |
| Reach fs-qty, fs-exec and asupersync | fs-uq (closure 82), fs-assimilate (9), fs-porous (36), fs-thermal (37), fs-system (53), fs-ports (10), fs-scenario (26) |

fs-exec declares asupersync only under `[target.'cfg(not(target_arch = "wasm32"))'.dependencies]` (`frankensim/crates/fs-exec/Cargo.toml:25-26`).

Non-blank source lines: fs-math 4,699; fs-rand 6,916; fs-eproc 1,303; fs-blake3 6,812; fs-matdb 13,821; fs-porous 11,403; fs-material 611,304.

**X-B1-7 — toolchains.**
- `nightly-2026-08-31`: asupersync, frankensqlite, frankenscipy, franken_numpy, franken_networkx, frankentorch, franken_mining, franken_accounting.
- `nightly-2026-07-06`: frankensim.
- `nightly-2026-08-25`: fastmcp_rust.
- `#![feature(portable_simd)]` appears in `fsci-linalg/src/lib.rs:1`, `fsci-ndimage/src/lib.rs:2` and `fsci-cluster/src/lib.rs:1`. Every fsci crate tested (stats, opt, spatial, interpolate, sparse, ndimage, integrate, special) reaches fsci-linalg.

**X-B1-8 — asupersync with `default-features = false`.** The manifest parse finds 4 non-optional dependencies (memchr, portable-atomic, slab, smallvec) and 64 optional ones. The default features include `nightly-outcome-try` and `proc-macros`.

**X-B1-9 — mining's fsqlite admission cost.**
- The working-tree lock has 279 packages (232 registry, 4 git); HEAD has 43.
- `deny.toml:231-235` says: "fsqlite 0.5.1 and asupersync 0.6.2 entered with fmine-projection (BD-121)". The skip list attributes the duplicate pairs to the NATS key stack (asupersync → nkeys → ed25519-dalek).
- `franken-stack.lock` FD-AS-00 now reads `pin = "=0.6.2"`, `git_rev = a5d23e8…` (updated 2026-11-27). The working-tree `Cargo.toml:76` reads `asupersync_pin = "=0.6.2"`, which supersedes E053's `=0.5.0`.

**X-B1-10 — mining size and velocity.**
- 560,639 non-blank `.rs` lines under `franken_mining/crates/` (xtask included).
- First commit 2026-10-29 (E051), so ≈ 560,639 / 29 days ≈ **19.3k lines/day**.
- Substrate crates: fmine-crs 751; fmine-io 29,462 (`las.rs` 972 lines: LAS 1.4, PDRF 0–10, refuses LAZ, `MAX_LAS_POINTS = 2_000_000` at `las.rs:29`); fmine-units 1,377; fmine-time 1,390; fmine-runtime 3,445; fmine-claim 10,738; fmine-ledger 7,231; fmine-gen 14,962; fmine-materials 947.
- `fmine-crs` `CrsId` has only `Epsg4326`, `Wgs84Utm{zone,north}` and `MineGrid` (`fmine-crs/src/lib.rs:65-72`).

**X-B1-11 — crate names** (crates.io API):
- 404 (free): fforest, fforest-core, fforest-cli, ffor-core, ffor-cli, fforestry, frankenforestry, franken-forestry, franken_forestry, ffst, ffst-core, ffo, ffr.
- **200 for `ffor`**: an unrelated crate ("a blazingly fast, zero-overhead primitive counter library for no_std Rust", v0.0.7, created 2026-04-03).
- The suite uses `ffs-*` (frankenfs, 20+ crates).
- No `ffor`, `fforest` or `ffst` binary on PATH or in `/usr/bin`.

**X-B1-12 — matdb probes.**
- In `pine-loblolly-fpl-gtr282/properties.tsv:35-37`, `specific_gravity 0.51` is valid at `moisture_content 12 12 %`. The basis appears only in observation prose (`:28`): "Specific gravity uses ovendry mass divided by volume at 12% moisture".
- `UncertaintyModel` is {`Unstated`, `HalfWidth`, `RelativeHalfWidth`} (`fs-matdb/src/lib.rs:946-960`).
- `fs-qty/src/semantic.rs:92` has `enum MoistureBasis {DryMass, WetMass, RelativeHumidity}`, but the pack's moisture axis is declared `dimensional`.
- `schema-policy.json` freezes `matdb.pack` at version 8. fs-matdb is in `accretion_scope`. A frozen bump needs a migration test and a same-commit policy record (`docs/SCHEMA_POLICY.md:104-135, 179-186`).
- `WoodMoistureLaw::from_card` reads only `modulus_of_elasticity_bending`, `moisture_law_green_bending_modulus` and `moisture_law_intersection_moisture_content` (`fs-material/src/wood_moisture.rs`, ~lines 142-166).
- Sitka's green MOE row (8,500 MPa) has validity `moisture_content 0 27 %`, the law's domain, and Mp is 27% (`spruce-sitka-fpl-gtr282/properties.tsv:61-64`).
- There are no shortleaf pine, red alder or eastern white pine packs. Douglas-fir coast, western hemlock and western redcedar packs exist (`find`).

**X-B1-13 — franken_accounting at `b91345bc`.**
- 13 `[[unit]]` rows, all money, share, hour or each.
- `DIMENSION_KINDS: [DimensionKind; 8]` (`fa-model/src/ids.rs:444`).
- `MAX_CLOSE_RUN_TASKS = 16` (`limits.rs:105`).
- `fa-76hy` is cited twice in the README.
- The README has the `fa … --json` CLI (`README.md:59-60`) and no mention of depletion.

**X-B1-14 — landbase Fermi** (`b1_landbase_fermi.py`, seed 20261127, 400 trials per case).

| Case | Cell size | Mean \|error\| | p95 \|error\| |
|---|---|---|---|
| 40-ac stand | 30 m | 0.58% | 1.75% |
| 40-ac stand | 10 m | 0.10% | 0.32% |
| 40-ac stand | 5 m | 0.03% | 0.12% |
| 2 × 50-ft SMZ strip, 1 km | 30 m | 3.19% | 11.42% |
| 2 × 50-ft SMZ strip, 1 km | 10 m | 0.48% | 1.38% |
| 2 × 50-ft SMZ strip, 1 km | 5 m | 0.15% | 0.43% |

- FS-1 = 404.7 km², which is 449,651 cells at 30 m or 4,046,856 at 10 m. The ASSUMED 40-ac mean stand gives 2,500 stands.
- Errors are for centre-in rasterization. Exact coverage fractions have zero geometric error by construction.
- Lidar at the QL2 floor (E260) is 809,371,284 points, about 24.3 GB uncompressed at 30 B/point [U], or 405× mining's per-import cap.

**X-B1-15 — fsci capability.**
- `linprog` (`fsci-opt/src/linprog.rs:208`), `milp` (`fsci-opt/src/lib.rs:1686`), `KDTree` (`fsci-spatial/src/lib.rs:3108`).
- ndimage `label` (`:7608`), `distance_transform_edt` (`:9521`) and `binary_dilation` (`:7248`). Licence MIT (`frankenscipy/Cargo.toml:29`).
- fnx-runtime: `asupersync = { version = ">=0.3.4, <0.8", optional = true }`, off by default (`franken_networkx/crates/fnx-runtime/Cargo.toml:11,19`).

**X-B1-16 — local cargo cache.** geo, geo-types, proj4rs, proj, las, laz, shapefile, geozero, wkb and gdal are all absent; only `tiff-0.11.3` is present.

**MOR corrections recorded (FACT).**
1. E120 ("zero files match … las") missed `franken_mining/crates/fmine-io/src/las.rs`, a bounded LAS 1.4 reader. The E120 scan covered READMEs and manifests only.
2. R5 §7.1 recommends fsqlite `=0.5.1` together with asupersync `=0.7.0`. These cannot share one package id (X-B1-3, -4).
3. E053's mining pin `=0.5.0` is superseded in the working tree by `=0.6.2` (X-B1-9).
4. R5 implies fsci can sit in a stable-buildable core. It cannot: portable_simd (X-B1-7).

### 3.2 Refutation attempts, hypothesis by hypothesis

**T-A (try to kill H-B1-A).**
- *(i) Pin.* Mining's 0.6.2 was chosen so the *published* fsqlite 0.5.1 shares its package id (X-B1-9). The numeric suite (fsci, fnp, fnx, ftorch, ftui, robotics) and fsqlite's own HEAD are on 0.7.0 (X-B1-1, -4). 0.7.0 removed no public items relative to 0.6.2 (`asupersync/CHANGELOG.md:252-262`). A new sibling pinning 0.6.2 is pinning to the past release of the one crate whose next release will leave it. **Fires.**
- *(ii) Scope.* 42 crates and ~560k lines in 29 days, M0 open (E058). Phase-A `fmine-reserves`/`fmine-oracles` are absent while 9 phase-B/C crates exist (E057). 17 BUDGET-AMEND files exist, and an owner direction stands "against blocking useful changes on LoC budgets" (E064). LOC was not the binding constraint, since throughput was ~19.3k lines/day. Closure was the constraint. **Fires** against LOC-as-scope-control.
- *(iii) Geo.* `fmine-crs` is UTM, Helmert and a mine grid (X-B1-10). It has no Albers (needed for EPSG:5070 and BC 3005), no LCC, no polygons and no rasters. **Fires** for forestry.
- *What survives.* The stack-lock format, the lift registry with provenance headers and guard tests (E035, E054), `multiple-versions = "deny"`, "no authority type names a FrankenSim type", FA as subprocess, and the K/E kernels receiving no capability (E032).
- **Verdict: DOWNGRADE to pattern source.**

**T-B (try to kill H-B1-B).**
- E139: "Until the Component contract is frozen at v1, the accepted work is … compile repairs, Component implementations for existing physics owners, adapters, the kernel slices, card data, and oracle tests". It names no new crates. Re-verified at `frankensim/AGENTS.md:262-265` at `3da30373cc`.
- E140: the contract is v0.
- X-B1-1: frankensim links two asupersync versions.
- X-B1-6: every candidate FrankenSim carrier (fs-system, fs-porous, fs-scenario, fs-uq) reaches fs-exec and asupersync, and fs-qty nightly.
- E136: no capability is above L2.
- Rule 3 (`AGENTS.md:283-293`): a change that cannot be compiled must not be pushed. The build host is overloaded (E008).
- **KILL** for M0–M3. *What survives:* the graduation path once FrankenSim re-converges (§6.7 GATE-FSIM-RECONV).

**T-C (try to kill H-B1-C).**
- *C1 — does any M0–M1 kernel computation need a Cx-bearing or 07-06-nightly crate?*
  - FS-1's M0–M1 loop is inventory → growth → one decision → registered forecast (B5's candidate wedge). It needs Philox streams, e-processes, statistics and LP, all available (fs-rand, fs-eproc lifted; fsci consumed).
  - Kiln and char physics feed the mill model. They are reduced-lane surfaces fitted offline (D7, E134), not inner-loop calls.
  - Wind uses `fs-atmo` (stable-liftable, X-B1-6).
  - Assimilation (fs-assimilate EnSRF) reaches fs-exec, so B2 must re-implement it as an analogue, as mining did for fs-voi and fs-robust (`franken_mining/registries/lifts.toml` `[[analogue]]` rows, E054).
  - **Does not fire.** Residual: B2's assimilation needs an analogue implementation (cost, not a blocker).
- *C2 — can the main graph hold one asupersync id?*
  - fsci 0.5.1 published crates do not depend on asupersync (X-B1-3).
  - franken-kernel/-evidence/-decision depend only on serde (`franken_decision/Cargo.toml:10-13`, `franken_evidence/Cargo.toml:10-12`).
  - fnx asupersync is optional and off (X-B1-15).
  - asupersync 0.7.0 itself is published (X-B1-2).
  - The only conflicting crates are fsqlite 0.5.1 and fastmcp 0.14.0 (both 0.6.2), and both are excluded from the main closure.
  - **Does not fire.**
- *C3 — worker round-trip budget.*
  - ASSUMED offline kiln grid: 3 southern-pine species × 4 thicknesses × 5 schedules × 5 initial-MC bins = 300 fs-porous runs per worker pin. At an ASSUMED 10 s per run that is 3,000 s ≈ 50 min, once per pin.
  - The gym calls the fitted surrogate. Worker calls are O(10²) per pin, not per step.
  - **Does not fire.**
- *C4 — the amendment the tests forced.*
  - The filed claim said "stable std-first kernel". X-B1-7 shows every fsci crate reaches `portable_simd`, so the main closure must be on `nightly-2026-08-31`.
  - Amended: forestry crates themselves carry zero `#![feature]` (xtask check). When the suite de-nightlies, forestry changes one line.
- *C5 — cost of the split.*
  - Four Cargo workspaces (main, ingest, worker, later MCP) and three toolchains. This is real friction (§4).
  - Each closure exists only because a sibling disagrees, and each has a written exit (§6.2).
- **SURVIVE (amended).**

**T-D (try to kill H-B1-D).**
- MOR "Project Identity" records the inherited convention: "dependencies limited to the owner's Franken projects plus a short allowlist".
- Mining ships `multiple-versions = "deny"` (`deny.toml:227`).
- None of the geo crates is in the local cache (X-B1-16), so licence, maturity and unsafe-code status cannot be verified here [U].
- Admitting them puts coordinate types in public signatures, which T-F shows is unnecessary.
- **KILL as dependencies.** *What survives:* GDAL/PROJ/PDAL [U] as **offline oracles** outside every Cargo graph (posture Oracle, E034). Their outputs are hashed and labelled `Transferred`, and they never become a production dependency.

**T-E (try to kill H-B1-E).**
- *Coordinate precision versus data support.* FIA plots have ±0.5–1 mile perturbation and up to ~20% swaps (E253). TreeMap is valid only in aggregate (E255). Lidar's 809M points for FS-1 alone (X-B1-14) is 405× the bounded-reader precedent.
- *Runtime use.* See T-F1: no FS-1 decision class needs runtime coordinates.
- *Build size.* By analogy with fmine-io (29k lines for many formats) and fmine-crs (751 for UTM only), the full list plus LAZ is plausibly 40–60k lines [ASSUMED from those precedents].
- **DOWNGRADE.** The code inventory (CRS, exact polygons, GeoTIFF, shapefile, WKB) survives, relocated to the ingest closure. LAZ is deferred.

**T-F (try to kill H-B1-F, the favoured third alternative).**
- *T-F1 — decision inventory.* Every FS-1/FS-2/FS-3 decision that touches space:
  1. Thinning and harvest units: unions of stands or cells.
  2. Adjacency and green-up: graph over units with shared-edge lengths.
  3. Haul: shortest paths on a compiled road graph.
  4. Roads: choice among compiled candidate segments (precompiled landbase deltas).
  5. SMZ/riparian rules: compiled buffers; stream reclassification is an *event* that triggers an amendment.
  6. Fire spread and windthrow exposure: run on the cell grid, whose uniform spacing and orientation are landbase metadata.
  7. HBU/land sales: sale of parcel or stand sets.
  8. FS-3 acquisition: compile a new landbase offline.
  9. BC cutblocks: unions of VRI polygons.
  - **No decision needs coordinates inside a step.** Free-form geometry (a new road alignment not in the candidate set, a resurvey) is a slow-lane amendment through the ingest closure.
- *T-F2 — area error.* Centre-in cells fail for SMZs: at 30 m the p95 is 11.42% (X-B1-14). The amendment is to store **exact coverage areas** per (cell, unit), computed at ingest in an equal-area CRS, as integers in cm² with largest-remainder rounding. Per-cell sums are then exact (determinism class Exact, E039) and there is no rasterization error. **Does not fire after amendment.**
- *T-F3 — exploit risk* (raised in self-attack, §4). Arbitrary cell unions let an agent build fragmented or checkerboard harvest units that game shared-edge adjacency rules. The amendment: units are whole-stand unions or compiled candidates; adjacency includes corner contact and a distance band; a compactness detector (perimeter²/area) flags units.
- **SURVIVE (amended).**

**T-G (try to kill H-B1-G).**
- `matdb.pack` is frozen at v8 with a migration obligation (X-B1-12).
- fs-matdb is "the L1 data layer every physics claim inherits its weakest load-bearing material datum through" (E167). Growth and allometry are biological correlations that D6 caps at Estimated or Validated(regime) (E133).
- Kiln schedules are operating recipes, not properties (R3 §11.1 H, consistent with Rule 2).
- Owner acceptance of non-physics content is an open unknown (MOR Part B unknowns).
- **KILL.**

**T-H (try to kill H-B1-H).**
- *Orphan-card test.* Do existing leaf laws consume forestry cards?
  - `WoodMoistureLaw` consumes bending MOE, its green value and Mp (X-B1-12), so green MOE/Mp completion has a consumer now.
  - Hailwood–Horrobin EMC (E165) and Eq. 4-9 shrinkage (E166) exist.
  - fs-porous has van Genuchten closures (R3 §11.1 L [U: not opened in this pass]).
  - fs-thermal has a charring slab that lacks a wood card (E170).
  - Basic SG, bark and carbon fraction have no law consumer, but they are queryable property claims like the existing MOR rows (the `materials_with` and `discover` queries in R3 §5.5).
  - **Does not fire for P1–P3**; it fires for fuels and pulp fibre, which stay downstream.
- *Landing test.* Rule 3 requires compile and test before push. Card data read by a test is covered (`AGENTS.md:283-293`). Contributions therefore go as `git format-patch` marked UNCOMPILED to FrankenSim's coordinator, or are compiled when the host allows. This is slow but not blocking, because forestry data-consumes only *landed* packs.
- *Divergence test.* Forestry's corpus uses `material-tsv-v1` rows (`xtask/src/matdb_pack.rs` grammar, R3 §5.4) and `constitutive-v1` for models. Export is format-identical.
- **SURVIVE (amended).**

---

## 4. Self-attack on the favoured design (C + F + H)

**Against C (closure split).**
- Four workspaces and three toolchains is the kind of ceremony mining's RULE 0.1 warns about (E061).
- Every artifact crossing a closure is a new persisted format, and loss item "persisted formats … become costly" applies (Decision Contract, Changeability).
- An agent can confuse which closure owns a call.
- Mining chose *one* graph with a patch and accepted +236 packages (X-B1-9). That may be the cheaper sin.
- *Rebuttal.* The extra closures are temporary and conditional (§6.2 exits). Only two artifact formats cross them at M0–M2: the Landbase and the worker response surface.
- *What would make me abandon C:* (a) fsqlite publishes on asupersync ^0.7 and fastmcp moves to 0.7 before M1, so ingest and MCP collapse into main and only the worker remains; or (b) by M2 more than two cross-closure frozen formats exist; or (c) a measured CI cost above 2× a single-graph build.

**Against F (Landbase).**
- A compiler before a loop exists is the "breadth before one trusted loop" failure (loss item 3).
- Forcing harvest units to be whole-stand unions may make the gym *under-credit* skilled agents who would draw better units. That is a bias in the measured upside (loss item 7).
- Deeded and GIS acreage disagree in practice [U], so either the landbase reconciles them (laundering) or it carries both and every report must choose.
- *Rebuttal.* The Landbase can be produced in the first months by the **external-oracle lane** (GDAL/PDAL [U], recorded, `Transferred`). The kernel loop does not wait for `fforest-geo`. Unit candidates can be generated richly (stand splits along compiled lines). Legal and GIS areas are distinct claims by design.
- *What would make me abandon F:* at M2, an FS-1 or FS-2 decision class that requires more than one amendment per simulated year per 10k acres, or an amendment latency above 60 s per 10 km tile. Either makes the slow lane the main lane.

**Against H (matdb split).**
- If FrankenSim's owner never lands forestry packs, H degenerates into "all downstream", which is the duplication of loss item 6.
- The patch lane has no SLA.
- *Rebuttal.* Fail-closed is safe. Forestry's corpus is format-identical, so the cards are ready the day they are accepted.
- *What would make me abandon H for an all-downstream corpus:* two submitted packs unlanded after 12 weeks each (BET-B1-3).

---

## 5. Verdicts and bead updates

| Bead | Hypothesis | New state | Confidence | One-line reason |
|---|---|---|---|---|
| `bb-u74` | H-B1-A | downgraded | medium | Pin aligned to the past fsqlite release; LOC budgets did not control scope; no raster/polygon substrate. Pattern source. |
| `bb-6zj` | H-B1-B | killed | high | Menu excludes new crates before Component v1; dual asupersync; nightly; nothing above L2. |
| `bb-3cu` | H-B1-C | survived | medium | One runtime id per closure is achievable; amended to nightly-2026-08-31 and fsqlite out of the main closure. |
| `bb-8fs` | H-B1-D | killed | medium | Violates the allowlist convention; unverifiable; puts coordinates in the kernel. Oracle-only survivors. |
| `bb-9w6` | H-B1-E | downgraded | medium | No FS decision needs runtime coordinates; code relocates to the ingest closure. |
| `bb-q3m` | H-B1-F | survived | medium | Decision inventory clean; exact integer coverage removes the 11.4% p95 SMZ error; compactness and corner-contact rules. |
| `bb-bwu` | H-B1-G | killed | high | Frozen pack schema, D6 caps, Rule 2, owner acceptance unknown. |
| `bb-oex` | H-B1-H | survived | medium | Leaf-law consumers exist for P1–P3; amended with the Data posture. |

The bead descriptions were updated with `br update <id> --description=…` (state, confidence and a verdict line). The commands and results are recorded at the end of this file.

---

## 6. Recommended design

### 6.1 Postures and closures (DESIGN)

| Closure | Toolchain | asupersync | Members | Consumes | Exit condition |
|---|---|---|---|---|---|
| **K/E/R/U main** | `nightly-2026-08-31` (suite channel, X-B1-7) | exactly one, `=0.7.0`, in `fforest-runtime` only | all `fforest-*` except those below | fsci-* `=0.5.1` (stats, opt, interpolate, spatial, sparse as needed; K/E); franken-kernel/-evidence/-decision `=0.7.0` (`fforest-decide` only); frankentui later (U, on 0.7.0) | permanent |
| **ingest** (`ingest/` workspace) | `nightly-2026-08-31` | whatever fsqlite brings (0.6.2 today), confined | `fforest-geo`, `fforest-ingest` | fsqlite `=0.5.1` (GeoPackage, FIADB SQLite via `fsqlite::blocking`), fsci-ndimage/fsci-spatial | Merge into main when a published fsqlite requires asupersync ^0.7 (GATE-INT-FSQL-01) |
| **worker-fsim** (`worker-fsim/`) | `nightly-2026-07-06` (FrankenSim's) | FrankenSim's own | `fforest-fsim-worker` (binary) | frankensim by path at a pinned commit (stack-lock row) | Becomes an optional `fforest-simbridge` crate only after GATE-FSIM-RECONV (single asupersync id, stable or suite-channel toolchain, Component v1) |
| **mcp** (later) | fastmcp's | `=0.6.2` (fastmcp 0.14.0) | `fforest-mcp` (binary), generated from `registries/verbs.toml`, calling the `fforest` robot CLI | fastmcp-rust `=0.14.0` | Merge when fastmcp publishes on asupersync 0.7 |
| **FA** | — | none | none (subprocess `fa --json`, X-B1-13) | — | Link only after FA leaves 0.5.0 *and* GATE-FA-LINK passes |
| **Data** | — | — | `fforest-cards` compiler reads `frankensim/data/matdb/seed-v1/**` at a pinned commit | material-tsv-v1 / constitutive-v1 text only | permanent |

**Lifts (file-level, provenance header + `registries/lifts.toml` row + golden test; DESIGN).** All from the FrankenSim origin, never from mining's copies. Mining's adapted versions are a Pattern reference.

| Source file(s) | Target | Why |
|---|---|---|
| `fs-blake3/src/lib.rs` | `fforest-core::hash` | content addressing |
| `fs-math/src/{det,eft}.rs` | `fforest-core::det` | fixed-order reductions |
| `fs-rand/src/philox.rs` (+ Sobol/Owen, E173) | `fforest-core::rand` | streams keyed by (scenario, replicate, stand, year, process) |
| `fs-eproc` (whole crate, 1,303 lines, dep fs-math only) | `fforest-stats::eproc` | anytime-valid drift monitors |
| `fs-atmo` `FlatSiteLogLaw` (closure: blake3, math, rand) | `fforest-risk` (owner B6) | canopy wind |
| `fs-evidence/src/{color,claim_class,useful_bound}.rs` | `fforest-claim` | colour semantics (E132); de-fs-qty edits recorded as `Changes:` |
| `fs-ivl/src/{expansion,predicates}.rs` | `fforest-geo` (ingest) | robust geometric predicates |

Analogues (original code, `[[analogue]]` rows): fs-voi, fs-robust (CVaR), and fs-assimilate's EnSRF (B2 owns it).

### 6.2 Version-pin policy (DESIGN)

- **P-1.** Every suite dependency is an exact crates.io pin (`=x.y.z`). A git rev is allowed only with a `franken-stack.lock` row naming its tag and a fallback. Path dependencies are allowed only inside the worker closure.
- **P-2.** One asupersync package id per closure. `xtask check-runtime-ids` parses `cargo metadata` per workspace, and CI fails on more than one id (GATE-SUB-01). `deny.toml` sets `multiple-versions = "deny"`, with skips justified per pair as mining does.
- **P-3.** Main pin `asupersync =0.7.0`, `default-features = false`, features named explicitly. That leaves 4 mandatory third-party deps (X-B1-8). Re-pin only by a stack-lock amendment that records the CHANGELOG breaking list (for example 0.6.0's capability-escalation fix, `CHANGELOG.md:776-783`).
- **P-4.** No persisted format contains a type from asupersync, FrankenSim, fsqlite or FA (RABS §10.7 pattern, R5 §2.10). Durable formats live in K-layer crates.
- **P-5.** Forestry crates contain zero `#![feature]`. `xtask check-features` fails on any.
- **P-6.** A quarterly drift record (GATE-SUB-DRIFT) re-runs `b1_substrate_probe.py`, lists sibling moves, and decides re-pin or no-op. Records are append-only.

### 6.3 How the one `Cx` is reached (DESIGN, invariants)

- **INV-CX-1.** Only `fforest-runtime` may `use asupersync::…Cx`. `xtask check-caps` bans the path elsewhere, and bans `SystemTime::now`, `Instant::now`, `thread::spawn` and `cx.random_u64` outside it (mining pattern, R5 §2.9).
- **INV-CX-2.** K/E kernels have the signature `fn step(state: &mut S, input: &StepInput, ctl: &KernelCtl) -> Result<StepOut, Refusal>` where

  ```rust
  pub struct KernelCtl<'a> {
      pub seed: PhiloxKey,          // logical identity, never cx.random
      pub now: ForestTime,          // domain clock, never runtime Time
      pub budget: WorkBudget,       // explicit units of work
      pub cancel: &'a dyn CancelProbe, // fn requested(&self) -> bool, polled between stand-years
  }
  ```

- **INV-CX-3.** Parallelism is one region task per Monte Carlo replicate (or per spatial tile), with synchronous struct-of-arrays work inside and fixed-order reductions by replicate id.
  - Fermi: FS-1 is 2,500 stands × 30 years × 100 replicates = 7.5M stand-years.
  - One task per stand-year would cost 7.5M × 4.4–10.7 µs = 33–80 s of spawn overhead (E113), plus nondeterministic order.
  - One task per replicate costs 100 × ≤10.7 µs ≈ 1 ms.
- **INV-CX-4.** `franken_kernel::Cx` and `fs_exec::Cx` are never named in main-closure code. `fsqlite_types::cx::Cx` is named only inside the ingest closure, via `fsqlite::blocking` (no native attachment). If a later projection crate joins the main closure, it attaches the runtime's native `Cx` with `set_native_cx` (`cx.rs:1590-1592`) inside that one crate, and only after GATE-SUB-01 shows one id.
- **INV-CX-5.** Simulation determinism comes from content-addressed inputs, seed plans and fixed reductions. LabRuntime tests cover protocols (cancel mid-year, checkpoint commit, supervisor restart), not compute (R5 §2.11).

### 6.4 Crate map: B1's contribution, phase A (DESIGN; ceilings are smell thresholds, not promises)

| Crate | Layer | Closure | Ceiling (non-blank lines) | Precedent |
|---|---|---|---|---|
| `fforest-core` | S0 | main | 6k | ids, hash, det, Philox (lifts) |
| `fforest-units` | K | main | 5k | fmine-units 1,377 + forestry kinds |
| `fforest-time` | K | main | 2.5k | fmine-time 1,390 |
| `fforest-claim` | K | main | 12k | fmine-claim 10,738 |
| `fforest-ledger` | S1 | main | 9k | fmine-ledger 7,231 |
| `fforest-landbase` | K | main | 6k | new (reader + types only) |
| `fforest-cards` | K | main | 7k | fmine-materials 947 + TSV compiler |
| `fforest-stats` | K | main | 5k | fs-eproc lift + fsci wrappers |
| `fforest-runtime` | S1/R | main | 5k | fmine-runtime 3,445 |
| `fforest-cli` | U | main | 20k | generated from verbs.toml (mining's hand CLI reached 63.6k vs 44k, E065) |
| `fforest-testpit` | T | main | 10k | oracle fixtures; never a production dep |
| `xtask` | T | main | 15k | **has a budget row** (mining's 129k had none, E065) |
| `fforest-geo` | K-ingest | ingest | 18k | CRS 3k, polygons/coverage 7k, GeoTIFF 5k, shapefile/WKB 3k |
| `fforest-ingest` | V-ingest | ingest | 12k | landbase compiler binary |
| `fforest-fsim-worker` | worker | worker | 4k | phase B (M2+) |

Domain crates (stand, growth, market, gym, risk, carbon, decide, fa-bridge) belong to B2–B7. B1 fixes their rules, not their contents.

Units design (part of the `fforest-units` row):
- Distinct, non-convertible log-scale kinds: `BoardFeet<Scribner>`, `<Doyle>`, `<International14>`, plus `CubicFeet`, `CubicMetre`.
- Green and dry tons as distinct kinds.
- Moisture always carries `MoistureBasis`.
- Specific gravity always carries `SgBasis {Basic, AtMoisture(m), OvendryVolume}`.
- Conversions are Claims with MC distributions, never constants (E191, E234).

### 6.5 Scope budget: WIP, not LOC (DESIGN; learned from E057–E065, X-B1-10)

- **SCOPE-1.** At most **8 open crates** at any time. "Open" means the directory exists and the crate is not Implemented under mining's seven criteria (E013). `xtask check-scope` refuses a new `crates/*` directory while 8 are open, unless a dated owner waiver row exists.
- **SCOPE-2.** A crate directory may be created only when its phase is open and its first gate test exists. This prevents phase-B/C crates existing while phase-A ones do not (E057).
- **SCOPE-3.** Line ceilings stay as a smell detector: warn at 80%, require an amendment record at 100%. They are not the scope control. Rationale: at ~19.3k lines/day (X-B1-10), a 1.18M ceiling is two months of typing.
- **SCOPE-4.** xtask, the CLI and the testpit have rows. The CLI is generated, so verbs grow, not code.

### 6.6 Geospatial substrate: the Landbase (DESIGN)

**Data model** (K layer, `fforest-landbase`, std-only, no coordinates in public types except the manifest):

```rust
pub struct LandbaseId(pub Digest32);                // BLAKE3 of the sealed artifact
pub struct LandbaseManifest {                       // the only place CRS/coordinates appear
    pub crs: CrsCode,                               // registered code (e.g. EPSG:5070, EPSG:3005)
    pub cell_m: u16,                                // default 10 (TARGET: 10 m; 30 m sources mapped by coverage)
    pub tile_cells: u32,                            // 1,000 x 1,000 cells = 10 km tiles
    pub inputs: Vec<InputRecord>,                   // source URL, sha256, licence, vintage, producer
    pub producer: Producer,                         // FforestGeo{version} | ExternalOracle{tool,version} -> Transferred
    pub tolerances: GeoTolerances,                  // arc segmentation, snapping, distortion bound
}
pub struct Coverage { pub cell: CellId, pub unit: UnitRef, pub area_cm2: u32 }  // Exact class
pub enum UnitRef { Stand(StandId), Parcel(ParcelId), Smz(SmzId), Soil(SoilComponentId), Road(EdgeId) }
pub enum SpatialSupport {                           // carried by every Claim (E018 support)
    Cell(CellId), Stand(StandId), Parcel(ParcelId), Tile(TileId),
    FuzzedPoint { nominal: CellId, radius_m: u32, swap_probability_ppm: u32 },   // FIA (E253)
    County(Fips), Region(RegionId),
}
pub struct Adjacency { pub a: UnitRef, pub b: UnitRef, pub shared_edge_mm: u64, pub corner_contact: bool, pub gap_mm: u64 }
pub struct NetworkEdge { pub id: EdgeId, pub from: NodeId, pub to: NodeId, pub length_mm: u64, pub class: RoadClass, pub grade_permille: i16, pub season: SeasonMask }
pub struct LandbaseAmendment { pub base: LandbaseId, pub ops: Vec<AmendOp>, pub result: LandbaseId }  // compiled in ingest closure
```

**Invariants.**
- **INV-LB-1.** For every cell, Σ `area_cm2` over each partitioning layer equals the cell area minus declared no-data. This is integer arithmetic with largest-remainder rounding at ingest, checked at load (refusal `FFOREST-REF-1xx` LandbaseNotConserved).
- **INV-LB-2.** `area_gis` (Derived, equal-area CRS, distortion bound stated) and `area_legal` (from deeds: Assertion or Elicited) are separate claims and are never merged or reconciled silently.
- **INV-LB-3.** Harvest units are whole-stand unions or compiled candidate units. Adjacency counts corner contact and a declared distance band. A unit with perimeter²/area above a declared bound is flagged `fragmented-unit` (an exploitation detector, handed to B3).
- **INV-LB-4.** A FuzzedPoint support may never be joined to a cell finer than its radius. Plot-to-lidar or plot-to-NAIP matching is refused (E278).
- **INV-LB-5.** The kernel never parses a geometry file. Only `fforest-ingest` does.

**Build** (ingest closure, `fforest-geo`, std-only, extraction-ready with no forestry types):

| Item | Scope | Refuse |
|---|---|---|
| CRS | EPSG 4269, 4326, 5070 (CONUS Albers), 3005 (BC Albers), UTM NAD83/WGS84, generic Albers, LCC 2SP (state plane), Transverse Mercator. NAD83↔WGS84 as a recorded Helmert or declared-tolerance identity; the transform is a Claim (E030 pattern) | NAD27/NADCON, vertical datum conversions, PROJ strings, unregistered CRS (typed refusal) |
| Exact planar geometry | polygons with holes, validity check (refuse invalid, never auto-fix), area, clip, polygon∩grid exact coverage, buffers in projected CRS with declared segmentation error, robust predicates (fs-ivl lift) | geodesic buffering, 3D topology |
| Raster | GeoTIFF/COG read: strips/tiles, DEFLATE/LZW/PackBits, predictors 2/3, GeoKeys, overviews; nearest and area-weighted resampling only | writing GeoTIFF at M0; reprojection by interpolation of categorical rasters |
| Vector | shapefile (shp/shx/dbf/prj), WKB/WKT, GeoPackage via fsqlite (ingest) | Esri FGDB native (convert via oracle lane, recorded) |
| Point clouds | phase B: LAS 1.4 reader lifted from `fmine-io/src/las.rs` (972 lines) for small tiles; CHM/DEM from 3DEP products | raw LAZ in-graph (OPEN; oracle lane until a LASzip decision) |
| Network | snap lines to nodes with tolerance, edge length, DEM grade, crossings with streams | free-form road design in the kernel |

**Ask of the suite.**
- **U-GEO-1 (owner).** Should a suite geospatial crate exist, seeded from `fforest-geo` and `fmine-crs`? Fail-closed default: `fforest-geo` stays in forestry and keeps no forestry types, so it can be extracted.
- **U-GEO-2 (mining).** Converge the CRS registry format with `fmine-crs`.
- No ask of fsqlite (its R-tree exists, E121, and geopoly is not needed) or of fsci (ndimage label/EDT and the KDTree suffice, X-B1-15).

**External-oracle lane (DESIGN).** Until GATE-GEO-01/02 pass, landbases may be produced by external GIS tools run outside every Cargo graph [U]. Such a landbase has `producer = ExternalOracle`, evidence class `Transferred`, and is never gate-eligible for area certification. The kernel is identical either way.

### 6.7 FrankenSim consumption and matdb expansion (DESIGN)

**Worker products.** Content-addressed artifacts, D7 reduced lanes (E134):
- kiln response surfaces (drying time, final MC distribution, an energy proxy and stress-index flags) per (species, thickness, schedule, initial MC bin);
- char-depth curves (low priority).

These are produced by fs-porous with a wood board description and a Hailwood–Horrobin EMC adapter (adapters are on the menu, E139), and by fs-thermal with a wood virgin-to-char card. Each surface is a Claim at most Estimated (E133) until an fs-vvreg dataset exists (L4, E135).

**matdb expansion table:**

| Item | Physics? | Consumer law today | Placement | When | Priority (FS use) |
|---|---|---|---|---|---|
| Basic SG (green volume, ovendry mass) per species; carbon mass fraction of dry wood; bark SG and bark volume fraction | yes | none (queryable claims) | **Upstream** seed-v1, new property names, no schema change | M0–M1 | **P1**: weight-scaled payments (FS-1 sells by green ton), biomass, carbon (B6) |
| Green MOE + Mp for the 33 GTR-282 packs; new packs: shortleaf pine, red alder, Pacific silver fir (FS-1/FS-2 species missing, X-B1-12) | yes | `WoodMoistureLaw` | **Upstream** | M1 | **P1** |
| Green and 12% strength completion (MOR, compression ∥/⊥, shear, tension ⊥, hardness, work, impact): ≈ 33 × 10 × 2 = 660 claims minus ≈ 50 present ≈ 610 new scalar claims, ≈ 2.4–3k TSV rows | yes | strength laws (R3 §11.1 A) [U] | **Upstream** | M1–M2 | P2: stem breakage under wind (green MOR, B6); lumber yield (B4) |
| Kiln: wood board description + EMC adapter + oracle (analytical diffusion) on fs-porous | yes | fs-porous | **Upstream** as description/adapter/oracle; schedules are **not** matdb | M2+ | P3 (B4 mill) |
| Kiln schedules (FPL GTR-57 / AH-188 [U]) | no (recipe) | — | **Downstream** (scenario data in worker/forestry) | M2+ | P3 |
| Soil van Genuchten by texture (Carsel & Parrish / Rosetta [U]) | yes | fs-porous vG closures [U] | **Upstream if owner accepts soil** (OPEN, AS-04); else downstream, format-identical | M2 | P4 (B2 water lane, trafficability) |
| Char/pyrolysis wood card; heat of combustion (HHV) | yes | fs-thermal slab; none | **Upstream** card data | M3+ | P5 |
| Fuels (Scott & Burgan 40 [U]) | descriptors | no fire-spread law upstream | **Downstream** until FrankenSim owns a spread law | — | B6 |
| Pulp fibre (length, coarseness, composition) | yes | none | **Downstream** until B4 needs it, then upstream | — | low |
| Allometry (NSVB/Jenkins [U]), taper, site index, growth, mortality, regeneration, log rules, prices, costs, mill recovery | **no** | — | **Downstream** `fforest-cards` (constitutive-v1-compatible; capped Estimated/ModelledCalibrated) | — | B2/B4 |
| Standards tables (NDS, AWPA, APA, TAPPI) | — | — | **Refused** until an owner licence ruling (OPEN) | — | — |
| Spatial observations (soil map units, plots) | — | — | **Refused** in matdb; they belong in the Landbase and Claims | — | — |

**Worked hazard (FACT + [U]).**
- Loblolly's only SG row is 0.51 on a 12%-volume basis (X-B1-12).
- The FPL green-row (basic) SG for loblolly is 0.47 [U].
- A consumer that reads "specific_gravity" for biomass overstates carbon by 0.51/0.47 − 1 = **8.5%**.
- This is why SG basis is a type in `fforest-units`, and why the P1 card uses a distinct property name.

**Schema asks** (owner decisions; each has a fail-closed convention usable now):

| Ask | What | Cost upstream | Fail-closed convention |
|---|---|---|---|
| S-1 | Typed moisture-basis axis kind (dry/wet) in manifests, using `MoistureBasis` (X-B1-12) | possible `matdb.pack` bump (frozen v8) | Forestry rows use axis names `moisture_content_dry_basis` / `_wet_basis`. Forestry refuses any moisture axis without a basis. |
| S-2 | SG-basis convention | doc only | Property names `specific_gravity_basic`, `specific_gravity_ovendry_volume_at_12pct` (precedent: `specific_gravity_green_basis` in the GTR-190 packs, E157) |
| S-3 | Population variability distinct from measurement uncertainty (`UncertaintyModel` has 3 variants) | pack bump v8→v9 | Separate `*_cv` / `*_sd` claims (FSRI precedent, R3 §5.7). A CV is never turned into an error bar. |
| S-4 | Categorical claims (durability class, fuel model, grade) | new value kind | Integer selector axis plus a code table in a guide (Bond-pack precedent, R3 §6.4) |
| S-5 | Spatial observations | **not asked**: refused by design | Landbase supports (§6.6) |

**Landing lane.** Forestry prepares packs as complete bundles (`manifest.tsv`, `properties.tsv`, `FORESTRY_*.md` guide, `xtask/tests/forestry_*.rs` oracle). It sends them to FrankenSim's coordinator as `git format-patch` marked UNCOMPILED, or compiled when the host allows (Rule 3). Forestry never pushes to FrankenSim itself (read-only sibling rule). Once landed, they are data-consumed at the next pin.

### 6.8 franken_accounting bridge (DESIGN; B4/B7 own the pack)

- Subprocess only (`fa … --json`, X-B1-13). No FA crate is ever in a forestry graph while FA is on 0.5.0 (X-B1-1).
- FA receives money-only legs with memo quantities, as mining does (E081). Volumes, acres and tCO2e stay in forestry's subledger, because FA has no such units (E077).
- Depletion is computed in forestry: cost basis ÷ merchantable units, each a Claim. It is posted as money.
- Tract and stand dimensions map onto FA's `project` and `region` kinds until custom kinds exist (upstream ask). Cross-book consolidation (FS-3 REIT/TRS) is **refused** with a typed refusal while `fa-76hy` is open (E080). Fail-closed: per-entity statements only.

### 6.9 Naming (DESIGN, FACT-checked)

- Crates `fforest-*`; binary `fforest`; refusal codes `FFOREST-REF-nnn`; registry ids `FFOREST-…`.
- All checked free on crates.io on 2026-11-28 (X-B1-11). Reserve them in a naming ADR (mining BD-014 precedent, E071).
- **Reject `ffor-`**: `ffor` is an unrelated published crate, and a family prefix whose bare name is taken invites confusion. **Reject `ffs-`/`ff-`**: frankenfs owns `ffs-`.

### 6.10 Bets, gates and kill criteria (arithmetic stated up front)

**Bets.**

| Bet | Claim | Falsifier | Tested at |
|---|---|---|---|
| BET-B1-1 | Compile-once Landbase suffices for FS-1/FS-2 | More than one amendment per simulated year per 10k ac, or amendment latency above 60 s per 10 km tile | M2 (first FS-1 basket) |
| BET-B1-2 | One asupersync 0.7.0 id in the main graph blocks no M0–M2 deliverable | A required crate needs <0.7 in-process | M0 GATE-SUB-01, then every drift record |
| BET-B1-3 | FrankenSim lands forestry P1 packs | Two packs unlanded at 12 weeks each → all-downstream corpus (format-identical) | M1–M2 |
| BET-B1-4 | Lifted stable closure is bit-identical to origin | Any golden-vector mismatch at the pinned commit | M0 |

**Gates.** All are deterministic. "P(pass | defect)" depends on fixture coverage, stated as fixture size.

| Gate | Check | Pass criterion |
|---|---|---|
| GATE-SUB-01 | runtime ids per closure from `cargo metadata` | main closure: 1 asupersync id; forestry crates: 0 `#![feature]` |
| GATE-LIFT-01 | each lift vs origin at the pinned commit | 10⁴ Philox draws per key, 10³ e-process paths, 10³ log-law profiles hash-equal |
| GATE-GEO-01 | coverage conservation | 200 random stands and 50 SMZ strips with analytic areas: Σ exact coverage equals analytic area to 1 cm² per (cell, unit) rounding; INV-LB-1 holds on every tile of one FS-1 basket |
| GATE-GEO-02 | CRS | EPSG 5070, 3005 and UTM 15N/16N/10N forward and inverse on 10⁴ points vs an external oracle [U]: ≤ 1 mm; round trip ≤ 1 µm |
| GATE-GEO-03 | oracle parity | per-stand area from `fforest-geo` vs the external-oracle landbase on one FS-1 basket: max relative difference ≤ 10⁻⁶ |
| GATE-CARD-01 | data-consume parity | every data-consumed FrankenSim claim equals the worker's `fs-matdb-store` answer (value, unit, validity) at the same pin |
| GATE-INT-FSQL-01 | fsqlite admission to main | a published fsqlite requires asupersync ^0.7 and GATE-SUB-01 still passes |
| GATE-FSIM-RECONV | simbridge admission | FrankenSim lock has one asupersync id, its toolchain is the suite channel, and the Component contract is v1 |

**Kill criteria.**

| Kill | Trigger | Fallback |
|---|---|---|
| KILL-B1-GEO | GATE-GEO-01/02 not passed by M3 (month 9) | Freeze `fforest-geo`; landbases from the external-oracle lane only, `Transferred`, no area certification. Kernel unchanged. |
| KILL-B1-WORKER | two consecutive worker pins fail to build reproducibly | Kiln/char surfaces are fitted downstream from handbook data (Estimated), recorded. |
| KILL-B1-FSQL | no fsqlite release on ^0.7 by M2 | git-rev pin (stack-lock row) for a projection crate; if that fails, no projection DB (the CLI reads the ledger). |
| SCOPE-1 breach | more than 8 open crates for over 14 days | xtask blocks new crate directories. Never quietly re-scoped (E045). |

### 6.11 OPEN items (each with a fail-closed default)

| OPEN | Question | Fail-closed default |
|---|---|---|
| OPEN-B1-1 | Will FrankenSim's owner accept soil (and later fuels) as matdb content? | Downstream, format-identical. |
| OPEN-B1-2 | Licence posture for NDS/AWPA/APA/TAPPI tables | Excluded. |
| OPEN-B1-3 | LAZ decoding: build a LASzip decoder or keep the oracle lane? | Oracle lane; raw LAZ never in-graph. |
| OPEN-B1-4 | Does a suite geospatial crate get created (U-GEO-1)? | `fforest-geo` stays local and extraction-ready. |
| OPEN-B1-5 | EPSG dataset terms of use for embedding parameters [U] | Embed only the projection parameters needed, cite the defining publications, and record a licence row. |
| OPEN-B1-6 | GTR-282 species beyond the 35 packs, and loblolly basic SG 0.47 [U] | Transcribe from source in the P1 patch with page citations; until then forestry refuses SG-basis-ambiguous reads. |
| OPEN-B1-7 | Does `fs-porous` sorption accept the Hailwood–Horrobin EMC through an adapter without fitting GAB (R3 §11.2 A)? | Worker refuses to run a kiln case without a declared closure; no silent GAB fit. |

---

## 7. Flagship check

**FS-1 (southern pine, 100k ac).**
- Landbase: 4.05M 10 m cells, about 2,500 stands (ASSUMED 40 ac). Inputs are TreeMap 2023 (30 m, E285), FIA (FuzzedPoint support), SSURGO, LANDFIRE 2025 (E287), 3DEP DEM (E288), and stand and SMZ polygons (from the owner, synthetic).
- Haul runs on a compiled road graph. Roads are candidate deltas.
- Weight-scaled sales need basic SG and MC claims (P1 cards). The kernel compute envelope is 7.5M stand-years per ensemble on one task per replicate.
- Mills use worker-fitted kiln surfaces (P3).
- Served.

**FS-2 (Douglas-fir/hemlock; BC variant).**
- Landbase in EPSG 3005 or UTM 10N. BC VRI polygons (E259) and cutblocks compile to stands. No TreeMap exists for BC (E250).
- Steep-ground operability becomes DEM grade on network edges and cells. Riparian rules are compiled SMZ layers, where the exact-coverage amendment matters most (p95 11.4% error avoided). Windthrow uses lifted `fs-atmo` with green MOE/MOR (P1/P2).
- Missing species packs (red alder, Pacific silver fir) and Douglas-fir/hemlock MOR (E156) are P1/P2 asks.
- Served, with BC-specific CRS and VRI ingest in `fforest-ingest`.

**FS-3 (company).**
- Each acquisition is a new landbase compile (offline).
- Accounting is an FA subprocess with money-only legs. Consolidation is refused while `fa-76hy` is open: this is the substrate's hardest FS-3 gap and is reported as such.
- Served partially (OPEN via FA).

**Falsifier (b), re-checked for B1's domain.**

| Quantity | Published model and free data? |
|---|---|
| CRS mathematics | Yes: Snyder, USGS PP 1395 [U]; the EPSG terms are OPEN-B1-5 |
| GeoTIFF, LAS, shapefile and GeoPackage specs | Yes: OGC/ASPRS/Esri published specs [U] |
| Wood properties | Yes: FPL-GTR-282, US Government, public domain (E153–E158) |
| Basic SG and bark | Yes: Miles & Smith NRS-38 [U] |
| Kiln schedules | Yes: FPL GTR-57 / AH-188 [U] |
| Fuels | Yes: RMRS-GTR-153 [U] |
| Soil hydraulic parameters | Yes: Rosetta / Carsel–Parrish [U] |
| Graded-lumber design values and preservative retention standards | **No free model or data**: copyrighted tables (OPEN-B1-2). Forestry needs grade *mix* and prices, not design values (B4), so this is non-decisive for the gym. |
| LAZ decoding | Specification published [U]; no Franken implementation; oracle lane |

No decisive B1 quantity lacks both a model and free data.

---

## 8. Plan-ready summary (≤ 60 lines)

- **Postures (6):** Consume (exact crates.io pin), Lift (file-level, provenance header, `registries/lifts.toml`, golden test), **Data** (read FrankenSim seed-v1 TSV at a pinned commit), Worker (separate workspace), Oracle (dev/lab, outside every graph), Pattern.
- **Closures:**
  - *main:* `nightly-2026-08-31`, zero own `#![feature]`, one asupersync `=0.7.0` in `fforest-runtime`; consumes fsci-* `=0.5.1` and franken-kernel/-evidence/-decision `=0.7.0`.
  - *ingest:* `fforest-geo`, `fforest-ingest`; may link fsqlite `=0.5.1` (+ asupersync 0.6.2), confined.
  - *worker-fsim:* `nightly-2026-07-06`, path to frankensim at a pinned commit.
  - *mcp:* later, fastmcp `=0.14.0`.
  - *FA:* subprocess `fa --json` only.
- **Never in main:** FrankenSim crates, fsqlite 0.5.1, fastmcp 0.14.0, any FA crate, external geo crates, PROJ/GDAL FFI.
- **Lifts:** fs-blake3, fs-math det/eft, fs-rand philox + Sobol/Owen, fs-eproc (whole), fs-atmo log-law, fs-evidence color/claim_class/useful_bound, fs-ivl expansion/predicates (ingest). Analogues: fs-voi, fs-robust, EnSRF.
- **One-`Cx` invariants:**
  - INV-CX-1: only `fforest-runtime` names `asupersync::Cx`; xtask check-caps.
  - INV-CX-2: kernels take `KernelCtl{seed: PhiloxKey, now: ForestTime, budget: WorkBudget, cancel: &dyn CancelProbe}`.
  - INV-CX-3: one region task per replicate or tile; SoA inside; fixed-order reductions. Fermi: 7.5M stand-years would be 33–80 s of spawn overhead as tasks, versus ≈1 ms as 100 replicate tasks.
  - INV-CX-4: no `franken_kernel::Cx` or `fs_exec::Cx` in main; fsqlite only through `blocking` in ingest.
- **Pin policy:** P-1 exact pins, git only with a stack-lock row, path only in the worker. P-2 one runtime id per closure (GATE-SUB-01, `deny.toml` multiple-versions=deny). P-3 0.7.0 with default-features off. P-4 no sibling type in persisted formats. P-5 no `#![feature]`. P-6 quarterly drift record.
- **Crates, phase A (B1's share, ceilings as smell thresholds):**
  - main: fforest-core 6k, -units 5k, -time 2.5k, -claim 12k, -ledger 9k, -landbase 6k, -cards 7k, -stats 5k, -runtime 5k, -cli 20k (generated from verbs.toml), -testpit 10k, xtask 15k;
  - ingest: fforest-geo 18k, fforest-ingest 12k;
  - worker: fforest-fsim-worker 4k (M2+).
- **Scope:** SCOPE-1 at most 8 open (un-Implemented) crates, enforced by xtask. SCOPE-2 a crate is created only when its phase is open and its first gate test exists. SCOPE-3 LOC is a warning, not the control (mining ≈19.3k lines/day, M0 open). SCOPE-4 xtask and the CLI have budget rows.
- **Landbase types:** `LandbaseId`, `LandbaseManifest{crs, cell_m=10, tile_cells, inputs, producer, tolerances}`, `Coverage{cell, unit, area_cm2}`, `UnitRef`, `SpatialSupport{Cell, Stand, Parcel, Tile, FuzzedPoint{radius_m, swap_ppm}, County, Region}`, `Adjacency{shared_edge_mm, corner_contact, gap_mm}`, `NetworkEdge`, `LandbaseAmendment`.
- **Landbase invariants:** INV-LB-1 exact per-cell area conservation; INV-LB-2 legal and GIS area are separate claims; INV-LB-3 units are whole-stand or candidate unions, corner contact counts, a compactness flag; INV-LB-4 a FuzzedPoint is never joined below its radius, and plot matching is refused; INV-LB-5 the kernel never parses geometry.
- **Geo build:** CRS (4269, 4326, 5070, 3005, UTM, Albers, LCC, TM; Helmert as a Claim); exact polygons and coverage; buffers; GeoTIFF/COG read; shapefile/WKB; GeoPackage via fsqlite; road/stream network. Phase B: LAS 1.4 lifted from fmine-io.
- **Geo refusals:** NAD27, vertical datums, PROJ strings, FGDB, geodesic buffers, raw LAZ, in-kernel coordinates.
- **External-oracle landbase lane:** `Transferred`, never gate-eligible.
- **matdb upstream, in order:**
  - P1: basic SG, carbon fraction and bark for FS species; green MOE and Mp; new packs for shortleaf pine, red alder and Pacific silver fir.
  - P2: green and 12% strength completion (≈610 claims).
  - P3: kiln wood description, EMC adapter and oracle on fs-porous.
  - P4: soil van Genuchten (OPEN owner).
  - P5: char/HHV cards.
- **matdb downstream** (`fforest-cards`, constitutive-v1-compatible, capped Estimated/ModelledCalibrated): allometry, taper, site index, growth, mortality, regeneration, fuels, pulp fibre, log rules, prices, costs, mill recovery, kiln schedules.
- **matdb refused:** standards tables, and spatial observations in matdb.
- **Schema asks:** S-1 moisture-basis axis (fallback: `_dry_basis`/`_wet_basis` names); S-2 SG basis names (`specific_gravity_basic`); S-3 population variability (fallback: `*_cv`/`*_sd` claims); S-4 categorical claims (fallback: selector axis plus code table); S-5 spatial observations refused.
- **Hazard:** a 12%-basis SG used as basic SG overstates loblolly carbon by 8.5% (0.51/0.47 [U]). SG basis is a type.
- **FA:** subprocess with money-only legs. Depletion is computed in forestry. Consolidation is refused while fa-76hy is open (FS-3 gap).
- **Naming:** `fforest-*`, binary `fforest`, `FFOREST-REF-nnn`. `ffor` is taken on crates.io (unrelated); `ffs-` is frankenfs.
- **Bets:** BET-B1-1 Landbase suffices (M2). BET-B1-2 one 0.7.0 id (M0). BET-B1-3 FrankenSim lands P1 packs (M1–M2; 12-week kill). BET-B1-4 lifts bit-identical (M0).
- **Gates:** GATE-SUB-01, GATE-LIFT-01, GATE-GEO-01/02/03, GATE-CARD-01, GATE-INT-FSQL-01, GATE-FSIM-RECONV.
- **Kills:** KILL-B1-GEO (M3 → external-oracle landbase only). KILL-B1-WORKER (2 failed pins → handbook-fitted surfaces). KILL-B1-FSQL (M2 → git-rev pin → no projection DB). SCOPE-1 breach (more than 8 open for 14 days → block new crates).
- **OPEN:** B1-1 soil/fuels upstream (downstream); B1-2 standards licences (excluded); B1-3 LAZ (oracle lane); B1-4 suite geo crate (local, extractable); B1-5 EPSG terms (minimal parameters, cited); B1-6 GTR-282 transcription and basic SG values (refuse ambiguous SG); B1-7 fs-porous EMC adapter (refuse without a declared closure).
- **MOR corrections:** E120 missed mining's LAS reader; R5 §7.1's fsqlite 0.5.1 + asupersync 0.7.0 cannot share an id; E053's 0.5.0 pin is now 0.6.2 in mining's working tree; fsci is nightly (portable_simd).

---

### Bead update log

Recorded after the `br update` commands run (see the next section).
