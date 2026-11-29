# R8 lane P5: report (2026-11-28)

Files edited: `plan_parts/P5A.md` (+1,083 B), `plan_parts/P5B.md` (+1,616 B). Net **+2,699 B**, under the +4 KB cap.
New bead file: `beads/patches_R8_P5.tsv` (9 rows). I appended one row to `beads/ancestry_allow.tsv`. No new beads,
no new numbers, so no repro script. Backups are in `$BUILD_SSD/tmp/r8_P5/pre/`. All edits were exact
Python replacements, each asserting its old text occurs once (`$BUILD_SSD/tmp/r8_P5/scripts/edit_*.py`).

## Items

| # | Item | Defect | Fix | Locations | Beads | Net B |
|---|---|---|---|---|---|---|
| 2 | FMT-DIALECT-1 `suppressed` (BD-097/BD-096) | One `absence` list cannot derive Redacted vs NotObservable, so BD-096 decides the same cells on its own | Added `suppressed = ["*"]` (Redacted) beside `absence` (NotObservable). Partition rule: the cell state decides the record (any Redacted, else any NotObservable, else emitted). A token in both lists is 260. Quarantine classifies once, and G-DATA-ABS never re-decides. The fixture names its tokens. | P5B:255–261, 281–282, 336–337; register FMT-DIALECT-1 :1030 | BD-097 done_when; BD-096 done_when + `depends+ BD-097` | ~+720 |
| 2 (local) | `Untrusted<Text>` | `Text` is undefined | `Untrusted<String>` in all 6 places (ADR-DATA-09, TOML role, INV-DATA-8, §33.7 verb row, 2 register rows) | P5B:110, 285, 327, 388, 962, 971 | BD-097 | +12 |
| 6 | §31.9 523 row (D1) | 523 covered "a `verbs.toml` row of a later milestone", while D1 makes those rows names in a locked-name table (322) | 523 is now a build-time leak: a later member, crate directory or bin target, or a row above `verb_milestone_ceiling` built into dispatch, discovery or robot-docs. BD-302 builds such rows only into the names-only table. At run time a locked name is P4 322 and any other unknown verb is P4 110. The §31.8 ceiling comment, INV-SCOPE-1 ("verb handler") and the §31.10 planted fixture ("M3 verb handler") now say the same. | P5A:585, 599–600, 608, 621 | BD-004 done_when | ~+330 |
| 7 | INV-SUB-1 row and crossing audit (D3) | FIA pair DTOs, BC pair corpus, quarantine output and NoticeBundle cross ingest → main with no listed row (522). The emitted quarantine rows had no DTO or format. The corpus manifest had no slot for pair-corpus roots. | Added the exact D3 row and a FMT-BCCORPUS-1 row. Split the corpus row (now naming FMT-NOTICE-1). Added a quarantine-output row (FMT-DATASRC-1) and a rule sentence: an S0 DTO from ingest to main crosses only inside a listed row (522). New S0 types `RowState`/`EmittedCell`/`EmittedRow` and an S0 home comment for `QuarantineReport`. `cas_digest` roots one P-8 array of rows. `ValidationCorpusManifest.pair_corpora`. The FMT-DATASRC-1/FMT-CORPUS-1 registers and persisted list are updated. The §33.8 FIA sentence now points at FMT-FIAPAIR-1 and drops its crate-path restatement. | P5A:107–113, 118–119; P5B:228, 233, 241–244, 247–249, 258–260, 500, 1027–1028 | BD-117, BD-090 done_when | ~+1,150 |
| 16 | §31.4/§31.5 contracts home (D2) | §17 moved `contracts`; the atlas and §31.5 kept it; no K2 order | Atlas: "`market` and `contracts` stay at M2". §31.5 K2 adds "earlier K2" and `market < woodflow` (woodflow imports `market`/`contracts`, never the reverse; contracts names a woodflow fact only by S0 id). Feasible: the only contracts → woodflow reference was `lots: Vec<LotId>`, which P3B made an S0 id (P3B:265). Regime → woodflow (`UnitColumn.system`) is legal because regime becomes K3 at M2. | P5A:446, 469 | BD-005 done_when (planted contracts → woodflow import → 524). P3B already patched BD-210 for D2, so I did not patch it. | ~+330 |
| ADR | ADR-SUB-01, ADR-SCOPE-03 labels (D6) | Rejections had only labels; R5 had no reasons either | SUB-01: "it forces one runtime on siblings that resolve 0.7.0 and 0.5.0". SCOPE-03: "they meter typing speed, not closure, X-B1-10" (the ADR-SCOPE-02 evidence). | P5A:25–26, 403–404 | — | +140 |
| ADR | Sweep: ADR-SUB-04, ADR-DATA-02, ADR-DATA-08 | Rejections had labels only (probe §6.2 screen) | SUB-04: "its nightly and unpinned asupersync enter main" (ADR-LIFT-01's wording, P5A:422). DATA-02: "it would inject that missingness and drift". DATA-08: "too slow" and "it adds fit error the parity-tested lift lacks". I also rewrapped two lines that were over 118. | P5A:39–40; P5B:47–50, 104–107 | — | +200 |
| verb.order | substrate drift (BD-019 ← BD-018) | BD-019 names `substrate drift`; its registering bead BD-018 was not an ancestor | `BD-019 depends+ BD-018` (both WP-00; no cycle) | — | BD-019 | 0 |
| fmt | INV-DATA-8 split backtick span | A pre-existing span split across lines, and the line was at 119 | Rewrapped so the identity span sits on one line | P5B:325–327 | — | 0 |

Every patched done_when is ≤ 800 characters: BD-004 757, BD-005 539, BD-090 559, BD-096 764, BD-097 784, BD-117 564.

## D3 audit: S0 DTOs produced in ingest and read in main

| DTO (S0) | Producer | Main reader | Format | Status |
|---|---|---|---|---|
| `Landbase` and §13.4 S0 ids (incl. `EcoUnitCode`) | ingest compile / oracle lane BD-130; codec BD-121 | `fforest_landbase::load` BD-122, kernels | FMT-LB-1 | listed |
| `ValidationCorpusManifest`, `TerrainThresholds`, licence family (`LicenceSet`, `SourceObligation`, `Entitlement`, `AllowedUse`, `ProductPolicy`, `IsolationBoundary`, `BanReason`, `LicenceTier`/`Key`) | BD-107 | main corpus open | FMT-CORPUS-1 (+ FMT-DATASRC-1) | listed |
| `DataSourceRecord`, `ProductRecord`, `EvidenceMethod`, `NativeSupport`, `MvcTier` | data sources, BD-090 | main | FMT-DATASRC-1 | listed |
| `MirrorReceipt` | BD-098 | main | FMT-DATASRC-1, inside FMT-SNAP-1 evidence | listed |
| `NoticeBundle`, `NoticeEntry`, `NoticeLine` | `fforest-ingest::licence` BD-094 | export/notice checks | FMT-NOTICE-1 | **was unnamed; now in the corpus row** |
| `QuarantineReport` | BD-097 | main corpus tables; §28.12 uploads | FMT-DATASRC-1 | **claimed in prose but missing from the persisted list; now listed and given an S0 home** |
| emitted rows (`EmittedRow`, `EmittedCell`, `RowState`) | BD-097 quarantine | corpus "tables"; §24 field imports BD-487/BD-402 via §28.12 | none existed | **added: P-8 array rooted at `cas_digest`, FMT-DATASRC-1** |
| `AnalogMillUniverse` family (`AnalogMillNode`, `AnalogFringe`, `AnalogMillEvent`, `MillJurisdiction`, `MillEventKind`, `MillEventRevision`) | BD-105 | §19.9 `MarketNode`/`MarketEvent` | FMT-MILLU-1 | listed |
| resolver snapshots | BD-108, BD-422 | P2 §12 resolvers | FMT-SNAP-1 | listed |
| `FiaPairCorpus`, `FiaPairRow`, `FiaPairTree`, `FiaHoldoutManifest` | BD-166, BD-672 | fits BD-169, BD-173, BD-158 | FMT-FIAPAIR-1 (P3A defines) | **added (D3 row)** |
| `BcPlotPairCorpus` | BD-673 (DTO BD-670) | FS-2 fits | FMT-BCCORPUS-1 (registered, P3A:2118) | **was missing; added** |

These are not crossings:
- `ResolverSourceSpec`, `OutcomeVintageRule` and `Cadence` live in the FMT-RESOLVER-1 repo registry, which both closures read.
- `ImportQuarantineRegion` is ingest-only.
- `DataLaneProvenance` is computed in main.
- FMT-DIALECT-1, FMT-MILLEVT-1, FMT-MIRROR-ID-1, FMT-MIRROR-WEEK1-1 and FMT-MEAS-1 are registries.
- §19.9 `MarketObservation` (FMT-MKTOBS-1) is a K2 main type that main builds from FMT-SNAP-1 snapshots.

Adjacent formats that do not cross ingest → main:
- FMT-BOOTCHAIN-1 (BD-116) sits outside every Cargo graph and is P2's.
- FMT-ORACLE-1 FVS captures (BD-153) are oracle subprocess output.
- FMT-ORALIC-1 is docs files read by T.
- FMT-SURF-1 crosses worker → main.

## Handoffs

1. **Lead, App. H.2.** It is generated from PART-REGISTERS, so my register rows already regenerate it:
   - FMT-DATASRC-1 now persists "DataSourceRecord, LicenceSet, MirrorReceipt and quarantine output (QuarantineReport, EmittedRow)";
   - FMT-CORPUS-1 adds "pair-corpus roots";
   - FMT-DIALECT-1 adds "absence and suppression".

   No hand edit is needed unless the lead keeps a separate H.2 crossing note (probe row 7). If so, it should read: "FIA pair corpus and hold-out manifest | ingest → main | FMT-FIAPAIR-1 | P3A §14".
2. **P3A, FMT-FIAPAIR-1.** My three citations (P5A:112, P5B:228, P5B:500) are the only current `check_xrefs` failures ("no register row"). They clear when P3A's §14.4 PART-REGISTERS row lands:
   `FMT-FIAPAIR-1 | FiaPairCorpus and FiaHoldoutManifest ingest → main crossing (P-8, golden reader) | 14.4`.
   P3A's producer beads (BD-166/BD-672) should also write the corpus root into FMT-CORPUS-1 `pair_corpora`. Question: does GATE-GROW-FIAEST-01's population estimation (BD-158, stratum/expansion rows) read fields from FMT-FIAPAIR-1, or does it run in ingest? If it runs in main, its rows must be in FMT-FIAPAIR-1.
3. **P3A, BD-673.** FMT-BCCORPUS-1 now has an INV-SUB-1 row. Its done_when could add "crosses as INV-SUB-1 FMT-BCCORPUS-1 (BD-117 membership)". This is optional.
4. **P3C, §21.** Hazard backbone inputs (MTBS, NBAC, LCMS, HURDAT2) that ingest compiles should cite either the FMT-DATASRC-1 quarantine output or FMT-LB-1 footprints. Any other S0 shape needs its own INV-SUB-1 row first (522).
5. **P4, §27/§28/§29.** Your current text matches D1 (P4:1481, 1720, 1787, 1863: §29.4 locked name → 322, else 110). The P5A §31.9 523 row now refers to BD-302's names-only table. Please keep "§29.4 locked name" and "BD-302 locked-name table" referring to the same artifact.
6. **P2/P5 (optional), BD-487.** It could cite "FMT-DATASRC-1 emitted rows" for field imports.
7. **Lead, the allow-file row.** I appended `BD-091 ExactQty` to `beads/ancestry_allow.tsv`. It is a proven false positive: BD-091's title cites §33.4 but it builds only the isolated ingest workspace. The new S0 `EmittedCell` uses `ExactQty`, and its builders BD-090/BD-097 reach BD-033 through BD-061.

## Checks

`python3 -I planning/tools/verify_all.py --out-dir $BUILD_SSD/tmp/r8_P5/verify`. The baseline before my edits is in
`$BUILD_SSD/tmp/r8_P5/verify_base`.

| Check | Baseline | After | Owner of any failure |
|---|---|---|---|
| assemble --out / --check | problems=0 | problems=0 | — |
| gen_registers | problems=0 | problems=0 | — |
| check_xrefs | problems=0 | problems=3 (ids=3: FMT-FIAPAIR-1 no register row) | **P3A**: D3 assigns them the definition; it clears when their row lands |
| repro r4–r8 + appendix_d | drift=0 | drift=0 (incl. r5_C row22 K3/K2 check) | — |
| check_types | undefined=0 | undefined=0 (defined 3,114) | — |
| gen_beads | 602 beads, 0 cycles, 0 warnings | 605 beads, 1,925 edges, 0 cycles, 0 warnings | — |
| check_ancestry | 0 | 0 | — |
| check_edges | 0 | 0 | — |
| check_ownership | 7 (`verb.order` 7) | 2 (`verb.order`: `plan status` BD-404/BD-222, `schedule check` BD-361/BD-364) | **P3B** (plan status), **P3A** (schedule check). P5's `substrate drift` is closed. |
| VERIFY | 1 not clean | 2 not clean, both owned by other lanes | — |

Lines: no new prose line is over 118 characters, and no new backtick span is split. Register rows are data rows, as before. One
verify run read `beads.tsv` while another lane was rewriting it (Beads: 0, 205 candidates). The rerun was clean as shown.
