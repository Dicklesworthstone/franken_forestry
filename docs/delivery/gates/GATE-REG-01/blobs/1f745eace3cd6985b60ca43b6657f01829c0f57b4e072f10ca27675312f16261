## 30. Substrate postures, closures, pins and the one `Cx`

### 30.1 What it owns and decisions served

Owns dependency posture, Cargo closures, pins, licence rulings and the single asupersync runtime (losses 4/6).

| Base fact (FACT; read-only git verified 2026-11-28) | Anchor |
|---|---|
| asupersync v0.7.0 (`d6364ac476b`); `9c64d5d89` is +197 commits (`r4_p5_checks.py`); fsci v0.5.1 resolves 0.7.0 | `Cargo.toml:24`, `Cargo.lock`; E101 |
| fsqlite v0.5.1 (`^0.6.2`; 0.7.0 patch fails), fnx v0.4.1, MCP v0.14.0 (`=0.6.2`, `nightly-2026-08-25`) resolve 0.6.2; post-0.5.1 fsqlite (`2fd94f0f7`, `9433883bb`) requests 0.7.0 (Cx APIs unreviewed) | pin `Cargo.toml`/`Cargo.lock`; C004 |
| FrankenSim `f2cc89fb85` (`nightly-2026-07-06`) path-deps 6 siblings (`asupersync`, `frankensqlite`, `frankenscipy`, `franken_networkx`, `franken_numpy`, `frankentorch`); `Cargo.lock` resolves 0.6.2 (`macros` 0.6.0) vs `constellation.lock` (`25a19cff1f79eb84`, 7 repos) 0.5.0 | `Cargo.toml:195–201`, `fs-{ledger,matdb-store,vskeleton,sparse,ad}/Cargo.toml`, `constellation.lock`, `Cargo.lock`, `rust-toolchain.toml:15` |
| fsci v0.5.1 declares a runtime edge in `fsci-conformance` and `portable_simd` in `fsci-linalg`; resolved effects are admission checks | `crates/fsci-conformance/Cargo.toml:43`; `crates/fsci-linalg/src/lib.rs:1` |
| FA `b91345bc` pins asupersync at git `78b64636` (0.5.0) | `Cargo.lock:122–124` |
| FF-SIM-00 `f2cc89fb856c8a187c5ff93f786ab399ffb9fa87` and FF-FA-00 `b91345bc593669140b3b748cac98781b3ece8c92` (both 2026-11-27) are on local `main` only: no remote branch or tag contains them (fetch 2026-11-28; review A03/EC-18). They diverge from `origin/main` (FrankenSim +167/−401 commits, FA +22/−51). Every other cited sibling rev is on a remote branch or tag (`d6364ac476b` is `v0.7.0`) | `git branch -r --contains`, `git merge-base`; `r6_P5_checks.py` |
| FrankenSim `origin/main` `58eff1e4e9` keeps all 15 §31.7 lift origin blobs and `LICENSE`; `data/matdb/seed-v1` (33 files) and `Cargo.lock` differ. FA `origin/main` `f32c64a610` keeps the asupersync `78b64636` pin and README's RED and `fa-76hy` text | `git rev-parse <rev>:<path>`; `r6_P5_checks.py` |

### 30.2 Verdicts on method

App. A.2 (`H-B1-A…D`, `H-B7-E`, X2, X5): `H-B1-C` → ADR-SUB-01; rest in §30.3.

### 30.3 Decisions

- **ADR-SUB-01 — Six postures, per dependency and closure (§30.4; H-B1-C).** Why: the suite resolves asupersync 0.7.0,
  0.6.2 and 0.5.0 on three toolchains, so the checkable unit is a closure with one runtime id. Per-dependency
  postures also fix what admission reads (§30.4): a sibling move fails one row, not every build. *Rejected:*
  mining's one graph, 0.6.2 patched to git `a5d23e8` (it forces one runtime on siblings that resolve 0.7.0 and
  0.5.0; H-B1-A; C003, C004; its lock, lifts and `deny.toml` stay Pattern).
- **ADR-SUB-02 — Main: `nightly-2026-08-31`, one asupersync `=0.7.0`, owned by `fforest-runtime` (INV-P7).** Why:
  fsci needs `portable_simd`; fsci v0.5.1 resolves 0.7.0 and fsqlite's post-0.5.1 revisions request it. 0.7.0 removed
  no public item, but nine types lost `UnwindSafe` (`CHANGELOG.md:121–138`), so `fforest-runtime` holds no
  asupersync value in `catch_unwind`. *Rejected:* 0.6.2 plus `[patch]` (fsci v0.5.1 resolves 0.7.0; C004); stable (no
  `portable_simd`); a second id in main (splits replay digests).
- **ADR-SUB-03 — Ingest is a separate closure by default.** Why: fsqlite in main would be a second id (C004); one
  workspace, metered by KILL-SUB-CLOSURES, keeps the FIADB SQLite and GeoPackage readers. *Rejected:* an fsqlite git
  rev in main now (X2 E-03: untagged, `Cx` in APIs; GATE-INT-FSQL-01 decides); external geo crates (H-B1-D;
  GIS tools are Oracles); Oracle conversion of every SQLite source (KILL-SUB-FSQL's fallback: `Transferred` rows).
- **ADR-SUB-04 — FrankenSim physics runs in a `worker-fsim` workspace on `nightly-2026-07-06`.** Why: every physics
  carrier reaches `fs-exec`, asupersync and nightly `fs-qty` (X-B1-6), and its outputs are offline-fitted surfaces
  (D7, E134), so the boundary costs O(10²) runs per pin (WS-KILN: 330), never an inner-loop call. *Rejected:*
  FrankenSim in main or as its domain (its nightly and unpinned asupersync enter main; H-B1-B; C001); a
  FrankenSim `--json` CLI (none verified [U]); linking its physics crates only (they reach `fs-qty`).
- **ADR-SUB-05 (retired alias of P4 §29.3 ADR-SURF-02).** Closure facts (`fastmcp_rust =0.14.0`,
  `nightly-2026-08-25`, `asupersync =0.6.2`, 570) live in §30.5.
- **ADR-SUB-06 — franken_accounting only by subprocess `fa … --json` (P3C ADR-ACCT-01; pin in §34).** Why: FA links
  a third asupersync (0.5.0) and was RED at its last verified tip (E078); a process boundary removes runtime-id
  coupling, and pinned binary/exit-table digests (§34.2) freeze its contract. *Rejected:* linking FA crates (pulls
  0.5.0 and RED build into main; 563); building a GL in forestry (duplicates accounting; KILL-FA-BRIDGE); `fad`
  before M4 (adds daemon lifecycle before FA stabilizes; OPEN-FA-1).
- **ADR-SUB-07 — Pin policy P-1…P-11 (§30.6).** Why: mining's pins moved twice in one day (E053 vs P00-OBS-1); exact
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
- **ADR-SUB-11 — A git pin admits only when retrievable: reachable from a named ref on its declared remote, or
  archived as a verified bundle (P-10; review A03).** Why: FF-SIM-00 and FF-FA-00 exist only on the owner's local
  `main` (§30.1), so a fresh host cannot rebuild the lifts, cards, worker or FA binary they anchor, and one rebase or
  lost disk orphans every fact read at them. A pushed ref costs nothing; a `git bundle` (whole repositories today:
  FrankenSim 0.86 GiB, FA 0.08 GiB) unblocks M0 without the push, and its SHA-256 binds the exact bytes.
  *Rejected:* the sibling checkout (mutable, P-1); `git archive` alone (proves a tree, not the commit or sibling
  revs); waiting for publication (blocks M0 lifts on another repo); silently repinning to `origin/main` (its card
  data and `Cargo.lock` differ, §30.1).

### 30.4 The six postures

| Posture | Meaning | Coupling | Admission |
|---|---|---|---|
| **Consume** | crates.io crate in one closure | exact `=x.y.z` | stack-lock row; `admitted` only with `Cargo.lock` line (E067) |
| **Lift** | file copy from origin repo | provenance header, `lifts.toml`, golden | GATE-LIFT-01 at origin pin |
| **Data** | FrankenSim matdb TSV bundles at pin | git blob ids in pin manifest | GATE-CARD-01a; landed bundles only (§32.5) |
| **Worker** | own process/build (`worker-fsim`, `mcp`, `fa`) | artifacts or pipe JSON | GATE-WORKER-01, GATE-FA-01 |
| **Oracle** | dev/lab/ingest tool (FF-ORA) | hashed outputs, `Transferred` | version + digest; never linked; no self-regenerated fixtures (E042) |
| **Pattern** | design copied, no code | none | cited in consuming CONTRACT.md |

### 30.5 Closures

| Closure | Workspace | Toolchain | asupersync | Members | Consumes | Exit condition |
|---|---|---|---|---|---|---|
| **main** | `/` | nightly-2026-08-31 | one, `=0.7.0`, `fforest-runtime` only | every `fforest-*` not below | fsci-* `=0.5.1`; fnx-algorithms `=0.4.1` (M2) | permanent |
| **ingest** | `ingest/` | nightly-2026-08-31 | one, fsqlite's (0.6.2 today), never named | `fforest-geo`, `fforest-ingest` | fsqlite `=0.5.1` via `fsqlite::blocking` | GATE-INT-FSQL-01 |
| **worker-fsim** | `worker-fsim/` | nightly-2026-07-06 | FrankenSim's (path, 0.6.2 at read) | `fforest-fsim-worker` (M2) | `git archive` exports of frankensim + all 6 path-referenced constellation siblings (`constellation.lock` revs matching `Cargo.lock`) in `vendor/` | GATE-FSIM-01 |
| **mcp** | `mcp/` | nightly-2026-08-25 | one, `=0.6.2` | `fforest-mcp` (M2) | fastmcp-rust `=0.14.0` | UA-FMCP-1; out of process |
| **FA** | none | FA's | none in any forestry graph | `fforest-fa-bridge` (M4) calls `fa` | FA binary at FF-FA-00 (§34.2) | none; linking needs a new ADR |
| **experimental** | `experimental/` | nightly-2026-08-31 | at most main's `=0.7.0`, via main path deps | Research crates, e.g. `fforest-slice` (ADR-TRACK-01, BD-601) | main public APIs by path, one way | never in a release closure; moves by §31.8 amendment |

- **Layout.** Root `Cargo.toml` sets `exclude = ["ingest", "worker-fsim", "mcp", "experimental"]`, each with its
  own `Cargo.lock` and `rust-toolchain.toml`. **Never in main:** FrankenSim, fsqlite, fastmcp, FA or external geo
  crates (UA-SUITE-2), or PROJ/GDAL/PDAL FFI. **Never named (INV-CX-4):** `franken_kernel::Cx`, `fs_exec::Cx`,
  `fsqlite_types::cx::Cx`, `franken_evidence`, `franken_decision`. Path deps from ingest, worker-fsim and mcp reach
  only asupersync-free S0/K0 (`fforest-core`, `-claim`, `-landbase`, §31.5), never `fforest-ledger`/`-runtime`.
- **INV-SUB-1.** Only these cross a closure boundary, each in a frozen format with a golden-tested reader. Rows live in
  `registries/crossings.toml` (FMT-CROSS-1, BD-016): one `[[crossing]]` per row and direction, with `crossing`, `from`
  and `to` (ClosureId), `formats` (FMT or FF-* row ids) and `owner`; `xtask check-crossings` checks it (522, 563):

| Crossing | Direction | Format | Owner |
|---|---|---|---|
| sealed Landbase | ingest → main | FMT-LB-1 | P3A §13 |
| corpus bundle (manifest, records, notices) | ingest → main | FMT-CORPUS-1, FMT-DATASRC-1, FMT-NOTICE-1 | P5B §33 |
| quarantine output (report, emitted rows: corpus tables, §28.12 uploads) | ingest → main | FMT-DATASRC-1 | P5B §33.4 |
| analog mill universe | ingest → main | FMT-MILLU-1 | §33.8 |
| resolver snapshots, with mirror and publication evidence; no witness | ingest → main | FMT-SNAP-1 | P2 §12.4, §33.9 |
| FIA pair corpus and hold-out manifest | ingest → main | FMT-FIAPAIR-1 | P3A §14 |
| BC plot-pair corpus | ingest → main | FMT-BCCORPUS-1 | P3A §14 |
| worker reduced surfaces | worker-fsim → main | FMT-SURF-1 | §32.8 |
| worker card-claim table | worker-fsim → main | FMT-CARDPARITY-1 | §32.13 |
| FA intent, plan and reply JSON | main ↔ `fa` process | FMT-FAINTENT-1; FA's CLI JSON at FF-FA-00 | P3C §25 |
| CLI envelope | mcp ↔ main | FMT-ENV-1 | P2 §11.4 |
| data-leaf result line (`fforest-ingest` stdout, retained in CAS) | ingest → main | FMT-DATASRC-1 | P5B §33.7 |
| mill rank key and sealed haul cells (a `fforest-mirror` file, mode 0400) | sealer (`fforest-gym`, main) → ingest | FMT-MILLKEY-1 | P4 §27.7, P5B §33.8 |
| pre-sale package classifications (one manifest per package, beside its snapshot) | ingest → main | FMT-PRESALE-1 | P5B §33.8 |

An S0 DTO that ingest writes and main reads crosses only inside one row above; a new crossing needs its row and
FMT id before its producer bead lands (522).

```toml
# registries/crossings.toml (FMT-CROSS-1, BD-016), §30.6 TOML; one [[crossing]] per table row and direction
# Row type and decoder: S0 `fforest-core::assurance` (BD-117, B3D-LEAD-21a); `xtask check-crossings` keeps
# its std-only reader (B3D-WP-00-10), and BD-117's golden decodes the same rows.
[[crossing]]
crossing = "sealed Landbase"   # string: the table's Crossing cell
from = "Ingest"                # ClosureId variant name (§30.6 enum spelling, B3D-WP-00-16)
to = "Main"                    # ClosureId variant name
formats = ["FMT-LB-1"]         # [string]: the row's FMT or FF-* ids
owner = "P3A §13"              # string: the row's owning section
```

**G-XCHG** enforces INV-SUB-1 over FMT-CAS-1 exchange files: producers stage by format and root digest; under
`fforest-mirror` (330 else), open regular staged files no-follow (a symlink or other non-regular entry refuses 218), verify CAS/payload digests (218), listed format
(522) and pinned ancestry/terms/authority (518/251/253/264), run the INV-DATA-2 dictionary scan (`scan`:
265/266, through the ingest leaf of P5B §33.7), parse actual bytes and atomically install by digest.
The entry installs at `exchange/<format-id>/<digest>/` with a P-8 FMT-DATASRC-1 `PromoteReceipt { format_id, digest, staged_path, promoted_path, checks }` written last; identical bytes return that receipt verbatim, and FMT-SNAP-1 is decoded and its SnapshotId recomputed (218); refusal leaves `exchange/` unchanged; main rechecks digests on open; pipes
retain bytes in CAS. Converging runtime ids never authorizes collapsing processes.

### 30.6 Stack lock, allowlist and pin policy

`franken-stack.lock` (FMT-STACK-1, mining's format, E054) has one row per foundation, `candidate` until its
`Cargo.lock` line or binary digest, P-10 retrieval and P-11 probes are recorded (`admitted`; DESIGN):

| Row | Repo | Posture | Closure | Pin | Confined to | Admitted |
|---|---|---|---|---|---|---|
| FF-AS-00 | asupersync | Consume | main | `=0.7.0`, defaults off, `slim-runtime-profile`; prove forbidden features absent after unification | `fforest-runtime` | M0 WP-02 (BD-077) |
| FF-SCI-00 | frankenscipy | Consume | main/ingest | exact v0.5.1; P-7/P-9 | named modules | fsci-opt M2, BD-542 |
| FF-NX-00 | franken_networkx | Consume | main | fnx-algorithms `=0.4.1`; `fnx-runtime` `asupersync-integration` off (`<0.7`, `fnx-runtime/Cargo.toml:19`); scoped to MinCostWelfare (zero traded flow when every bid < every ask; bypass carries untraded supply) | `fforest-woodflow` (dispatch, post-GATE-WOOD-05); `fforest-market::market::clearing` (MinCostWelfare) | M2 |
| FF-FK-00 | franken-kernel/-evidence/-decision | Pattern (via FF-AS-00) | main | `=0.7.0`, asupersync's | named by no forestry crate | OPEN-SUB-FK |
| FF-SQL-00 | frankensqlite | Consume | ingest | `=0.5.1` | `fforest-geo::gpkg`, `fforest-ingest::sources` | M0 |
| FF-SIM-00 | frankensim | Lift + Data + Worker | main, worker-fsim | `f2cc89fb856c8a187c5ff93f786ab399ffb9fa87` (local only; P-10 pending) + exported constellation sibling revs matching `Cargo.lock` [U: a constellation set that builds `--locked`] | §31.7 targets; `cards`; worker | M0 / M2 |
| FF-NIX-00 | nix | Consume | main | exact crates.io pin, version set by the owner at the M0 freeze (B3D-LEAD-09); crates `nix`; features `user`, `socket` | `fforest-gym::peer` | M0 |
| FF-ED25519-00 | the Ed25519 crate the owner names | Consume | main | exact crates.io pin, crate and version set by the owner at the M0 freeze (B3D-WP-02b-03) | `fforest-gym::arena`, `fforest-ledger::witness`, `fforest-ledger::humanact`, the recovery drill (BD-652) | M0 |
| FF-MCP-00 | fastmcp_rust | Consume | mcp | `=0.14.0` | `fforest-mcp` | M2 |
| FF-FA-00 | FA | Worker (binary) | FA | git rev + binary digest + exit-table digest (§34.2; read `b91345bc593669140b3b748cac98781b3ece8c92`, local only; P-10 pending) | `fforest-fa-bridge` | M4 |
| FF-ORA-* | GDAL/PROJ/PDAL [U], FVS by tag (`2027.1.1`, C009), HiGHS, sqlite3 [U], `curl`, `bsdtar`, `pdftotext`, `zic` and `zdump` (tzcode of the pinned tzdata release), `shasum -a 256` | Oracle | none | version + binary digest | fixtures; ingest runners | per fixture |
| FF-PAT-* | mining lock, lifts, deny and region model | Pattern | none | named git revision | CONTRACT.md | — |

Allowlists are per closure (main permits FF-AS-00 lock deps, §30.6 suite rows, `serde`/`serde_json`; sigs: P4
OPEN-AUTH-1, plus an M0 Ed25519 crate row confined to `fforest-gym::arena`, `fforest-ledger::witness`,
`fforest-ledger::humanact` and the recovery drill, and from M2 to `fforest-authd` (Sim and Shadow signing)
and `fforest-authz` (verification only); peer credentials: an M0 `nix` row (features `user`, `socket`;
getuid, getpeereid, SO_PEERCRED) confined to `fforest-gym::peer` and, from M2, `fforest-authd::peer`;
TIFF: P3A OPEN-GEO-TIFF). Ingest tools (unpinned tool → 526; outputs enter quarantine `Transferred`):

| Need | Posture | Home | Known answer |
|---|---|---|---|
| TOML registries | UTF-8 single-line basic/literal strings, dotted bare keys, tables, arrays-of-tables, arrays, finite ints/floats, bools, quoted ISO dates, `#` comments; reject duplicate keys/tables & array-table collisions; inline tables/multiline/dates/inf/nan → 527 | `fforest-core::registry` | `registry_minimal.toml` round-trip + malformed 527 fixtures |
| SHA-256 (ADR-LEDGER-02) | own std code (not L-01) | `fforest-core::sha256` | FIPS 180-4 + 10⁴ vs `shasum` |
| HTTP(S) / zip / PDF | Oracle `curl` (`MirrorReceipt`), `bsdtar` (member hashes), `pdftotext -layout` (untrusted) | `fforest-ingest::{mirror,quarantine}` | 404 → 268; member hashes match; pinned TTPT/LDAF/BCTS parse |
| CSV / clock | RFC 4180; §30.8 clock | `fforest-ingest::{dialects,clock}` | zero dropped rows |

Pin policy (DESIGN; B1 §6.2):

- **P-1.** Exact crates.io pins; git revs need a stack-lock row (tag/"untagged" + fallback); suite path deps exist
  only in `worker-fsim/vendor/` `git archive` exports (never working trees).
- **P-2.** Main = 1 asupersync id; others ≤ 1; scan all targets' unified features; `deny.toml` denies unskipped dups.
- **P-3.** `asupersync =0.7.0`, defaults off, named features (`nightly-outcome-try`, `Cargo.toml:143`, off); re-pins
  record CHANGELOG breaks (`:641–650`); HEAD-only fixes wait for a tag (UA-ASUP-4).
- **P-4.** Persisted formats hold zero sibling types (E031; else 520 SiblingTypeInFormat, B3D-WP-00-18). Persisted
  forestry formats live in S0/K, a rule with no refusal code (B3D-WP-00F-5). Four kinds live in their own crate
  instead, and this list is their record:
  - read only by T `xtask`, or by xtask and a T verifier: FMT-STACK-1, FMT-DRIFT-1, FMT-CIRECEIPT-1, FMT-LIFT-1,
    FMT-ALLOW-1, FMT-LAYER-1, FMT-LAYERGRAPH-1, FMT-DISTTGT-1, FMT-ASK-1, FMT-ATTACK-1 and FMT-KA-1;
  - read only inside the ingest closure: FMT-FSQL02-1 (`fforest-ingest::sources`), FMT-CRS-1, FMT-LBSRC-1,
    FMT-DIALECT-1, FMT-MILLEVT-1, FMT-MIRROR-ID-1 and FMT-MIRROR-WEEK1-1;
  - a T verifier's own record format: FMT-REVIEW-1 (`fforest-verify::testpit`);
  - a format whose type lives in the S1, E or U crate that owns its store or surface (520 still checks sibling
    types): FMT-LEDGER-1, FMT-CAS-1's store (its framing is S0 `fforest-core::cas`), FMT-WITNESS-1,
    FMT-BOOTCHAIN-1, FMT-SCORECARD-1, FMT-ENV-1, FMT-VERBS-1, FMT-BRIEF-1 and FMT-VERBPLACE-1.
- **P-5.** Zero `#![feature]` in forestry crates (`xtask check-features`; 517 FeatureGateInForestry).
- **P-6.** Quarterly `xtask substrate-probe` (`fforest substrate drift`, `fforest substrate drift record`) reads git objects/refs, picks
  each row's highest release tag, and diffs pin/tag/tip lock ids, toolchain, licence digest, lifts, CardPin blobs
  and worker edges into sorted `SiblingMove` rows + P-8 probe digest (host + pin scope). Writes an append-only UTC
  quarter record (duplicate returns prior record); RePin needs admitted gates, else NoOp with reason.
- **P-7.** Record resolved features (`fsci` `serde_json` `preserve_order`/`float_roundtrip`), `rayon` paths and
  duplicate pairs from main's actual `Cargo.lock` at admission (mining's 9 skips are lineage only; `asupersync`
  v0.7.0 alone carries 21 duplicate crate names in its own lock, `r4_p5_checks.py`). Each skip names both ids,
  forcing paths and retirement rule: a `deny.toml` `[[bans.skip]]` table with `ids` (both `name@version` ids),
  `paths` (per id, one `->`-joined package-id chain from a workspace member) and `retire`. A skip is proved when
  both paths are in `cargo metadata --locked`'s resolve graph; missing, unproved or surplus skips return 518.
- **P-8.** Canonical JSON (`fforest-core::canonical`, S0; used by FMT-SURF-1, FMT-MILLU-1, FMT-FAINTENT-1,
  FMT-GATEREC-1 and P2 §10.6 FMT-SETTLE-1 `SettlementReceipt`) is compact UTF-8 with no BOM, insignificant
  whitespace or trailing newline. No Unicode normalization (preserve raw UTF-8; no NFC/NFD, U+00E4 ≠ `a`+U+0308).
  Object keys sort strictly ascending by raw UTF-8 bytes (`str::as_bytes`, not UTF-16); duplicate keys after
  unescaping refuse (218). Arrays preserve order. Strings escape only `\"`, `\\`, `\b`, `\f`, `\n`, `\r`, `\t` and
  `\u00xx` (lowercase hex) for `0x00..=0x1F`; `/` and `≥ 0x20` UTF-8 stay literal; unpaired surrogates refuse (218).
  Integers emit base-10 without `+`/leading zeros (`i128`/`u128` as quoted decimals). Finite `f64` refuses NaN/±∞
  (218), maps `-0.0` → `0`, and uses shortest round-trip ES2015 / RFC 8785, section 3.2.2.3 decimal (fixed for
  `10^-6 ≤ |x| < 10^21` without `.0` on ints; lowercase `e+`/`e-` without leading exponent zero outside). Decoders
  reject non-canonical bytes with 218. Golden (`r4_p5_checks.py`, 137 B, SHA-256
  `920109c9f96a160cf4866ee3d446e1ef5f03d856323067474fba24241210bb83`):

```json
{"a":1,"b":[0.000001,1e-7,100000000000000000000,1e+21],"big":"170141183460469231731687303715884105727","z":0,"ä":"line\n\"q\"\\/\u0001"}
```
- **P-9.** Each admitted fsci/fnx kernel names its rayon use and determinism class (P2 OPEN-DET-1; 220).
  Compare replay digests at 1 and 4 threads; use the measured weaker class or hold the entry.
- **P-10 (ADR-SUB-11).** A git pin is a full object id (40 hex SHA-1 or 64 hex SHA-256) with its tree id; an
  abbreviated or tag-only rev refuses 529. It is retrievable when a fresh clone of the declared remote reaches it
  from a named branch or tag (`RemoteRef`), or when a `git bundle` holding it sits in CAS with its SHA-256 in the
  row and an empty repository reproduces the tree id after `git bundle verify` and fetch (`Bundle`). An
  `Unverified` row stays `candidate`, its anchors read "local unpublished commit", and GATE-SUB-01, GATE-LIFT-01,
  GATE-CARD-01a/01b, GATE-WORKER-01 and GATE-FA-01 cannot pass at it (529). A move to a published commit is a P-6
  `PinUnreachable` drift-record re-pin through those gates.
- **P-11 (review A04).** Admission builds and runs the smallest real forestry workload per closure and configuration
  (production, test, ingest, worker where they differ): `xtask admit-probe` compiles `xtask/probes/<closure>-<config>`
  `--locked` on the pinned toolchain and records the resolved package/feature graph digest, build seconds, run
  milliseconds, peak RSS and binary digest (`ClosureProbe`). Metadata-only evidence leaves a row `candidate` (518).
  Forbidden features are checked per configuration's unified graph, so a test-only edge that re-enables one fails
  (`default-features = false` is not enough); an edge reachable only from an upstream conformance workspace
  (`fsci-conformance`) is outside the probe graph and rejects nothing. `#![forbid(unsafe_code)]` scopes to forestry
  crates, never to dependencies or OS code. *Why:* metadata shows declared edges, not what unifies, compiles, links
  or costs.

### 30.7 The licence rider

- **FACT.** Nine pinned repos share the 73-line `LICENSE`, SHA-256
  `32a82e0a5754e72e51fae44b65a936c831c07376f21c90f5fb9e76897fcc3509`. Its 51-line rider
  (`asupersync v0.7.0:LICENSE:12–62`, including LF bytes) has SHA-256
  `f96c1ed70c33ff04100c64c15be59c886a39fd3c2b4ea0bef3f886c587e60053` (`r5_A_checks.py`).
  Rider "use" includes automated evaluation (`:34–39`). `fsci` v0.5.1 declares MIT; `fsqlite` uses `license-file`.
- **FMT-STACK-1.** §30.6 `[[archive_licence]]` strings: package (Cargo id), archive_sha256, repo_licence_sha256,
  manifest_licence and disposition (`held` or `archive`, the latter requires member_path and member_sha256).
  Raw archive/blob/member bytes use lowercase SHA-256. BD-014 checks coverage and unique (package, archive_sha256);
  BD-015 checks archive text independently of the manifest. A held archive blocks release.
- **FMT-DISTTGT-1 (BD-015).** `registries/distribution_targets.toml` rows are typed below. Match raw artifact
  and approval bytes. Validate owner clearance (OPEN-SUB-RIDER) for that target and artifact under OPEN-AUTH-1
  when available. M0 stays empty and holds releases without signing (§30.12).
- **G-RIDER.** `xtask check-licences` checks archive rows and pinned rider (missing row → 518/8).
  `xtask check-licences --artifact <path> --target <target>` checks release bytes and approval. `--artifact` is one
  tar or zip release archive whose root `LICENSE` member's lines 12–62 (LF bytes) hash to the rider SHA-256 above.
  xtask screens no names: Restricted Party status is the owner's recorded finding (`restricted_party`,
  OPEN-SUB-RIDER). Missing or altered rider, held archive, missing/invalid approval, Restricted Party or unlisted
  target → 269/7.

```toml
# registries/distribution_targets.toml (FMT-DISTTGT-1, BD-015), §30.6 TOML; at M0 only `version = 1`, no rows
version = 1                 # u32 format version
[[target]]
target = "…"                # string: exact distribution target id, unique; `--target` must equal it
artifact_sha256 = "…"       # string: 64 lowercase hex, SHA-256 of the raw release artifact bytes
approval_sha256 = "…"       # string: 64 lowercase hex, SHA-256 of the raw owner approval bytes
approval_path = "docs/delivery/…"  # string: repo path of that approval file
restricted_party = false    # bool: the owner's recorded finding for this target; true refuses 269
```

### 30.8 One `Cx`: KernelCtl and INV-CX-1…5

```rust
// fforest-core::kernelctl (S0; DESIGN); no asupersync type.
pub trait CancelProbe { fn requested(&self) -> bool; }  // polled between stand-years or tiles
#[derive(Clone, Copy)] pub struct WorkBudget { pub stand_years: u64, pub solver_iters: u64 }
pub struct KernelCtl<'a> { pub seed: PhiloxKey, pub now: ForestTime, pub budget: WorkBudget,
    pub determinism: DeterminismClass,  // P2 §12.4: the class the run was admitted at
    pub cancel: &'a dyn CancelProbe }
pub trait Kernel { type Input; type Out;  // pure (INV-P5): reads only ctl and inp
    fn run(&self, ctl: &KernelCtl<'_>, inp: &Self::Input) -> Result<Self::Out, KernelStop>; }
pub enum KernelStop { Refused(Refusal) /* P2 §11.4 */, Cancelled { at_step: u64 }, BudgetExhausted { at_step: u64 } }
// From<Refusal> for KernelStop; fforest-runtime maps Cancelled/BudgetExhausted to RuntimeRefusal (exit 4)
// fforest-runtime (S1; DESIGN), the only crate naming asupersync.
pub struct Runtime { cx: asupersync::Cx }  // private root for child regions and replicate admission
pub struct ReplicateId(pub u32);  // dense from 0; fixes the reduction order
pub enum RuntimeRefusal { Budget { done: Vec<ReplicateId> }, Cancelled { done: Vec<ReplicateId> }, // exit 4
    Kernel { at: ReplicateId, refusal: Refusal },  // the kernel's own code and exit
    Plan { refusal: Refusal } }  // pre-spawn validation: 110 (exit 2)
pub struct ReplicatePlan { pub replicates: Vec<ReplicateId>, pub seed_root: PhiloxKey, pub budget_each: WorkBudget,
    pub now: ForestTime, pub class: DeterminismClass }  // copied into every replicate's KernelCtl
pub fn run_replicates<K: Kernel>(rt: &Runtime, plan: &ReplicatePlan, k: &K, inp: &K::Input)
    -> Result<Vec<(ReplicateId, K::Out)>, RuntimeRefusal>;  // sorted by ReplicateId
```

- **INV-CX-1.** `xtask check-caps` resolves aliases, re-exports and qualified paths in all targets, including tests.
  Runtime alone may use `asupersync::*`, `open_child_region`, `std::thread::spawn`,
  `std::thread::Builder::spawn`, `rand::*`, `rand_core::OsRng`, `getrandom::*` and `fastrand::*`.
  Other entropy providers need §30.6 admission. K uses Philox. Clock `std::time::{SystemTime,Instant}::now`
  also permits `fforest-ingest::clock` (wall stamps) and T `xtask`, `fforest-verify::testpit` (harness).
  `std::process::Command` permits runtime, `fforest-ingest::{mirror,quarantine,compile}`, `fforest-fa-bridge`,
  `fforest-mcp`, `fforest-verify::testpit` and `xtask`. S0/K prohibit `std::{fs,net,env}` except local
  fixture files and environment reads in private `#[cfg(test)]` items. Report path/layer with 516/8.
- **INV-CX-2.** Derive replicate streams from `(seed_root, ReplicateId)`: `seed` and `tile` are the first 12 bytes, little-endian, of `derive_key("FFOREST-PHILOX-1/replicate")` over seed_root's §12 bytes then u32le ReplicateId, and `kernel` is seed_root's (K_n; identity-keyed draws inside it compose per §12.4); charge work units pre-step; stop at
  zero budget/cancel. Publish only when all finish; on error join all children and return sorted finished ids +
  lowest failing kernel refusal or budget/cancel (exit 4). Validate the plan pre-spawn: ids exactly 0..n−1 ascending with n ≥ 1 and `budget_each` not all zero, else `Plan` with 110 (exit 2).
- **INV-CX-3.** One task per replicate/tile; fixed reduction order. 7.5M stand-years at E113's 4.4–10.7 µs/task =
  33–80 s vs ≤1.1 ms for 100 tasks (DERIVATION, `r4_p5_checks.py`; historical E113 medians).
- **INV-CX-4.** Never name sibling `Cx` outside runtime (`fsqlite::blocking` owns its thread runtime,
  `blocking.rs:14–17`).
- **INV-CX-5.** LabRuntime seeds 0–999 (mid-unit cancel, quiesce, checkpoint interrupt, restart): 0 task leaks, 0
  uncommitted heads, last committed head recovered; compute replay is tested under §12.

```rust
// xtask (DESIGN). FMT-STACK-1 is the TOML form of FoundationRow.
pub enum Posture { Consume, Lift, Data, Worker, Oracle, Pattern }
pub enum ClosureId { Main, Ingest, WorkerFsim, Mcp, ExternalFa, Experimental }
pub enum GitObjectId { Sha1([u8; 20]), Sha256([u8; 32]) } // full ids only (P-10)
pub enum Retrieval { RemoteRef { remote: String, refname: String }, Bundle { sha256: Sha256, cas: Digest32 },
    Unverified }  // Unverified never admits
pub struct GitPin { pub commit: GitObjectId, pub tree: GitObjectId, pub tag: Option<String>,
    pub retrieval: Retrieval }
pub enum Pin { CratesIo { exact: String }, GitRev { pin: GitPin, fallback: String },
    Export { revs: Vec<(String, GitPin)> },
    Binary { pin: GitPin, digest: Option<Digest32>, exit_table: Option<Digest32> },
    Tool { ver: String, sum: Option<Sha256> } }  // None until built; admitted Binary needs both (518), a run its sum (526)
pub struct FoundationRow { pub id: String, pub repo: String, pub posture: Posture, pub closure: Option<ClosureId>,
    pub pin: Pin, pub crates: Vec<String> /* P-1: lock names or `name-*` */, pub features: Vec<String>,
    pub confined_to: Vec<String>, pub licence_text_header: String,
    pub licence_ruling: Option<String>, pub admitted: Option<Admission>, pub exit_condition: String }
pub struct Admission { pub artifact: String, pub gate: GateRecordId, // Consume: lock line; else bound proof
    pub probes: Vec<ClosureProbe> }  // P-11: at least one compiled probe per configuration used
pub enum ProbeConfig { Production, Test, Ingest, Worker }
pub struct ClosureProbe { pub closure: ClosureId, pub config: ProbeConfig, pub features: Digest32,
    pub build_s: u32, pub run_ms: u64, pub peak_rss_kib: u64, pub binary: Digest32 } // compiled and run
// FMT-STACK-1 [[foundation]], one (id, posture, closure) row; repeated ids share their pin group.
// §30.6 TOML enum spelling (every registry): a unit variant is its name ("Consume", "Main"); a data enum is a
// table with `kind` = variant name and the variant's fields as keys, a struct field a subtable named by the field
// ([foundation.pin] kind = "GitRev", [foundation.pin.pin], [foundation.pin.pin.retrieval] kind = "RemoteRef"),
// a tuple list an array of tables (Export: [[foundation.pin.revs]] name + [foundation.pin.revs.pin]); an absent
// Option is an absent key; GitObjectId is bare lowercase hex (40 = Sha1, 64 = Sha256); a Ratio is "num/den".
// CardBasis (FMT-CARDCONV-1) is one dotted string: "Dimensional", "Gravity.Basic", "Gravity.OvenDryVolume",
// "Gravity.AtMoisture.<num>/<den>", "Moisture.WetBasis" or "Moisture.DryBasis". Binary digest and exit_table
// are derive_key("FMT-STACK-1/binary") and derive_key("FMT-STACK-1/exit-table") of the raw bytes.
// FMT-DRIFT-1: docs/delivery/drift/<quarter>/<probe hex>.json, one P-8 record per file, never rewritten
pub struct DriftRecord { pub quarter: u16 /* k: at in [3(k-1),3k) months after the root commit's UTC date */,
    pub at: String /* RFC 3339 UTC */, pub probe: Digest32 /* derive_key("FMT-DRIFT-1/probe") of P-8 probe JSON */,
    pub moves: Vec<SiblingMove> }
pub struct SiblingMove { pub row: String, pub kind: MoveKind, pub from: String, pub to: String, pub anchor: String,
    pub decision: DriftDecision }
pub enum MoveKind { NewTag, RetargetedTag, RuntimeIdChanged, ToolchainChanged, LicenceChanged, LiftBlob, CardBlob,
    WorkerEdgeChanged, PinUnreachable }
pub enum DriftDecision { NoOp { reason: String }, RePin { rows: Vec<String>, gates: Vec<GateRecordId>, reason: String } }
```

### 30.9 Refusals

P5A 5xx sub-blocks (spine §S10, App. I): 515–529 §30–§31; 530–549 §32; 560–569 FA link (563); 570–579 MCP (P4
§29.9); 580–599 reserved. Non-agent fixes name `requires_input`: lead/owner (lock/allowlist), mirror role (FF-ORA,
`data exchange promote`).

| Code | Name | Fires when | Exit | Fix |
|---|---|---|---|---|
| FFOREST-REF-515 | SecondRuntimeId | any forestry closure resolves more than one asupersync package id, or, once the FF-AS-00 row is `admitted` (BD-077), main lacks its required exact id | 8 | review stack-lock and isolate incompatible dependencies |
| FFOREST-REF-516 | CxOutsideRuntime | an INV-CX-1 ban outside its exempt module (asupersync path, clock, spawn, RNG; fs, net or env in S0/K), a §7.4 or INV-CLAIM-3 capability path outside its named modules, or a confined crate's path outside its FMT-STACK-1 row's `confined_to` (FF-SQL-00, FF-NIX-00, FF-ED25519-00, FF-SCI-00 or FF-NX-00) | 8 | take `KernelCtl`; submit a `ReplicatePlan`; spawn from an FF-ORA runner; take bytes, not paths |
| FFOREST-REF-517 | FeatureGateInForestry | `#![feature]` in a forestry crate | 8 | remove it |
| FFOREST-REF-518 | DependencyRowIncomplete | suite (asupersync included), `nix` or Ed25519 crate dependency without its row's exact pin; git rev without a row; rider crate without a licence row; duplicate without a `deny.toml` skip | 8 | `=x.y.z`, or the missing row or skip, with its reason |
| FFOREST-REF-519 | LiftDrift | lifted file's blob id or golden differs from its `lifts.toml` row | 8 | re-lift at the pin, or record the change |
| FFOREST-REF-520 | SiblingTypeInFormat | persisted format names an asupersync, FrankenSim, fsqlite, fastmcp or FA type | 8 | define the type in an S0/K crate |
| FFOREST-REF-522 | ClosureCrossing | a main crate depends on an ingest, worker or mcp crate; a banned crate enters main outside FF-AS-00's set; a never-named path is named; a crossing is off INV-SUB-1 (FA crates: 563) | 8 | exchange an INV-SUB-1 artifact |
| FFOREST-REF-526 | OracleToolUnpinned | an Oracle tool's version or digest differs from its FF-ORA row | 6 | install the pinned tool, or amend the row by drift record |
| FFOREST-REF-527 | RegistryOutsideSubset | a registry uses TOML outside the §30.6 subset (inline table, multi-line string, date literal, inf/nan) | 8 | rewrite in the subset; names file, line and construct |
| FFOREST-REF-528 | RegistryCitationMissing | an H.1 registry row, generated catalogue counterpart, or literal owner-section path citation is missing (GATE-REG-01, §0.5) | 8 | add the missing row, regenerate, or cite the path in its owning section (names path and file/section) |
| FFOREST-REF-529 | PinUnretrievable | a git pin is abbreviated or tag-only, unreachable from a named ref on a fresh clone with no verified bundle, or its bundle's SHA-256 or tree id differs (P-10) | 8 | push the commit to a named ref, or archive a `git bundle` and record its digest (`requires_input`: owner or lead) |
| FFOREST-REF-563 | FaLinkRefused | a package `fa` or `fa-*`, or one from the FA repository, in any forestry `Cargo.lock` (P3C GATE-FA-02) | 8 | use `fforest-fa-bridge` |
| FFOREST-REF-570 | McpCliMismatch | the sidecar's pinned `fforest` binary or verb-registry digest differs from the CLI's | 6 | rebuild the sidecar at the CLI's pin |
| FFOREST-REF-571 | McpEnvelopeLost | FMT-ENV-1 parse failure, truncated stdout, envelope length mismatch or non-envelope bytes | 5; 9 after an `execute` verb | re-run a read verb; after `execute`, `fforest effect status <digest>` first (P4 §28) |

### 30.10 Verbs and what an agent sees

| Verb | Milestone, kind | Flags | Returns |
|---|---|---|---|
| `fforest substrate status` | M0, read | `--closure <id>`, `--json` | toolchain, asupersync ids, stack-lock rows and admission, licence rulings, days since last drift record |
| `fforest substrate drift` | M0, read | `--since <date>` | sibling moves since the last record, each with the rows it touches |
| `fforest substrate drift record` | M0, prepare | `--since <date>`, `--dry-run` | the FMT-DRIFT-1 record written, or the prior record for an exact duplicate |
| `fforest substrate lift list` / `verify` | M0, read | `--id L-03` | lift and analogue rows, origin pin, golden status |
| `fforest data exchange promote` | M0, admin (mirror role; `mcp.excluded`) | `<format-id> <digest>` | promoted path, or the refusal that left `exchange/` unchanged |
| `fforest data exchange withdraw` | M0, admin (mirror role; `mcp.excluded`) | `<format-id> <digest>` or `--source <source-id>`, each with `--cause <cause> --evidence <file>` | appends a FMT-DATATOMB-1 line (`cause` as given, `evidence_sha256` the file's SHA-256), then moves the entry to `withdrawn/<format-id>/<digest>/` with its receipts; `--source` first appends a Source line, then does this for each promoted entry whose closure holds the source, in (format id, digest) order; a tombstoned input refuses 275 |

`drift record` drafts `docs/delivery/STACK-AMEND-*.md` (human-reviewed merge). 516 suggests `KernelCtl`/
`run_replicates`. Agents never alter allowlists/lifts or name asupersync outside `fforest-runtime`. All §30–§32
verbs except mirror-only `data exchange promote` (direct agent call → 330; request via `next_actions`) run as the
agent; none is an effect.

### 30.11 Gates, bets and kills

| Gate | Check | Pass criterion | When |
|---|---|---|---|
| GATE-SUB-01 | graph, targets & caps per closure and configuration | main `=0.7.0` (1 id), others ≤1; 0 banned caps/features; exact P-7 skips; listed crossings (G-XCHG); rider rows; git rows P-10 retrievable; compiled P-11 probes; LabRuntime case | M0+, each candidate revision |
| GATE-SUB-02 | quarterly drift record | quarter `k` (`[3(k-1),3k)` mo) has dated record; `probe` digest re-derives; every `SiblingMove` decided; `RePin` cites SUB-01/LIFT-01/CARD-01a | quarterly |
| GATE-INT-FSQL-02 | fsqlite v0.5.1 vs pinned sqlite3 | In-scope declared columns (cells below) encoded with disjoint type-length tags, sorted with duplicates, hashed/counted: exact parity on TX, LA + 1 GPKG, ≤30 min wall time and 8 GiB peak reader RSS per state on the record's host (sqlite3 truncation/timeout → 553, fsqlite's = mismatch; unpinned → Pending) | M0 |
| GATE-INT-FSQL-01 | ingest joins main | crates.io fsqlite on `asupersync ^0.7` (or admitted git rev `≥ 2fd94f0f7`) with GATE-SUB-01 = 1 id | any time |

- **Arithmetic.** Deterministic. Planted CI negatives: fsqlite in main; `#![feature]` in growth; `asupersync::Cx`
  in market; unrowed rider crate; riderless release; unlisted `exchange/` format; unskipped duplicate;
  `SystemTime::now` in `ingest::sources`; `std::env::var` in `growth::families`; abbreviated or unreachable pin
  (529); test-only edge re-enabling a forbidden feature; metadata-only admission (518). P-7: P-8 goldens
  byte-equal ±fsci; 1/4-thread replay digests equal.
- **BET-B1-2.** One asupersync 0.7.0 id in main blocks no M0–M2 deliverable. Falsifier: a needed crate requires
  asupersync < 0.7 in process.
- **KILL-SUB-RUNTIME.** BET-B1-2 fires. Fallback: that crate moves behind a process boundary (Worker posture).
- **FSQL-02 scope and cells.** Every `sqlite_schema` table except `sqlite_*` and GPKG R-tree indexes
  (`rtree_<t>_<c>` and its `_node`, `_parent`, `_rowid` shadows). The BD-113 sqlite3 pin (version, digest, built-in
  `ieee754_to_blob` [U]; else 526) writes cells as `quote(x)`, REAL as `'F' || hex(ieee754_to_blob(x))` (exact
  IEEE-754 bits); fsqlite renders its values alike. FMT-FSQL02-1 frames each cell as a u8 tag from its
  storage class (1 NULL, 2 INTEGER, 3 REAL, 4 TEXT, 5 BLOB), a u64le byte length and the rendered bytes; a
  row is its cells in declared order; rows sort bytewise with duplicates; a table's hash is
  `derive_key("FMT-FSQL02-1")` over its sorted rows, beside its count (`fforest-ingest::sources`, BD-113;
  reused by BD-905). The budget applies per state database and per GeoPackage file; sqlite3 times out at
  2× budget (553, `Indeterminate`); over budget within 2× is `Fail` without the kill.
- **KILL-SUB-FSQL.** Parity mismatch or twice over budget → BD-905: the pinned sqlite3 exports in-scope tables as
  CSV in those cells, read through quarantine as `Transferred` rows (P00-C04 b); the Fail closes only on its pass
  (§36.1).
- **KILL-SUB-CLOSURES.** At M2, an unlisted crossing or median all-closure/main CI >2× over 20 same-revision
  candidate pairs. Fallback: fold resolved closures into main via `asupersync ^0.7` or admitted git-rev (never
  `[patch]`, C004), else add an artifact row; 522 enforces the crossing table until then. Missing pairs leave perf
  pending.

```rust
// FMT-FSQL02-1 (BD-113 in fforest-ingest::sources; BD-905 reuses it): GATE-INT-FSQL-02 cell framing. A cell is
// its tag byte, a u64le byte length and its rendered bytes; a row is its cells in declared order; rows sort
// bytewise with duplicates kept; a table's hash is derive_key("FMT-FSQL02-1") over its sorted rows, beside its count.
pub enum Fsql02Tag { Null = 1, Integer = 2, Real = 3, Text = 4, Blob = 5 } // FMT-FSQL02-1 u8 storage-class tag
```

### 30.12 OPEN and what it does not claim

| OPEN | Question | Owner | Deadline | Fail-closed default |
|---|---|---|---|---|
| OPEN-SUB-RIDER | How the rider (`LICENSE:12–62`) applies here, in particular the agent-operated gym | owner (`LICENSE:3` [U: same person]) | M0; not an exit gate | §30.7 default; `doctor` reports it open |
| OPEN-SUB-FK | Admit `franken-decision =0.7.0` for decision-contract evaluation | §26 owner | M2 | Pattern only |

No claim of asupersync 1.0 readiness (E105), exhaustive LabRuntime interleavings (E112), zero closure overhead, or
legal advice.

## 31. Crate atlas, layers and scope control

### 31.1 What it owns and decisions served

Owns crate/module unlocks, layers, contracts and lifts (lineage: mining plan `:6426/:6506` at `4cf651d639`).

### 31.2 Verdicts on method

App. A.2: B1 SCOPE-2/B5 lock gates → ADR-SCOPE-01/-02; rejected variants in §31.3.

### 31.3 Decisions

- **ADR-SCOPE-01 — Modules first, crates when earned; the atlas is spine §S9.** Why: a module written with its
  future boundary splits mechanically; an early crate stays open until its neighbours close (§31.1). A crate needs
  its milestone open and its first gate test (B1 SCOPE-2). *Rejected:* B1's 14 phase-A crates (splits boundaries
  before the loop stabilizes; X2 E-02); a crate per concept from day one (integrates before a loop exists).
- **ADR-SCOPE-02 — Milestone-locked crate and verb allowlists are the control; main ≤ 12 crates through M1; WIP
  alarm at > 8 active crates after M1 (absorbs retired P4 ADR-SURF-07).** Why: mining's constraint was closure, not
  typing speed (≈ 19.3k lines/day, X-B1-10), and surface sprawl preceded its open M0 (PM-1), so building only the
  active allowlist stops unplanned crates and unready verbs from being called, discovered or documented. The alarm
  does not block because M0 needs 11 crates (1 slot headroom for an authorized M1 split). *Rejected:* ≤ 8 open crates
  as a hard control (blocks M0's 11-crate atlas); hiding verbs above the milestone (hidden routes stay callable and
  drift); LOC ceilings (invite standing amendments instead of closing crates; ADR-SCOPE-03).
- **ADR-SCOPE-03 — LOC is reported, never a control.** Why: the owner wrote "I don't care at all about LoC budgets,
  they are dumb" (`franken_mining:docs/delivery/BUDGET-AMEND-017-fmine-cli.md:34` at `4cf651d639`); mining's 17
  amendments made ceilings standing allowances, the ceremony RULE 0.1 bans (E059, E061, E064). *Rejected:* LOC
  ceilings (B1 SCOPE-3; they meter typing speed, not closure, X-B1-10); per-crate LOC amendments (churn without
  an interface test).
- **ADR-SCOPE-04 — Every crate and boundary module has an xtask-checked contract.** Why: §0.4 criteria 2 and 7 make
  "usable from `robot-docs` and its contract alone" part of Implemented; an unchecked CONTRACT.md drifts from its
  codes and verbs. *Rejected:* free-form READMEs (no machine check); crate-level contracts only (boundary modules
  become crates).
- **ADR-SCOPE-05 — `xtask ci` makes every receipt; dsr runs it on each candidate revision; no GitHub Actions
  (LD6-9, OPEN-CI-1).** A candidate revision is a full commit id with a clean tree (a dirty-tree receipt gets 240). dsr
  runs `xtask ci` locally or on a registered build host from a fresh checkout of that commit; the NDJSON run receipt
  and its §36.1 records bind commit and tree ids, argv, toolchain, `Cargo.lock` SHA-256, xtask binary digest and
  host, and intake re-checks them (240); the receipt also records each closure's UTC start and end (KILL-SUB-CLOSURES timing, not identity fields). The default branch takes a revision only with a passing receipt for that
  exact commit. It lives on the agent-unwritable Git remote of §28.17, whose `pre-receive` hook runs
  `xtask ci verify-receipt <old> <new>` and refuses the update (240) unless each commit it adds to the
  first-parent chain carries a passing FMT-CIRECEIPT-1 receipt, from a host in `registries/hosts.toml`,
  for that commit and tree. The receipt is a git note under `refs/notes/fforest-ci`, pushed atomically with
  its commits, so it never enters the tree it certifies. No `.github/workflows` file is required or created; one without an OPEN-CI-1 amendment fails
  GATE-SCOPE-01 (523). *Why:* owner instruction, conveyed by the owner-supplied review (2026-11-28, A02); one
  host-neutral entry point keeps a receipt reproducible wherever it ran and leaves no second CI definition to
  drift. *Rejected:* GitHub Actions as the required runner (owner convention; queue outages block landing); dsr
  scripts duplicating checks (two definitions of one gate).
- **ADR-LIFT-01 — Lifts copy files from the FrankenSim origin, never mining's copies.** Why: one provenance chain
  per file (path, commit, blob id) lets GATE-LIFT-01 detect drift with `git show` alone; mining's copies carry its
  edits (B1 §6.1). *Rejected:* lifting mining's copies (carry downstream edits); fs-* crates as dependencies (they
  bring FrankenSim's nightly and unpinned asupersync into main; H-B1-B).
- **ADR-LIFT-02 — The fs-atmo lift is killed; canopy wind is downstream.** Why: `fs-atmo` caps z0 at `MAX_Z0_M =
  1.0` m (`frankensim/crates/fs-atmo/src/lib.rs:49`, enforced `:108–112`) and d at 1 m (`:118–123`), so a lift
  refuses every forest canopy (ADJ X2); `fforest-hazard` (M2, §21) writes the log law with d, z0 > 1 m.
  *Rejected:* lifting and raising the caps (an edited lift, INV-SCOPE-3); an upstream ask (fs-atmo is for flat
  sites).
- **ADR-LIFT-03 — fs-evidence colour algebra is an analogue.** Why: `fs-evidence/src/color.rs:19` imports four
  types from a 68 kB `lib.rs` whose `ValidityDomain` holds `fs_qty::QuantitySpec` (`lib.rs:472–475`), so a lift
  drags in fs-qty; `fforest-claim` owns persisted evidence classes (ADJ X2). *Rejected:* lifting it with
  fs-qty (semantic coupling); consuming it as a crate (the same FrankenSim graph in main; H-B1-B).

### 31.4 The atlas (spine §S9; ruled)

Enforced by `xtask check-allowlist` (ADR-SCOPE-02, GATE-SCOPE-01). The §31.6 boundary contracts enforce §31.5.

| Closure | Crate (M0–M1) | Modules → M2 split | Owns |
|---|---|---|---|
| main | `xtask` | — | allowlist, lifts, caps, registries, gate records |
| main | `fforest-core` | `ids,units,time,money,refusal,kernelctl,authz(→authz),lift,sha256,cas,canonical,registry,data_contract,assurance` | S0 DTOs, world/action/mandate & §33.4 contract types |
| main | `fforest-claim` | `claim,measurand,absence,uu,guards` | Claim, classes, A0–A4, UU, NL rules |
| main | `fforest-ledger` | `cas,ledger,witness,replay,forecast_registry` | ledger, CAS, segmentation, forecast registry |
| main | `fforest-runtime` | — | sole asupersync owner; regions, budgets, cancel |
| main | `fforest-landbase` | `manifest,coverage,terrain,network,amend` | sealed coordinate-free Landbase |
| main | `fforest-growth` | `state,families,inventory(→belief),regen,fit,cards(→cards)` | growth families, belief, card reader |
| main | `fforest-market` | `woodflow(→woodflow),value(→value),market,contracts,regime(slate/rows→schedule)` | woodflow, sales, market, regimes, LEV/DCF; `market` and `contracts` stay at M2 |
| main | `fforest-gym` | `gen,env,policy,baselines,wire,score,arena(→split)` | sealed worlds, env, policies, baselines, scores, arena |
| main | `fforest-verify` | `testpit,scores,monitors,gates,forecast` | KAs, oracles, exploits, scores, e-proc, gates |
| main | `fforest-cli` | `verbs(verbs.toml),envelope,robot_docs,forecast_settle` | binary `fforest` |
| main bin | `fforest-sealer` | bin of `fforest-gym` | separate-OS-user sealed worlds/seeds/secrets (INV-P1) |
| ingest | `fforest-geo` | `crs,vector,raster,cog,gpkg,shp,las` | CRS subset and formats |
| ingest | `fforest-ingest` | `mirror,sources,licence,confidentiality,quarantine,dialects,compile` | mirrors, tiers, quarantine → Landbase/corpora |
| ingest bin | `fforest-ingest` | bin of `fforest-ingest` | runs one data leaf or compile per call; prints one `IngestLeafResult` line (§33.7) |
| M2 unlock | `fforest-schedule`, `-belief`, `-mill`, `-hazard` (events, damage, contrast lane, survey/absence, insurance), `-obligations`, `-authz`, `-authd` (bin, separate OS user), `-effects`, `-field`, `-mcp` (own closure), `-cards`, `-woodflow`, `-value`, `-score` | | |
| M3 unlock | `fforest-carbon`, `fforest-bench-pnwbc` (spatial PNW/BC lane) | | |
| M4 unlock | `fforest-capital` (acquisition, disposition, HBU), `fforest-acctpack`, `fforest-fa-bridge` | | |
| worker | `fforest-fsim-worker` (own workspace, §30.5) | M2+ | kiln, char, stem-to-board studies → surfaces |
| experimental | `fforest-slice` (research binary; ADR-TRACK-01, BD-601) | M1+ | owner decision slice, workbench (§40.1) |

M0–M1 main uses 11/12 slots (OPEN-SCOPE-1) + sealer bin; ingest has two crates. Unlocks follow §40.4 gates and
each row's closure; roadmap wave counts vary with admitted modules.

### 31.5 Layers and dependency law (DESIGN)

| Layer | Crates or modules (M0–M1 and M2–M4 unlocks; `registries/layers.toml`) | May depend on |
|---|---|---|
| S0 core | `fforest-core` (incl. `ids`, `time`, `authz`, `lift`, `canonical`, `data_contract`) | std only |
| K0 epistemic/data | `fforest-claim`, `-landbase`, `-cards` (M2, from `growth::cards`), `-authz` (M2, verification only) | S0 and earlier K0 |
| K1 forest/hazard | `fforest-growth`, `-belief` (M2, from `growth::inventory`), `-hazard` (M2), `-obligations` (M2) | K0, S0 (growth → cards, belief → growth, hazard → `growth::state`) |
| K2 market/ops | `fforest-market::{market,contracts,regime}`, `-woodflow` (M2), `-mill` (M2), `-field` (M2), `-carbon` (M3) | K1, K0, S0, earlier K2 (`market < contracts < woodflow`: `woodflow` imports `fforest-market::{market,contracts}` and `contracts` imports `market`, never the reverse, so `contracts` names a woodflow fact only by S0 id; `regime` in K2; `market::basket` (§19.3 reachable baskets) follows `woodflow`, whose route reach it reads (owner amendment 2026-12-02); M2 `woodflow` never imports M4 `capital`) |
| K3 schedule | `fforest-schedule` (M2, from `market::regime::{slate,rows}`) | K2 (`regime`, `contracts`, `woodflow`), K1, K0, S0; never K4 (`value`) |
| K4 valuation/gym | `fforest-value` (M2, from `market::value`), `-capital` (M4), `-acctpack` (M4), `-bench-pnwbc` (M3), `-gym::{gen,env,policy,baselines,wire,score}`, `-verify::{scores,monitors,forecast}` | K3 (`schedule`), K2–K0, S0, earlier K4 (`regime < schedule < value < capital`, `woodflow < capital`; gym `wire < env < policy < gen < baselines < score`, each after `value`); never S1 |
| S1 state/runtime | `fforest-ledger`, `fforest-runtime`, `-effects` (M2), `-authd` (M2 bin, own OS user) | K0–K4, S0 |
| E orchestration | `fforest-gym::arena` (incl. `arena::seal`, re-exported as `fforest-gym::seal`, and `arena::probe`), `fforest-gym::fforest-sealer`, `fforest-score` (M2) | S1, K, S0 |
| E orchestration | `fforest-fa-bridge` (M4), replicate drivers, optional `fforest-simbridge` (M4) | S1, K, S0 |
| V ingest | `fforest-geo`, `fforest-ingest` (own closure) | asupersync-free K0–K1, S0 |
| U surface | `fforest-cli` (incl. `forecast_settle`, BD-432); `fforest-mcp` (own closure, via CLI) | E, S1, K, S0; no authority path (§28) |
| U research | `fforest-slice` (experimental workspace, §30.5; ADR-TRACK-01, BD-601; no `fforest` verbs) | E, S1, K, S0 through main public APIs, one way; no release closure depends on it |
| T verification | `xtask`, `fforest-verify::{testpit,gates}` (`t-layer` feature, default off) | everything |

Kernels sit below runtime (INV-CX-1) and never read the ledger directly; the E/U driver
`fforest-cli::forecast_settle` reads S1, projects §10.6 score inputs and calls K4 scorers.
`fforest-fsim-worker` has its own workspace (§30.5). Check Cargo targets and module paths (including aliases) against
`registries/layers.toml`; unknown or upward edges → 524. S0 §8.4 types feed K, S1 and U.
S0 WorldKind compares Replay anchors through `ids`; S1 builds anchors from committed heads.
S0 eligibility DTOs feed K0 verification, S1 effects/authd and the WP-19 intake projection, an S1 read guard over
CELL-EFFECT that calls K0 verification (§28.4).
S1/E projects the release fence into S0 input for K0 verification (§28.6).
K1 hazard consumes S0 draw keys and weights. K4 gym consumes K2 market wires at M1; fitted K1 hazard enters at M2.
The §33.7 M0 resolver takes S0 registry rows and refusal codes; the M2 authoring path applies §28.11.
T uses S0/S1 for gate intake (§36.1), §26/§28 evidence for Sim review (§28.16), and App. F.1 V wire receipts
for oracle validation. K reads scoped fixture bytes. Runtime wraps K3 solver caps (§16.3); T runs HiGHS.
T library code in `fforest-verify::{testpit,gates}` never depends on S1, because `fforest-ledger` depends on
`fforest-verify`'s K4 modules and Cargo forbids package cycles: it takes S0 types and P-8 record or CAS bytes from
its caller. A check that must link S1 is a `crates/fforest-verify/tests/*.rs` integration target with
`fforest-ledger` or `fforest-runtime` as a dev-dependency, which `xtask check-layers` classifies as T.
FS-2 consumes V wire bytes (§33.8) in K4 and K1.
`registries/layers.toml` (FMT-LAYER-1, BD-005) rows are typed below. The longest module prefix applies; unknown
paths and edges outside the table above refuse 524. `xtask check-layers` emits the resolved target graph
(FMT-LAYERGRAPH-1: P-8 JSON `targets` and `edges`, every Cargo target kind at default and all features).

```toml
# registries/layers.toml (FMT-LAYER-1, BD-005), §30.6 TOML; rows sorted by path, then by (from, to)
[[module]]
path = "fforest-market::regime"   # string: crate or crate::module path; aliases resolve to it
layer = "K2"                      # S0 | K0 | K1 | K2 | K3 | K4 | S1 | E | V | U | T, as in the table above
[[edge]]
from = "fforest-belief"           # string: importing module path
to = "fforest-growth"             # string: imported path; an order the table alone leaves open (same layer)
```

`xtask check-layers --graph <path>` (BD-005) writes P-8 canonical JSON whose digest is
`derive_key("FMT-LAYERGRAPH-1")` (B3D-WP-00-30). `targets` has one entry per Cargo target of every member of each
configured workspace, at `features` "default" and "all"; `kind` is lib, bin, test, bench, example or
custom-build. `edges` has one entry per resolved Cargo dependency or module import; `via` is cargo, use, path,
reexport or alias, and `verdict` is allowed or 524. Both arrays are sorted, edges by (from, to, via).
One entry of each array, in FMT-LAYERGRAPH-1:

```json
{"edges": [{"from": "…", "layer_from": "…", "layer_to": "…", "to": "…", "verdict": "allowed", "via": "cargo"}],
 "targets": [{"crate": "…", "features": "default", "kind": "lib", "target": "…"}]}
```

### 31.6 Contract requirements

BD-003 uses `docs/templates/CONTRACT.md` at each unlocked crate root and seven M0
`src/<boundary>/CONTRACT.md` paths (stubs included):

| Crate | Boundary directories |
|---|---|
| `fforest-core` | `authz` |
| `fforest-growth` | `inventory`, `cards` |
| `fforest-market` | `woodflow`, `value`, `regime` (one boundary for the `slate` and `rows` split) |
| `fforest-gym` | `arena` |

Use exactly these level-two Markdown headings in order: `Purpose, layer, closure and unlock`,
`Ownership and exclusions`, `Public types and formats`, `Invariants and guards`, `Refusals`, `No claims`,
`Stack, lifts and analogues`, `Verbs and gates`, `Split or retirement`. State version/determinism and exclusion
owners. On split move the contract with its boundary and update the atlas/allowlist. `xtask check-contracts`
refuses missing paths, missing/duplicate/reordered headings and dangling citations (FFOREST-REF-525/8).
GATE-CONTRACT-01 records clean, missing-heading and dangling-code runs; GATE-REG-01 checks coverage (528).

### 31.7 The lift registry

`registries/lifts.toml` (FMT-LIFT-1, BD-017) rows are typed below; ids are unique and match the tables. A
multi-file lift (L-02, L-04, L-07) has one `[[lift.file]]` per origin file. Directly verify target bytes after
the listed edits for GATE-LIFT-01 (519 on drift). The first patch writes the four-line header
`//! Provenance: frankensim <path> @ <commit>`, `//! Licence: LICENSE sha256 <hex>`, `//! Changes: registries/lifts.toml <id>`,
`//! Excluded: <ranges or none>` (E035); `xtask check-lifts` rebuilds it from the row.

```toml
# registries/lifts.toml (FMT-LIFT-1, BD-017), §30.6 TOML
[[lift]]
id = "L-04"                       # string: L-nn, unique
origin = "frankensim"             # string: FMT-STACK-1 repo name
rev = "f2cc89fb85…"               # string: full commit GitObjectId (§30.8, P-10), never abbreviated
target = "fforest-verify::monitors::eproc"  # string: crate::module path
golden = "…"                      # string: golden test id (the Golden column)
unlock = "M0"                     # string M0…M4: landing milestone (L-05 M1, L-07 M2, others M0)
[[lift.file]]
path = "crates/fs-eproc/src/lib.rs"  # string: repository-root origin path at rev
blob = "…"                        # string: full git blob GitObjectId of that file at rev
edits = ["…"]                     # [string]: SHA-256 hex of a unified diff at registries/lift_patches/<hex>.patch, applied in order, zero fuzz
excluded_ranges = ["506–842"]     # [string]: omitted origin line ranges, "a–b"
[[analogue]]
id = "A-01"                       # string: A-nn, unique
origin = "frankensim"             # string: FMT-STACK-1 repo name
pattern = "…"                     # string: origin item whose pattern is copied
target = "fforest-claim::claim"   # string: current crate::module path (a crate once moved); "none" if unbuilt
reason = "…"                      # string: why not a lift
unlock = "M0"                     # string M0…M4, or "none" while unbuilt: its target's CONTRACT.md cites it from then
```

| Id | Origin (FrankenSim `f2cc89fb85`) | Target | Closure facts | Golden |
|---|---|---|---|---|
| L-01 | `fs-blake3/src/lib.rs` (806 lines) without `pub mod identity` (`lib.rs:29`; 6,498 lines) | `lift::hash` | no dependencies | BLAKE3 vectors; 10⁴ random inputs equal origin |
| L-08 | as L-01, same pin and transform | `xtask::blake3` | no dependencies; the §36.1 standalone recorder's copy, so xtask imports no forestry crate (BD-007 lands it, BD-017 registers it) | as L-01 |
| L-02 | `fs-math/src/{det.rs, det/extended.rs, dd.rs, eft.rs, payne.rs}` (844 + 110 + 269 + 137 + 342 lines) | `lift::det` | `det.rs:24` `mod extended;`; `det.rs:159,178,203,443`, `extended.rs:32` call `crate::payne` (Payne–Hanek above `TRIG_DOMAIN` = 2²⁰); `extended.rs:3`, `payne.rs:17` use `crate::dd::Dd`; `dd.rs:15` uses `eft`; no dependencies | fixed-order sums equal on 10⁴ vectors; `sin`, `cos`, `tan` bit-equal on 10⁴ arguments, half above `TRIG_DOMAIN` |
| L-03 | `fs-rand/src/philox.rs` (171 lines, no top-level `use`) | `lift::philox` | stream keys are P2 §12's; `fs_rand::Stream`/`fs_rand::StreamKey` not lifted | 10⁴ draws × 16 keys bit-equal |
| L-04 | `fs-eproc/src/{lib.rs, bernoulli.rs, hardening.rs}` (842, 176, 381 lines) | `fforest-verify::monitors::eproc` | rewrite all three `fs_math::det` refs (`lib.rs:32`, `bernoulli.rs:17`, `hardening.rs:221`) to L-02; exclude `lib.rs:506–842` inline `#[cfg(test)]` (imports dev-deps `fs_rand`, `fs_obs`); keep `lib.rs:27–28` `#[cfg(feature = "conformal-hardening")] pub mod hardening;` byte for byte, with `fforest-verify` listing the Cargo feature `conformal-hardening = []` in `default` (a Cargo feature, not a P-5 `#![feature]`) | 10³ path outputs vs archived Oracle |
| L-05 | `fs-ivl/src/{expansion.rs, predicates.rs}` (309 + 1,047 non-blank) | `fforest-geo::vector::predicates` | `expansion.rs:27` uses only `fs_math::eft`; `predicates.rs:37` uses `crate::expansion` | origin's degenerate-orientation cases |
| L-06 | `fs-rand/src/qmc.rs` `:30–31` (`MAX_SOBOL_DIM = 10`), `:47–217` (`JOE_KUO`, `BITS`, `Sobol`, `owen_scramble`); not imports `:24–28`, CBC `:33–45`, lattice `:219–` | `lift::qmc` | Owen scrambling (`:199–216`) uses `Stream`, so draws from L-03 under forestry keys (recorded) | unscrambled points bit-equal, dims 1–10, 10⁴ points; origin's stratification tests |
| L-07 | `fs-voi/src/knowledge_gradient.rs` + `knowledge_gradient/tests.rs` (181 + 102 lines) | `fforest-growth::inventory::kg` (→ `fforest-belief`) | `:20` `use fs_math::det` (L-02) only | origin's tests; 10³ Gaussian menus equal. It is GATE-GROW-VOI-01's large-W limit check, not the §14.7 VOI engine |

L-06's consumer, `fforest-growth::families`, mixes realization members with Sobol/Owen points (P3A ADR-GROW-03);
until UA-FSIM-13 lands, at most 10 dimensions are quasi-random and the rest take keyed Philox draws (ADJ X7).

| Analogue | Pattern of | Target | Why not a lift |
|---|---|---|---|
| A-01 | `fs-evidence` `color`, `claim_class`, `useful_bound` (Verified / Validated(regime) / Estimated, E132) | `fforest-claim::claim` | fs-qty coupling (ADR-LIFT-03) |
| A-02 | `fs_atmo::FlatSiteLogLaw` | `fforest-hazard` canopy wind (M2) | z0, d capped at 1 m (ADR-LIFT-02) |
| A-03 | `fs-voi` EVPI and action policies | `fforest-growth::inventory` cruise targeting | `lib.rs:449` reaches fs-qty via fs-evidence |
| A-04 | `fs-robust` (CVaR) | `fforest-market::value` | reaches fs-qty (X-B1-6) |
| A-05 | `fs-assimilate` EnSRF | not built in phase A (OPEN-GROW-7: particle reweighting) | reaches fs-exec (X-B1-6) |

### 31.8 Types and invariants

```rust
pub type CrateName = String; pub type BinName = String; // Milestone & GateRecordId: §36.1
pub enum ArtifactKind { Product, Tooling, Worker, Research } // Tooling is exactly `xtask`; the rest `fforest-*`
pub struct MilestoneAllowlist {  // FMT-ALLOW-1: registries/allowlist.toml (DESIGN)
    pub milestone: Milestone, pub crates: BTreeMap<ClosureId, Vec<CrateName>>,
    pub kinds: BTreeMap<CrateName, ArtifactKind>,  // check-names and check-allowlist read this one registry
    pub bins: Vec<(CrateName, BinName)>,  // M0: xtask/xtask, fforest-cli/fforest, fforest-gym/fforest-sealer, fforest-ingest/fforest-ingest
    pub max_main_crates: Option<u16>,  // Some(12) for M0 and M1
    pub verb_milestone_ceiling: Milestone }  // rows above it build only BD-302's locked-name table (§31.9)
pub struct WipAlarm { pub after: Milestone, pub max_active: u16, pub window_days: u16 } // M1, 8, 14
```

`registries/allowlist.toml` (BD-004) encodes the §30.6 `[[allow]]` row above, with milestone and ceiling strings,
crates as a closure→string-array subtable keyed by `ClosureId` variant name (`Main`, `Ingest`, …), bins as pairs
of strings, and `[alarm]` with after string and u16 caps. The file holds one `[[allow]]` row per milestone M0–M4
and a top-level `active` milestone string naming the row enforced; each row also lists `boundaries` (the §31.6
boundary modules as `crate::module` strings; crate-root contracts follow from `crates`) and `registries` (§0.5).
A row after M0 carries `approval_path` and `approval_sha256` of the owner-ratified milestone-close ADR that
unlocks it, and a slot-12 crate an `[[allow.amendment]]` row (crate, approval_path, approval_sha256), as
FMT-DISTTGT-1 binds owner approvals (§30.7); a missing row, file or digest refuses 523.
An active crate is on the active row, outside `experimental`, absent from the top-level `implemented` string
array (crates the lead records as §0.4 Implemented at a milestone exit) and touched under its crate directory
by a commit in the 14 days before the checked commit's committer time; count once at each
check. At M2+ count >8 warns (exit 0). Slot 12 needs a signed allowlist amendment through M1; a 13th crate always
refuses 523. Names come from `kinds` (review A02): Product, Worker and Research packages are `fforest-*`; Tooling
is exactly package and bin `xtask` (`publish = false`, a dependency of nothing), so the orchestration binary needs
no unstated exemption. Bins: M0 `xtask`, `fforest`, `fforest-sealer`, `fforest-ingest` (ingest; §33.7 data leaves);
M1 `fforest-slice` (experimental; research binary, ADR-TRACK-01); M2 `fforest-authd`, `fforest-mcp` (mcp)
and `fforest-fsim-worker` (worker-fsim). `fforestd` stays reserved until an amendment admits it. An unlisted
package or bin, or a wrong kind for its closure, refuses 523; the `experimental` closure holds only Research.

- **INV-SCOPE-1.** No workspace member, crate directory, bin target or verb handler exists outside the active
  allowlist; a later verb exists only as a name in BD-302's locked-name table (§31.9).
- **INV-SCOPE-2.** A boundary module imports only from lower layers and its own submodules; siblings use its API.
- **INV-SCOPE-3.** A lifted file is never edited in place; a change is a new row or an analogue.

### 31.9 Refusals, verbs and what an agent sees

| Code | Name | Fires when | Exit | Fix |
|---|---|---|---|---|
| FFOREST-REF-523 | NotOnAllowlist | build time: a later milestone's member, crate directory or bin target, or a `verbs.toml` row above `verb_milestone_ceiling` built into dispatch, discovery or robot-docs; BD-302 builds such rows only into a names-only locked-name table (run time: a locked name is P4 322, any other unknown verb P4 110) | 8 | wait for the unlock, or draft an allowlist amendment (`requires_input`: owner) |
| FFOREST-REF-524 | LayerBackEdge | a module imports from a layer above it | 8 | move the type down, or invert through a trait |
| FFOREST-REF-525 | ContractIncomplete | a contract lacks a heading or cites an unknown code, lift or verb | 8 | the missing heading or row is named |

`fforest substrate scope status [--json]` (M0, read) reports milestone, allowlists, active crates vs alarm, LOC
(reported only) and next unlock/gates. `fforest substrate crate contract <crate> [--section refusals]` (M0, read)
returns the parsed contract linked to verbs/gates. Agents may draft allowlist amendments for owner ratification,
never add a later milestone's crate or verb. FMT-VERBPLACE-1 (BD-004; written by BD-301's `xtask gen verbs` and
committed as `fforest-cli/src/verbs/placement.toml`) is §30.6 TOML: one `[[verb]]` per `verbs.toml` row, sorted
by `name`, with `name`, `milestone` and `built`, which is `["dispatch", "discovery", "robot-docs"]` at or below
`verb_milestone_ceiling` and `["locked-name"]` above it. Dispatch, help, robot-docs, MCP and the locked-name
table are generated only from it. `xtask check-allowlist` refuses 523 for a missing, extra or stale row or any
other `built` set; the file is required once `fforest-cli/src/verbs/` exists. A row at the ceiling with no
handler adapter (`xtask check-verbs`) is `["locked-name"]` (322); below the ceiling that set refuses 523.

```toml
# fforest-cli/src/verbs/placement.toml (FMT-VERBPLACE-1, BD-004; written by BD-301's xtask gen verbs), §30.6 TOML
[[verb]]                                         # one per registries/verbs.toml row, sorted by name
name = "…"                                       # string: the verbs.toml row name
milestone = "M0"                                 # string: that row's milestone
built = ["dispatch", "discovery", "robot-docs"]  # at or below verb_milestone_ceiling; ["locked-name"] above
```

### 31.10 Gates, bets and kills

Run GATE-SCOPE-01, GATE-LAYER-01 and GATE-CONTRACT-01 from M0 on each candidate revision (ADR-SCOPE-05).
`xtask ci` runs, in order: `check-allowlist`, `check-layers`, `check-contracts`; then each other registered
check in ascending order of the bead that registers it (WP-00: `check-names`, `check-refusals`,
`check-registries`, `check-close-reasons`, `check-stack`, `check-runtime-ids`, `check-pins`, `check-features`,
`check-caps`, `check-deny`, `check-licences`, `check-crossings`, `check-formats`, `check-lifts`,
`check-verbs --static`, `check-artifacts`; a later bead's check takes its bead's place); then `cargo test
--locked` in each configured workspace (main, ingest, then later closures); then `xtask planted`. Every step
runs, and the run exits with the first failing step's exit. Its FMT-CIRECEIPT-1 receipt is NDJSON: a header
line with the ADR-SCOPE-05 bound fields, one line per step (step, argv, exit, refusal code or null, stdout and
stderr SHA-256) and a closing line (exit, failing steps, each closure's UTC start and end). Plant an
unlisted bin and a `.github/workflows` file (523); `xtask` passes as Tooling. Require no §31.8 unlock violation,
§31.5 back-edge or §31.6 contract defect. Plant early carbon, authd and an M3 verb handler (M0), unauthorized slot 12
and any slot 13 (M1), and runtime import in growth. GATE-LIFT-01 requires §31.7 pin and golden parity at
unlock (L-05 M1, L-07 M2, others M0) and each re-pin; a changed lift byte fails.
- **BET-B1-4.** The lifted closure is bit-identical to its origin (for L-06, the unscrambled points). Falsifier: a
  golden mismatch at the pin. Fallback: that row becomes an analogue with its own known answers.

`registries/hosts.toml` (owner-set rows) and the FMT-CIRECEIPT-1 receipt lines (B3D-WP-00-22, B3D-WP-00-37):

```toml
# registries/hosts.toml (owner-set; read by `xtask gate record`, BD-007, and `xtask ci`, BD-021), §30.6 TOML
[[host]]
id = "…"          # string: the HostId that `FFOREST_HOST` names (B3D-WP-00-12, B3D-WP-00-22)
kind = "build"    # local | build
os = "…"          # std::env::consts::OS, e.g. "linux", "macos"; a mismatch refuses 240 (B3D-WP-00-12)
arch = "…"        # std::env::consts::ARCH, e.g. "x86_64", "aarch64"; a mismatch refuses 240
```

```rust
// FMT-CIRECEIPT-1 (BD-021): `xtask ci` NDJSON run receipt, a git note under refs/notes/fforest-ci. Line 1 is
// the header, then one step line per step in the order above, then the closing line. Types follow
// GateMeasurementRecord (§36.1); a closure's start and end are RFC 3339 UTC to the second with `Z`.
pub struct CiReceiptHeader { pub commit: GitObjectId, pub tree: GitObjectId, pub argv: Vec<String>, // FMT-CIRECEIPT-1
    pub toolchain: String, pub cargo_lock_sha256: Sha256, pub xtask_sha256: Sha256, pub host: HostId }
pub struct CiReceiptStep { pub step: String, pub argv: Vec<String>, pub exit: i32, // FMT-CIRECEIPT-1 step line
    pub refusal: Option<RefusalCode>, pub stdout_sha256: Sha256, pub stderr_sha256: Sha256 }
pub struct CiReceiptClose { pub exit: i32, pub failing: Vec<String>, // FMT-CIRECEIPT-1 closing line
    pub closures: Vec<CiClosureTiming> } // exit: the first failing step's exit; failing: step names in order
pub struct CiClosureTiming { pub closure: ClosureId, pub start: String, pub end: String } // timing, not identity
```

### 31.11 OPEN and what it does not claim

| OPEN | Question | Owner | Deadline | Fail-closed default |
|---|---|---|---|---|
| OPEN-SCOPE-1 | Use of the twelfth main slot through M1 (candidate: an early `fforest-gym::arena` split) | lead; owner ratifies | M1 | unused |
| OPEN-CI-1 | Does the owner amend ADR-SCOPE-05 (dsr runs `xtask ci`; no GitHub Actions workflow)? | owner | M0 | ADR-SCOPE-05 as written |

## 32. FrankenSim and matdb expansion program

### 32.1 What it owns and decisions served

Owns FrankenSim matdb upstreaming, card reading, worker surfaces and direct-link graduation (E002), serving wood
physics: weight-scaled sales/biomass (basic SG, FS-1), carbon (§22), windthrow (green MOE/MOR, §21), kilns (§18) and
fire contrasts (§21).

| Base fact (FACT) | Anchor |
|---|---|
| 35 clear-wood species packs (33 FPL-GTR-282, 2 GTR-190); all carry bending MOE and SG | E154, E155 |
| 8 of 33 GTR-282 packs carry `bending_mor` (6 have all 6 Table 5-3a strength rows; `fir-subalpine` 5, `pine-slash` 4); GTR-190 packs spell MOE/MOR `bending_modulus_of_elasticity`/`modulus_of_rupture`; all MOR rows valid at 12% MC | `f2cc89fb85:data/matdb/seed-v1`; `r4_p5_checks.py` |
| `fs_material::WoodMoistureLaw::from_card` reads MOE at 12%, green bending modulus, Mp, `volumetric_shrinkage_green_to_ovendry`, `fiber_saturation_moisture_content` | `fs-material/src/wood_moisture.rs:151–176` |
| The Hailwood–Horrobin EMC (Eq. 4-5) landed as pack `wood-emc-hailwood-horrobin-fpl-gtr282` (13 coefficients; 271.95–405.35 K, RH 0.05–0.95; `d7cae69f9c`, 2026-10-23), read by `equilibrium_moisture_content` | `wood_moisture.rs:6–8,57–110` |
| Loblolly, coast Douglas-fir and western hemlock lack green MOE and M_p at this pin; loblolly's 12% MOE, shrinkage and FSP remain available | `data/matdb/seed-v1/*/properties.tsv`; Eq. 5-3 completeness by §32.10 |
| No shortleaf pine, red alder or Pacific silver fir pack; no soil, fuel, allometry, biomass, bark or char-rate bundle | `ls data/matdb/seed-v1`; E162, E164 |
| `matdb.pack` is frozen at schema 8; a bump needs a migration test and same-commit policy record | `schema-policy.json:433–439`; `fs-matdb/src/pack.rs:34` |
| Until Component v1 (v0 today) the menu is compile repairs, Components, adapters, kernel slices, card data, oracle tests for existing leaf laws; uncompiled source goes as `git format-patch` marked UNCOMPILED | `frankensim/AGENTS.md:262–265,283–293`; `fs-ports/CONTRACT.md:102` |
| fs-porous is a 1D multiphase solver with kitchen species and ports; van Genuchten is only its capillary closure | `fs-porous/CONTRACT.md:54,64,71` |

### 32.2 Verdicts on method

App. A.2 (`H-B1-G/H`, B1 P4, X2): `H-B1-H` → ADR-FSIM-01; rest in §32.3.

### 32.3 Decisions

- **ADR-FSIM-01 — Upstream only physical-property card data plus oracle tests, through FrankenSim's landing
  lane.** Why: both are on its menu (§32.1), and its Rule 2 (behaviour is computed, never put in) keeps
  correlations and recipes out; SG, MOE, Mp and shrinkage are measurements any law can reuse (H-B1-H).
  *Rejected:* every forestry card upstream, allometry, growth and kiln schedules included (Rule 2 keeps fitted
  correlations and recipes out; H-B1-G); mining's data
  commit `197a837fca` as template (predates the 2026-11-09 rules, E178).
- **ADR-FSIM-02 — Forestry data-consumes seed-v1 bundles at a pinned commit.** Why: read at the pin, each value
  has one source, so an upstream correction arrives by a pin bump GATE-CARD-01a checks offline, never a hand edit;
  the gate is split so M0 never waits on the M2 worker. *Rejected:* hand-copied values (two sources); one card
  gate coupling M0 data checks to the worker (ADJ X2); linking fs-matdb (FrankenSim's graph in main; H-B1-B).
- **ADR-FSIM-03 — Biological, economic, recipe cards are downstream (`fforest-growth::cards` → `fforest-cards`
  M2).** Why: pack v8 is frozen; allometry and growth are fitted correlations (D6, E133) and kiln schedules
  recipes, which no FrankenSim law reads; format identity (§32.5) retires a card that later lands by a pin bump.
  *Rejected:* upstream placement (violates FrankenSim Rule 2 and adds unconsumed schemas; H-B1-G); a forestry-only
  format (two readers drift).
- **ADR-FSIM-04 — Soil van Genuchten and wildland fuels are downstream.** Why: no upstream law consumes them
  (fs-porous uses van Genuchten only as a capillary closure; there is no fire-spread law); they graduate when
  FrankenSim owns one. *Rejected:* upstreaming soil cards now (lands data with no upstream physics consumer or
  oracle test; B1 P4, ADJ X2).
- **ADR-FSIM-05 — Worker studies emit reduced surfaces, each a Claim at most Estimated.** Why: reduced fidelity is
  its own lane (D7, E134), Validated needs an external `fs-vvreg` corpus (L4, E135) no wood capability has, and a
  pinned, hashed surface behind a golden-tested reader keeps FrankenSim out of the gym loop. *Rejected:* a
  FrankenSim `--json` CLI (R3 §11.4; none verified); the worker in a gym step (it would put FrankenSim back in the
  gym loop; INV-WORKER-1).
- **ADR-FSIM-06 — No direct FrankenSim consumption in M0–M3 (H-B1-B KILL); graduation only through
  GATE-FSIM-01.** Why: FrankenSim is Component v0, builds path-only on another nightly with an unpinned asupersync
  (§30.1) and has no capability above L2 (10 L1, 17 L2; E136); direct use brings all three into main. *Rejected:*
  a FrankenSim domain (the same three in main; H-B1-B); robotics' path airlock before GATE-FSIM-01 (a path
  dependency still compiles the unpinned graph; P00-OBS-3).

### 32.4 The placement table

Upstream packs are numbered by program priority; P4 (soil) is retired to downstream.

| Pack | Content | Upstream consumer | Placement | Needed |
|---|---|---|---|---|
| **P1** | `specific_gravity_basic` (green volume, ovendry mass), page-cited; FS-1 pines first | none (queryable) | upstream, no schema change (UA-FSIM-1) | M1 |
| **P2** | carbon mass fraction of dry wood; bark SG, volume fraction, carbon fraction | none (queryable) | upstream (UA-FSIM-2) | M1 |
| **P3a** | green bending MOE and Mp for loblolly, coast Douglas-fir, western hemlock | `fs_material::WoodMoistureLaw` | upstream (UA-FSIM-3) | M1 |
| **P3b** | cited green and 12% strength completion; enumerate `(species, property, moisture)` missing from the pinned ledger before estimating work | strength laws [U] | upstream (UA-FSIM-4) | M2 |
| **P3c** | new packs: shortleaf pine, red alder, Pacific silver fir | as P3a/P3b | upstream (UA-FSIM-5) | M1–M2 |
| **P5a** | wood-board description; fs-porous sorption closure over the Eq. 4-5 card; analytical-diffusion oracle | fs-porous | upstream (UA-FSIM-6); schedules are not matdb | M2 |
| **P5b** | wood virgin-to-char card on the fs-thermal pyrolysis slab; HHV; char-rate oracle | fs-thermal slab | upstream (UA-FSIM-7) | M3 |
| down | allometry, taper, site index, growth, mortality, regeneration, bark thickness, log rules, prices, costs, mill recovery, kiln schedules, pulp fibre, fuel strata and treatment transitions (FS-17), soil water (van Genuchten), bulk density/compaction, nutrient pools, litter/CWD (FS-16) | — | `cards` corpus | as needed |
| refused | standards tables (NDS, AWPA, APA, TAPPI) pending OPEN-CARD-STD; spatial observations in any card | — | excluded; spatial data is Landbase and Claims (§9, §13) | — |

Loblolly's pinned SG is 0.51 at 12% MC (`properties.tsv:35`). The FPL Handbook basic-SG candidate 0.47 needs
its table edition and page bound before use; substituting 0.51 for 0.47 would overstate results by 8.51%
(DERIVATION, `r4_p5_checks.py`). SG basis is a type (§8), so a P1 twin needs its own cited value.

### 32.5 The Data posture and the downstream corpus

- **Pin.** `xtask cards sync --pin <rev>` reads bundles with `git show <rev>:<path>` and writes FMT-CARDPIN-1 (path,
  blob id, BLAKE3, rows used; P-8 JSON v1 `cardpin.json`, BLAKE3 context `FMT-CARDPIN-1`) in the never-edited
  cache `corpus/fsim-seed-v1/<rev>/`. GATE-CARD-01a checks BLAKE3
  offline on every candidate revision; blob ids are re-derived at sync and in each drift record (P-6). INV-CARD-1
  governs unlanded packs.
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

  IDs: nonempty ASCII `[A-Za-z0-9_.-]`, ≤128 B. Scalars: finite signed decimal; refuse −0, underflow, NaN/±∞.
  Units: `1`, `%` (×0.01), `kPa/MPa/GPa` (×10³/10⁶/10⁹ Pa), `kJ/m3` (×10³ J/m³), `kg/m3`≡`kg/m^3`,
  `K, K-1, K-2, N, W/m/K, J/kg/K`. Property/axis → P2 §8.4 `QuantityKind` and SI unit across all 35 species + EMC
  packs (57 properties, 8 axes; verified `r4_p5_checks.py`): Stress (`Pa`: `modulus_of_elasticity_bending*`,
  `bending_modulus_of_elasticity`, `young_modulus*`, `moisture_law_green_bending_modulus`, `bending_mor`,
  `modulus_of_rupture`, `compression_*`, `shear_parallel_*`, `tension_perpendicular_maximum`); Density (`kg/m³`:
  `density`); Force (`N`: `side_hardness*`); EnergyDensity (`J/m³`: `work_to_maximum_load`); SpecificHeat
  (`J/kg/K`: `specific_heat_capacity`); ThermalConductivity (`W/m/K`: `thermal_conductivity_transverse`);
  Temperature (`K`: axes `temperature`, `T`); InvTemp/InvTemp2 (`K-1`/`K-2`:
  `wood_emc_hailwood_horrobin_*_per_celsius`, `*_per_celsius_squared`); Dimensionless (`1` or `%`:
  `specific_gravity*`, `*_over_el`, `nu_*`, `poisson_ratio*`, `*_shrinkage_green_to_ovendry`, `moisture_content`,
  `fiber_saturation_moisture_content`, `moisture_law_intersection_moisture_content`, `relative_humidity`,
  `wood_emc_hailwood_horrobin_*_constant`, `wood_emc_hailwood_horrobin_numerator`, flags `clear_specimen`,
  `engineering_reference_model`, `source_*_known`). Enforce unique IDs, valid refs, ≤1 validity/claim/axis, 1
  explicit uncertainty/claim (`half_width` ≥0 in value dim without affine offset; relative & confidence in `(0,1)`
  unit `1`), ordered inclusive bounds, ≥2 increasing knots, and caps (1 MiB manifest/line, 64 MiB source, 256 MiB
  bundle, 256 sources, 200k rows, 10⁶ knots); violations → 539 `(pack, path, line, field)`. Lowercase-`_` keys
  before dispatch; refuse exact spatial keys (`lat`, `lon`, `latitude`, `longitude`, `easting`, `northing`,
  `x_coord`, `y_coord`, `crs`, `epsg`, `srid`, `wkt`, `geom`, `geometry`, `plt_cn`, `plot_id`, `map_unit_id`,
  `mukey`, `parcel_id`, `stand_id`, `fips`, `county_fips`) with 538. Citations stay untrusted. Lineage:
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
  moisture axis uses a cited FMT-CARDCONV-1 row of `registries/card_conventions.toml` (`CardConvention`,
  §32.10), else 531 at law use. The Sitka dry-basis row (`spruce-sitka-fpl-gtr282/manifest.tsv:10`) is the
  first law fixture; it does not certify every pack's law domain.
- **Downstream corpus.** Physical twins use the same reader. Biological/economic cards own their schemas at
  the consuming model, cap at Estimated until a regime holdout, and preserve citation and twin identity.
  No `constitutive-v1` compiler is required by BD-449. Each soil, site-capital or fuel card names the decision it
  changes (FS-16/FS-17; science in §13–§16, §21); WS-CHAR feeds prescribed-burn stem injury (§21.5, BD-691 →
  BD-643), and a soil worker study waits for a FrankenSim soil-water law (OPEN-FSIM-CARDDATA).

### 32.6 Schema asks S-1…S-5

| Ask | What (upstream cost) | FACT basis | Convention now (fail-closed) |
|---|---|---|---|
| S-1 (UA-FSIM-8) | wood packs declare a `moisture-dry-mass` axis; a "green" (above FSP) validity convention | the grammar maps it (`matdb_pack.rs:1457–1466`), `fs_material::ResolvedWoodMoisture::from_card` accepts it (`wood_moisture.rs:281–293`); no seed-v1 file uses it (Sitka: `dimensional`) | forestry packs declare it; untagged axes refused |
| S-2 (UA-FSIM-9) | SG-basis naming convention in a guide | precedent `specific_gravity_green_basis` (GTR-190, E157) | `specific_gravity_basic`, `specific_gravity_ovendry_volume_at_12pct` |
| S-3 (UA-FSIM-10) | population variability apart from measurement uncertainty (pack v8 → v9) | `fs_matdb::UncertaintyModel` (`fs_matdb::UncertaintyModel::Unstated`, `fs_matdb::UncertaintyModel::HalfWidth`, `fs_matdb::UncertaintyModel::RelativeHalfWidth`, `fs-matdb/src/lib.rs:946–963`) | separate `*_cv` / `*_sd` claims; a CV is never an error bar |
| S-4 (UA-FSIM-11) | categorical claims (durability class, grade, fuel model) | no categorical value kind (X-B1-12) | integer selector axis plus code table (R3 §6.4) |
| S-5 | spatial observations (not asked: refused by design) | — | Landbase supports (§9, §13) |

### 32.7 The landing lane

Draft packs ship `manifest.tsv`, `properties.tsv`, page-cited `FORESTRY_*.md` and `xtask/tests/forestry_*.rs`
(query-only for P1/P2) as an `UNCOMPILED` `git format-patch`; owner handoff starts the 12-week clock. Keep the
labelled twin until landed and qualified by GATE-CARD-01a.

### 32.8 Worker studies and reduced surfaces

The worker (`fforest-fsim-worker`, M2) is a batch binary built against the FF-SIM-00 exports (§30.5); it runs
studies offline, and the gym and mill model call only surfaces (INV-WORKER-1).

| Study | Carrier | Registered outputs (`name: MeasUnit`) | Registered axes (`name: AxisKind, MeasUnit`) | Use |
|---|---|---|---|---|
| `WS-KILN` | `fs-porous` + P5a board, EMC adapter | `dry_time_h: h`, `final_mc_sd: 1`, `energy_kj_per_m3: kJ/m3`, `stress_margin: 1` (check below 0) | `species: Categorical (1)`, `schedule: Categorical (1)`, `thickness_mm: Continuous (mm)`, `mc_init: Continuous (1)` | §18, M2 |
| `WS-CHAR` | `fs-thermal` pyrolysis slab + P5b | `char_depth_mm: mm`, `bark_insul_k: K` | `species: Categorical (1)`, `heat_flux: Continuous (kW/m2)`, `duration_s: Continuous (s)`, `bark_mm: Continuous (mm)` | §21 contrasts, M3 |
| `WS-STEM` | `fs-rep-sdf`, `fs-geocon` [U: 256³ cap] | `geom_recovery_ft3: ft3`, `nominal_bdft: bdft` | `log_class: Categorical (1)`, `pattern: Categorical (1)`, `sed_mm: Continuous (mm)`, `sweep_mm: Continuous (mm)` | §17/§18, M3 |

- **Budget (DERIVATION, inputs ASSUMED, B1 T-C3).** WS-KILN: 3 species × 4 thicknesses × 5 schedules × 5 MC bins =
  300 grid runs plus 30 held-out cell-centre runs per pin; at 10 s per run, 3,300 s ≈ 55 min once per pin.
- Bucking and empirical kiln response live in §17–§18. WS-KILN declares its EMC adapter or GAB (535 when missing).
  Surface admission also requires §18’s independent fit limits; OPEN-MILL-2 default is empirical.
- **Conditioning (FS-15).** A study binds every omitted causal condition in `fixed` (WS-KILN: airflow, load
  geometry, orientation, heartwood/sapwood, initial temperature); a query with another value refuses 533 naming it.
  Registered regime boundaries (FSP on `mc_init`) are knots. Flags and categories are never surface outputs: a
  `Margin` is interpolated and its rule classifies. Knots refine where the §18 schedule choice changes between
  neighbours.

FMT-SURF-1 (DESIGN) is staged by the worker to `staging/` (§30.5) and read in main (foreign pin → FFOREST-REF-534):

```rust
pub struct InputRecord { pub kind: InputKind, pub id: String, pub digest: Digest32 }
pub enum InputKind { Card, Schedule, CardPin }
pub enum AxisKind { Continuous, Categorical }
pub struct SurfaceAxis { pub name: String, pub unit: MeasUnit, pub kind: AxisKind,
    pub knots: Vec<f64>, pub valid: (f64, f64) }
pub struct SurfaceFit { pub held_out: u32, pub max_abs: f64, pub rms: f64, // empirical held-out maximum, no bound
    pub validation: Option<Digest32> } // simulator-vs-measurement record; None = surrogate error only
pub enum OutputKind { Continuous, Margin { rule: String } } // FS-15: rule maps margin to class
pub struct FixedCondition { pub name: String, pub unit: MeasUnit, pub value: f64 } // categorical as code
pub struct SurfaceHeader { pub version: u16, pub study: String, pub output: (String, MeasUnit, OutputKind),
    pub fixed: Vec<FixedCondition>,
    pub fsim_rev: String, pub worker_digest: Digest32, pub toolchain: String, pub inputs: Vec<InputRecord>,
    pub axes: Vec<SurfaceAxis>, pub color: Color /* Estimated only */, pub class: EvidenceClass, pub fit: SurfaceFit }
pub struct SurfaceArtifact { pub header: SurfaceHeader, pub values: Vec<f64>, pub digest: Digest32 }
```

One output/artifact. Payload: `u16le(1) || u32le(hdr_len) || P-8 header JSON || row-major f64le` (last axis fastest;
explicit ADR-LEDGER-03 exception, §30.6 P-8; no padding/trailing bytes). Digest: BLAKE3 derive-key `FMT-SURF-1` over
payload; stage FMT-CAS-1 under CAS root. Validate pre-alloc: lengths match object size & checked knot product,
unique axes/inputs, 1–4 axes, finite P-8 scalars, increasing knots (≥2 continuous, ≥1 categorical), int codes,
ordered nonempty ranges, `held_out > 0`, `color == Color::Estimated` (INV-WORKER-1), `class` ≤ §7 ceiling, finite
nonnegative errors (`rms ≤ max_abs + 1 ulp`), exact study-table units. Malformed/bad digest → 218; foreign pin → 534.

Exact knots on categorical axes (unknown → 533 with valid codes, no projection). Continuous axes intersect inclusive
validity and knot extrema (out-of-range → 533 with clamped diagnostic point, never a value). Interior eval uses
enclosing adjacent knots, fixed axis order, multilinear weights; exact knots use endpoint. Missing/extra axes → 533.
Each finite Claim reports `fit.max_abs` as an observed maximum, with discrepancy from `fit.validation` and input
uncertainty kept apart; `rms = sqrt(mean(e²))` (`e` = interpolant − simulator). KAT `surface_2x2`:
`[0,2,4,6]` on `[0,1]²` → 3 at `(½,½)`; `(-1,½)` refuses with `(0,½)`; mutate count/NaN/order/class/hash → 218; pin →
534. Wire structs & codec live in S0 `fforest-core::data_contract`; caller checks provenance; promotion binds inner
digest under CAS root.

### 32.9 Graduation path

GATE-FSIM-01 is necessary for an optional M4 `fforest-simbridge`: signed scope amendment (523), isolated feature
group, and no sibling types in persisted artifacts (P-4).

### 32.10 Types and invariants (DESIGN)

```rust
// CardPin and CardPinFile: S0 `fforest-core::assurance` (BD-449, B3D-LEAD-21a); `xtask cards sync` keeps its
// std-only writer (B3D-WP-00-10), and BD-449's golden decodes its bytes unchanged.
pub struct CardPin { pub fsim_rev: String, pub files: Vec<CardPinFile> } // FMT-CARDPIN-1
pub struct CardPinFile { pub path: String, pub git_blob_hex: String, pub digest: Digest32, pub rows: Vec<u32> }
pub enum CardSource { Upstream { path: String, rev: String, line: u32 },
    Downstream { card: String, twin_of: Option<String> } }
pub enum CardBasis { Dimensional, Gravity(SgBasis), Moisture(MoistureBasis) }
pub struct MaterialQty { pub si: f64, pub unit: MeasUnit } // P2 §8.4 measurement unit
pub enum CardValue { Scalar(MaterialQty), Curve { axis: String, points: Vec<(MaterialQty,MaterialQty)>,
    linear: bool } }
pub enum CardUncertainty { Unstated, Absolute { half_width: MaterialQty, confidence: f64 },
    Relative { half_fraction: f64, confidence: f64 } } // symmetric half-widths matching fs_matdb
pub struct CardClaim { pub property: String, pub value: CardValue, pub basis: CardBasis,
    pub validity: ValidityBox /* P2 §8.4; card axis bases in axis_bases */, pub axis_bases: BTreeMap<String, CardBasis>,
    pub uncertainty: CardUncertainty, pub class: EvidenceClass, pub source: CardSource }
pub enum WoodEquation { Eq4_5, Eq4_9, Eq5_3 }
pub struct LawCompleteness { pub equation: WoodEquation, pub species: SpeciesId,
    pub present: Vec<String>, pub missing: Vec<String> }
pub struct CardConvention { pub pack: String, pub axis: String, pub basis: CardBasis, // FMT-CARDCONV-1 row
    pub citation: String /* "<pack>/manifest.tsv:<line>" */ } // [[convention]] of registries/card_conventions.toml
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
| FFOREST-REF-534 | SurfaceProvenanceMismatch | a surface's or FMT-CARDPARITY-1 table's FrankenSim rev, worker digest or card pin is not the locked one | 6 | re-run the study at the pin |
| FFOREST-REF-535 | WorkerClosureUndeclared | a kiln case has no declared sorption closure | 3 | declare the EMC adapter or GAB |
| FFOREST-REF-536 | WorkerUnavailable | the pin's worker binary is absent, or the exports fail `--locked` | 5 | build it, or use the recorded surface |
| FFOREST-REF-537 | UpstreamCardNotLanded | a caller names an upstream card not at the pin | 6 | the labelled downstream twin id |
| FFOREST-REF-538 | SpatialObservationInCard | a card row carries a plot or map-unit location | 3 | load it as a Landbase support or a Claim |
| FFOREST-REF-539 | CardRowMalformed | a consumed `material-tsv-v1` row fails grammar, unit or dimension parsing at the pin | 8 | names pack, line, field; fix upstream or use the twin |

### 32.12 Verbs and what an agent sees

| Verb | Milestone, kind | Flags | Returns |
|---|---|---|---|
| `fforest substrate card show` | M0, read | `<species> --property <name>`, `--json` | value, unit, basis, validity, class, source (bundle @ rev, line), twin status |
| `fforest substrate card explain` | M0, explain | `<species> --law wood_moisture` | `LawCompleteness` (Eq. 4-5/4-9/5-3) and the asks that would complete it |
| `fforest substrate card verify` | M0, read | `--pin <rev>` | GATE-CARD-01a result |
| `fforest substrate surface show` / `query` | M2, read | `<study> --at axis=value,…` | header and value, or 533 with the nearest in-box point |
| `fforest substrate ask list` | M0, read | `--repo frankensim` | §34.4 rows with status and fallback |
| `fforest substrate card contribute` | M1, prepare | `--prepare <pack>` | a patch under `outbox/upstream/frankensim/` |

Agents read cards/surfaces and prepare packs; never push upstream, edit cache, or raise card class.

### 32.13 Gates, bets and kills

| Gate | Check | Pass criterion | When |
|---|---|---|---|
| GATE-CARD-01a | offline BLAKE3 + grammar/bases over 35 species + EMC packs | 0 errors; GTR-190 Basic = 0.55; Sitka (`properties.tsv:49,61,64`: 10800/8500 MPa/27%) Eq. 5-3 at 12/18/24% rel. ≤10⁻¹² (10800.000, 9813.452, 8917.023 MPa); white ash `103000·(103/66)^(4/12)` within 50 kPa of 119500 (`wood_moisture.rs:809–815`); unrounded Eq. 4-5/4-9 rel. ≤10⁻¹²; planted 530/531/538/539; loblolly Eq. 5-3 → 532, Eq. 4-9 passes. | M0 |
| GATE-CARD-01b | parity with the worker's FMT-CARDPARITY-1 table | each consumed claim (value, unit, validity) and Eq. 5-3/4-9 point equals main's (rules below) | M2 |
| GATE-WORKER-01 | same-pin repeat, reader and held-out fit | identical CAS roots; §32.8 KAT outcomes; max_abs/RMS agree with independent residual recomputation; §18/§21 consumer gates set error limits before use | M2+ |
| GATE-FSIM-01 | simbridge admission (`cargo metadata` on both) | FrankenSim's asupersync equals main's; suite or stable toolchain; versioned sibling deps; Component v1 (v0 today) | M4 earliest |

- **GATE-CARD-01b parity (BD-906).** The worker seals the pinned seed-v1 packs in an in-memory `fs-matdb-store`
  (`fs_matdb_store::MaterialStore::open(":memory:")`, `ingest_bundle`, `seal_corpus`; `src/lib.rs:965,1033,1198`)
  and writes, per FMT-CARDPIN-1 consumed (pack, property), the SI value or curve, unit and validity from
  `properties_of`/`load_pack` (`:1238,1399`), plus fs-material Eq. 4-9/5-3 at 10³ evenly spaced M per complete
  species over validity ∩ domain, ends included. `xtask cards parity` checks it in main against the §32.5 reader
  and analogues at the same CardPin (else 534): keys byte-equal, one per side, none missing or extra; units map
  exactly to `MeasUnit`; values, knots and bounds bitwise for unscaled source units, else
  |a − b| ≤ 10⁻¹⁵·max(|a|, |b|) (kPa/MPa/GPa, %, kJ/m3); law points ≤ 10⁻¹²·max(|a|, |b|), so Eq. 4-9's zero at
  M_fs passes.

```rust
// S0 fforest-core::data_contract: FMT-CARDPARITY-1, P-8 JSON, BLAKE3 derive-key digest
pub struct CardParityTable { pub fsim_rev: String, pub worker_digest: Digest32, pub card_pin: Digest32,
    pub store_seal: String, pub claims: Vec<CardParityRow>,
    pub laws: Vec<(String, String, f64, f64)> }  // (pack, Eq. 4-9 | 5-3, M, value)
pub struct CardParityRow { pub pack: String, pub property: String, pub si_unit: String, pub value: Option<f64>,
    pub curve: Vec<(f64, f64)>, pub validity: Vec<(String, f64, f64)> }
```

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

## 34. The franken_accounting pin and the upstream-ask register

### 34.1 What it owns

P3C §25 owns FMT-FAINTENT-1, FMT-FAKEY-1, the state machine, native Workpaper certification and exits
501–514. This section owns FF-FA-00, pin admission and sibling asks. 563 enforces the link ban (§30.9).

### 34.2 The FA pin and release cadence

- **ADR-FA-05 — Admit one FA build and move it only by drift record.** FF-FA-00 binds the full source commit
  (P-10), toolchain and target, executable digest, full `registries/exit_codes.toml` digest and the §25.4 `FaPin`
  capability manifest (`Supported | Partial | Absent` per UA-FA ask). `b91345bc593669140b3b748cac98781b3ece8c92` is
  a source-read candidate on the owner's local `main` only (§30.1, P-10; README:16 reports RED at `46e48c36102d`);
  the public `f32c64a610…` is a re-pin, not a correction (its `external_subledger.rs`, `consolidation.rs` and
  `Cargo.lock` differ). *Why:* moving the executable can change exit interpretation, key admission and the state a
  retry sees. An immutable candidate and isolated conformance book allow us to exercise those semantics before
  touching any Real slot. *Rejected:* HEAD tracking (changes the contract under live slots); vendoring (obliges
  forestry to maintain a second GL).
- Check both digests per call (505). BD-751 and BD-502 assert the FaPin manifest at FF-FA-00 and re-pin nothing;
  the P-10 re-pin to `f32c64a610…` or later carries its own manifest through GATE-SUB-02, with a same-build
  GATE-FA-01 record and all old Sent/Unknown slots reconciled before switching traffic. No production or Real FA
  call precedes M4. From M1 an isolated probe (BD-751) builds the candidate and runs cases 2, 7 and 8
  with hand-built FA JSON on a scratch book (no bridge crate), recording the capability manifest, so an
  incompatibility surfaces before M4 work depends on it; `reconcile-feed` is not the UA-FA-9 absence proof.
  OPEN-ACCT-4 and OPEN-ACCT-6 hold Real release while lookup or adjustment evidence is missing.

### 34.3 Gates, kills and OPEN

| Gate | Check | Pass criterion | When |
|---|---|---|---|
| GATE-FA-01 | `e2e/fa_pin.sh`, cases 1–13 and §25.7, same-pin GATE-FA-03 | P-10 retrievable pin (else 529); all applicable cases pass on the recorded executable and protocol; unresolved lookup/adjustment = Pending; a lookup (UA-FA-9) or Adjusting (UA-FA-10) leg whose capability the pin's manifest marks Absent is predeclared not applicable, with the manifest digest as evidence. | M4 and each re-pin (BD-751 probe from M1) |

| Case | Pin-conformance outcome (P3C §25.4 owns translation) |
|---|---|
| 1 | Validate the signed forestry message before compiling FA JSON. Tamper → 505, zero calls. Every admitted verb emits the pinned envelope and a tabled exit. |
| 2 | Use the compact §25.4 golden, below FA's 64-byte cap. Exact replay → already_recorded with original entry, evidence and certificate; entry count unchanged. |
| 3 | `FA-REF-034` with validated `fresh_plan` for the same intent → 507/Replan (needs new §28 release); after Sent, null/missing `fresh_plan` → 506/Unknown. Check book, history and outbox before/after. |
| 4 | 128-row independently Reviewed native Workpaper passes; 129 rows, unbalanced/non-folding detail or wrong source fail. Verify exact evidence/OID and certificate binding. |
| 5 | Refuse generated-only provenance and wrong reviewer/grant: typed FA 3/7 with proven no publication → 507/Refused. |
| 6 | Closed Original → `FA-REF-010`/7, zero entries; keyed Reversal uses §25.4 reverse plan; Adjusting stays OPEN-ACCT-6 until a separately reviewed native route certifies (`b91345bc` external detail is Original-only; UA-FA-10 if native Adjusting detail is required). |
| 7 | Replay the historical trial balance at frozen head; compare canonical result bytes. |
| 8 | Bundle verify 0; one-byte tamper 8. |
| 9 | Release executable, 10⁵-entry book, 300 posts; nearest-rank p99 ≤ 2s (TARGET), include every timeout as a failure. |
| 10 | Physical unit leg refuses (P3C 503); after UA-FA-1 admission, native unbalanced units → FA-REF-001/3. |
| 11 | If OPEN-FA-1 admits fad, second writer lease → FA-REF-018/6 and outbox held. Otherwise record inapplicability. |
| 12 | 1,000 seeded kills across import/review/dry-run/pre-Sent/Sent/mid-commit/pre-ack: before Sent retain phase (504/505); post-Sent automated absence, unsupported lookup or conflicting evidence leaves 506 and zero redispatch; positive same-book lookup (UA-FA-9) attaches original entry/cert once; verified human replan of same key requires §25.4 fenced/exited-owner + same-head absence proof (wire key and, for Original, batch identity). Exact-repeat conformance stays separate from read-only recovery. |
| 13 | Test batch admission with equivalent per-entry totals and certs; default to ordered per-entry publication and assert preserved partial state. |

Count CAD translation as local Workpaper parity until a native FA case certifies it. Stub cases are state-machine
checks. A same-build positive lookup must show identical committed book head before and after the read.

- **KILL-FA-BRIDGE.** GATE-FA-01 fails at two consecutive FA pins, or no FA pin is admitted by M4: the bridge does
  not ship (no FA fork, no forestry GL). Fallback (§25.7): signed outbox + Workpapers; FS-3 scored locally "not
  booked", scoping provider-dependent claims out.

| OPEN | Question | Owner | Deadline | Fail-closed default |
|---|---|---|---|---|
| OPEN-FA-1 | Which retrievable FA revision to pin at M4; daemon (`fad`) or CLI only | §25 owner + lead | M4 | CLI only; isolated probes from M1 (BD-751), no production or Real FA calls before M4 |

Nothing here makes an accounting, tax or GAAP judgment (E075). At the candidate pin `fa consolidate` consolidates
one multi-entity book (Supported), while cross-book translation/CTA and unrealized-profit elimination are "not
available yet (fa-76hy)" (`README.md:2397,2901`; Absent), so no FS-3 statement needing them is claimed.

### 34.4 The upstream-ask register

**ADR-UA-01 — Each ask has a local fallback and a needed-by milestone (`none` if complete).** *Why:* upstream release
timing is outside our control. A checked fallback keeps the forestry milestone executable and makes the integration
tradeoff visible. *Rejected:* wait-only asks (no local completion); edits in siblings (bypass the maintainer’s landing
lane). FMT-ASK-1 rows are typed below; the lead routes them with owner approval.

```toml
# registries/upstream_asks.toml (FMT-ASK-1, BD-454), §30.6 TOML; each range row below expands to one row per id
[[ask]]
id = "UA-FSIM-13"                 # string: UA-<REPO>-n, unique
target = "frankensim"             # string: the To column (FMT-STACK-1 repo name, or owner)
request = "…"                     # string: the What column
anchor = "qmc.rs:22,31"           # string: the Why (anchor) column
fallback = "…"                    # string: local completion used until it lands
needed = "M2"                     # string: M0…M4, or "none" when complete
status = "Drafted"                # Drafted | Sent | Landed | Declined
patch_sha256 = "…"                # optional string: 64 lowercase hex, SHA-256 of the prepared patch
sent = "…"                        # optional string: RFC 3339 UTC send time; required from Sent on
landed_rev = "…"                  # optional string: full commit GitObjectId; required when Landed
```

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
| UA-FA-1…5 | FA | units (short ton, tonne, MBF, m³, cord, CCF, acre, ha, tCO2e); custom dimension kinds (tax blocks vs GAAP pools); cross-book consolidation (translation, CTA, unrealized-profit elimination; same-book exists, §34.3); authenticated segregation of duties; close-run cap >16 | P3C §25.1; E077, E080, E081 | money legs + memo (ADR-ACCT-04); chart-leaf encoding; per-entity statements; release via `fforest-authd`; two close runs | M4 |
| UA-FA-6…8 | FA | units-of-production depletion schedule with supersession; fair-value remeasurement, non-currency `Rate` docs (IAS 41); doc kinds (cruise, scale ticket, appraisal, deed, permit) | R4 §10 P1 | computed in §25, posted as money; marks in pack; generic kind + tag | M4; UA-FA-7 after |
| UA-FA-9 | FA | Supported read-only same-book outcome lookup returning intent/evidence, entry, retained plan certificate and verifiable same-head absence (wire key + Original batch id) | §34.3 case 12; OPEN-ACCT-4 | 506 held, signed outbox/Workpapers, Real release held | M4 |
| UA-FA-10 | FA | Native external-subledger detail on Adjusting entries (`b91345bc` extension 30 is Original-only) | `external_subledger.toml`; §34.3 case 6 | Adjusting stays OPEN-ACCT-6; Workpaper memo only | M4 |
| UA-SUITE-1 | suite owners | one toolchain (2026-07-06 and 2026-08-25 → 2026-08-31) | X-B1-7; R5 §7.5 U-7 | a closure per toolchain | none |
| UA-SUITE-2 | owner | suite geospatial crate from `fforest-geo` and `fmine-crs`; one CRS registry | P00-C04 | local `fforest-geo` | M3 |

The tagged fsci-stats `censored.rs` exists at v0.5.1. §14 still needs the required estimator, supported censoring
cases and conformance results before relying on it.

```PART-REGISTERS
ADR-SUB-01 | six postures, per dependency and closure | §30.3
ADR-SUB-02 | main: one asupersync =0.7.0 in fforest-runtime | §30.3
ADR-SUB-03 | ingest closure separate by default | §30.3
ADR-SUB-04 | FrankenSim physics in worker-fsim | §30.3
ADR-SUB-05 | Retired alias of P4 §29.3 ADR-SURF-02 | §30.3
ADR-SUB-06 | FA by subprocess fa --json only | §30.3
ADR-SUB-07 | pin policy P-1…P-11 | §30.3
ADR-SUB-08 | franken-kernel family Pattern at M0–M1 | §30.3
ADR-SUB-09 | rider: owner decision due M0, safe default | §30.3
ADR-SUB-10 | kernels take KernelCtl, never a Cx | §30.3
ADR-SUB-11 | git pins admit only when retrievable (named remote ref or verified bundle) | §30.3
ADR-SCOPE-01 | modules first, crates when earned | §31.3
ADR-SCOPE-02 | milestone allowlists; main ≤ 12; WIP alarm > 8 | §31.3
ADR-SCOPE-03 | LOC reported, never a control | §31.3
ADR-SCOPE-04 | xtask-checked contracts | §31.3
ADR-SCOPE-05 | xtask ci makes receipts; dsr runs it per candidate revision; no GitHub Actions | §31.3
ADR-LIFT-01 | lifts from the FrankenSim origin only | §31.3
ADR-LIFT-02 | fs-atmo lift killed; canopy wind downstream | §31.3
ADR-LIFT-03 | fs-evidence colour algebra as analogue | §31.3
ADR-FSIM-01 | upstream only physical-property cards + oracles | §32.3
ADR-FSIM-02 | seed-v1 bundles at a pin | §32.3
ADR-FSIM-03 | biological, economic, recipe cards downstream | §32.3
ADR-FSIM-04 | soil and fuels downstream | §32.3
ADR-FSIM-05 | worker emits reduced surfaces, at most Estimated | §32.3
ADR-FSIM-06 | no direct FrankenSim use before GATE-FSIM-01 | §32.3
ADR-FA-01 | Alias of ADR-ACCT-01 (P3C §25.3) | §34.1
ADR-FA-02 | Alias of ADR-ACCT-04 (P3C §25.3) | §34.1
ADR-FA-03 | Retired: see ADR-FA-05 and ADR-ACCT-01 | §34.2
ADR-FA-04 | Alias of ADR-ACCT-10 (P3C §25.3) | §34.1
ADR-FA-05 | one FA build; re-pin by drift record | §34.2
ADR-UA-01 | every ask has a local path and a needed-by | §34.4
INV-CX-1 | only fforest-runtime names asupersync; capability bans | §30.8
INV-CX-2 | kernels take KernelCtl only | §30.8
INV-CX-3 | a task per replicate or tile; fixed-order reductions | §30.8
INV-CX-4 | no forestry crate names a sibling Cx | §30.8
INV-CX-5 | LabRuntime tests protocols, not compute | §30.8
INV-SUB-1 | only listed crossings | §30.5
INV-SCOPE-1 | nothing outside the active allowlist | §31.8
INV-SCOPE-2 | boundary modules import only downward | §31.8
INV-SCOPE-3 | lifted files never edited in place | §31.8
INV-CARD-1 | only landed bundles at the pin | §32.10
INV-CARD-2 | every SG and moisture value has a basis | §32.10
INV-CARD-3 | analogues need a complete card | §32.10
INV-WORKER-1 | surfaces ≤ Estimated; no worker in a gym step | §32.10
INV-UA-1 | never write to a sibling repo | §32.10
INV-FA-1 | Alias of INV-ACCT-1 (P3C §25.5) | §34.1
INV-FA-2 | Retired: see ADR-ACCT-04 (P3C §25.3) | §34.1
INV-FA-3 | Alias of INV-ACCT-3 (P3C §25.5) | §34.1
G-XCHG | enforces INV-SUB-1 over FMT-CAS-1 exchange promotion | §30.5
G-RIDER | LICENSE text check; rider in releases | §30.7
FFOREST-REF-515 | SecondRuntimeId (exit 8) | §30.9
FFOREST-REF-516 | CxOutsideRuntime (exit 8) | §30.9
FFOREST-REF-517 | FeatureGateInForestry (exit 8) | §30.9
FFOREST-REF-518 | DependencyRowIncomplete (exit 8) | §30.9
FFOREST-REF-519 | LiftDrift (exit 8) | §30.9
FFOREST-REF-520 | SiblingTypeInFormat (exit 8) | §30.9
FFOREST-REF-521 | Retired: see P5B 269 (exit 7) | §30.9
FFOREST-REF-522 | ClosureCrossing (exit 8) | §30.9
FFOREST-REF-523 | NotOnAllowlist (exit 8) | §31.9
FFOREST-REF-524 | LayerBackEdge (exit 8) | §31.9
FFOREST-REF-525 | ContractIncomplete (exit 8) | §31.9
FFOREST-REF-526 | OracleToolUnpinned (exit 6) | §30.9
FFOREST-REF-527 | RegistryOutsideSubset (exit 8) | §30.9
FFOREST-REF-528 | RegistryCitationMissing (exit 8) | §30.9
FFOREST-REF-529 | PinUnretrievable (exit 8) | §30.9
FFOREST-REF-530 | CardPinMismatch (exit 6) | §32.11
FFOREST-REF-531 | CardBasisUnmapped (exit 3) | §32.11
FFOREST-REF-532 | CardIncompleteForLaw (exit 3) | §32.11
FFOREST-REF-533 | SurfaceOutsideValidity (exit 3) | §32.11
FFOREST-REF-534 | SurfaceProvenanceMismatch (exit 6) | §32.11
FFOREST-REF-535 | WorkerClosureUndeclared (exit 3) | §32.11
FFOREST-REF-536 | WorkerUnavailable (exit 5) | §32.11
FFOREST-REF-537 | UpstreamCardNotLanded (exit 6) | §32.11
FFOREST-REF-538 | SpatialObservationInCard (exit 3) | §32.11
FFOREST-REF-539 | CardRowMalformed (exit 8) | §32.11
FFOREST-REF-560 | Retired: see P3C 505 (exit 8) | §30.9
FFOREST-REF-561 | Retired: see P3C 505 (exit 8) or 506 | §30.9
FFOREST-REF-562 | Retired: see P3C 506 (exit 9) | §30.9
FFOREST-REF-563 | FaLinkRefused (exit 8) | §30.9
FFOREST-REF-570 | McpCliMismatch (exit 6) | §30.9
FFOREST-REF-571 | McpEnvelopeLost (exit 5; 9 after execute) | §30.9
GATE-SUB-01 | substrate checks on every candidate revision | §30.11
GATE-SUB-02 | quarterly drift record | §30.11
GATE-INT-FSQL-02 | Parity: fsqlite reads FIADB equal to sqlite3, in budget | §30.11
GATE-INT-FSQL-01 | ingest joins main | §30.11
GATE-SCOPE-01 | allowlist check | §31.10
GATE-LAYER-01 | no layer back-edges | §31.10
GATE-CONTRACT-01 | contract headings and citations | §31.10
GATE-LIFT-01 | lifts equal origin | §31.10
GATE-CARD-01a | KnownAnswer: M0 offline card checks | §32.13
GATE-CARD-01b | Parity: M2 card claims and law points equal FrankenSim | §32.13
GATE-WORKER-01 | Discipline: reproducible worker surfaces | §32.13
GATE-FSIM-01 | Discipline: simbridge admission | §32.13
GATE-FA-01 | Discipline: FA acceptance record per pin | §34.3
KILL-SUB-RUNTIME | crate on asupersync < 0.7 → process boundary | §30.11
KILL-SUB-FSQL | FSQL-02 fails → Oracle conversion | §30.11
KILL-SUB-CLOSURES | CI > 2× by M2 → fold closures | §30.11
KILL-SUB-CARDS | packs unlanded → downstream | §32.13
KILL-SUB-WORKER | worker fails → handbook surfaces | §32.13
KILL-FA-BRIDGE | §34.3 two failed pins, or no admitted pin by M4 → signed outbox and Workpaper | §34.3
BET-B1-2 | one 0.7.0 id blocks no M0–M2 work | §30.11
BET-B1-3 | FrankenSim lands P1/P3a in 12 weeks | §32.13
BET-B1-4 | lifts bit-identical to origin | §31.10
OPEN-SUB-RIDER | Owner ruling (D-14). Default unmodified rider and empty target allowlist (M0, non-gating) | §30.12
OPEN-SUB-ED25519 | Retired: P4 OPEN-AUTH-1 owns the default of no Real releases (M2) | §30.12
OPEN-SUB-FK | franken-decision admission. Default Pattern only (M2) | §30.12
OPEN-SCOPE-1 | Twelfth main slot. Default unused (M1) | §31.11
OPEN-CI-1 | Owner amendment of the dsr/no-GitHub-Actions convention. Default ADR-SCOPE-05 (M0) | §31.11
OPEN-FSIM-CARDDATA | Card-data scope. Default downstream twins (M1) | §32.14
OPEN-FSIM-EMC | fs-porous adapter. Default declare Eq. 4-5 card or refuse 535 without a closure (M2) | §32.14
OPEN-CARD-STD | Standards licences. Default exclude their tables (M3) | §32.14
OPEN-FA-1 | FA pin and mode. Default CLI only; isolated probes from M1, production and Real calls from M4 | §34.3
OPEN-FA-2 | Alias of OPEN-ACCT-2 (§25.7). Default money + entity + party (M4) | §34.3
FMT-STACK-1 | franken-stack.lock | §30.6
FMT-LIFT-1 | lifts.toml rows | §31.7
FMT-ALLOW-1 | allowlist.toml | §31.8
FMT-CIRECEIPT-1 | `xtask ci` NDJSON run receipt, a git note on its commit | §31.10
FMT-LAYER-1 | Resolved module layer and allowed edge rows | §31.5
FMT-LAYERGRAPH-1 | check-layers resolved target and edge graph (P-8 JSON, GATE-LAYER-01 evidence) | §31.5
FMT-CARDPIN-1 | bundle pin manifest | §32.10
FMT-DRIFT-1 | quarterly drift record (DriftRecord, P-8 JSON, one file per quarter and probe) | §30.6
FMT-CARDCONV-1 | card_conventions.toml rows | §32.5
FMT-SURF-1 | reduced-surface artifact | §32.8
FMT-CARDPARITY-1 | worker card-claim parity table | §32.13
FMT-VERBPLACE-1 | generated verb placement manifest (built surfaces per verbs.toml row) | §31.9
FMT-DISTTGT-1 | distribution_targets.toml | §30.7
FMT-CROSS-1 | crossings.toml: INV-SUB-1 crossing rows (closures, direction, formats, owner) | §30.5
FMT-ASK-1 | upstream_asks.toml | §34.4
FMT-FSQL02-1 | GATE-INT-FSQL-02 framed per-table cell encoding and hash | §30.11
UA-FSIM-1 | P1 basic SG cards | §34.4
UA-FSIM-2 | P2 carbon and bark cards | §34.4
UA-FSIM-3 | P3a green MOE + Mp | §34.4
UA-FSIM-4 | P3b strength completion | §34.4
UA-FSIM-5 | P3c new species packs | §34.4
UA-FSIM-6 | P5a kiln-board pack | §34.4
UA-FSIM-7 | P5b char pack | §34.4
UA-FSIM-8 | S-1 dry-mass moisture axis | §34.4
UA-FSIM-9 | S-2 SG-basis naming guide | §34.4
UA-FSIM-10 | S-3 population variability | §34.4
UA-FSIM-11 | S-4 categorical claims | §34.4
UA-FSIM-12 | reconvergence (GATE-FSIM-01) | §34.4
UA-FSIM-13 | Sobol beyond 10 dims | §34.4
UA-FSCI-1 | sparse LP/MILP | §34.4
UA-FSCI-2 | raise or tile MAX_RBF_POINTS | §34.4
UA-FSCI-3 | licence metadata | §34.4
UA-FSQL-1 | fsqlite release on asupersync ^0.7 | §34.4
UA-FMCP-1 | fastmcp on asupersync 0.7.x | §34.4
UA-ASUP-1 | IO-capability docs at a tag | §34.4
UA-ASUP-2 | feed unfed LabRuntime oracles | §34.4
UA-ASUP-3 | CPU-bound kernel pattern | §34.4
UA-ASUP-4 | tagged 0.7.x patch when needed | §34.4
UA-FA-1 | physical units | §34.4
UA-FA-2 | custom dimension kinds | §34.4
UA-FA-3 | consolidation (fa-76hy) | §34.4
UA-FA-4 | authenticated segregation of duties | §34.4
UA-FA-5 | close-run cap above 16 | §34.4
UA-FA-6 | depletion schedule kind | §34.4
UA-FA-7 | fair-value remeasurement | §34.4
UA-FA-8 | forestry document kinds | §34.4
UA-FA-9 | read-only book/key lookup | §34.4
UA-FA-10 | native external-subledger detail on Adjusting entries | §34.4
UA-SUITE-1 | one suite toolchain | §34.4
UA-SUITE-2 | suite geospatial crate | §34.4
```
