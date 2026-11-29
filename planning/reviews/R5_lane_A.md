# Round 5 Lane A — delivery and gate contracts

cod_2 · Probe ranks 1, 2, 3, 4, 8, 9, 15, 16 and 20. Bead changes are in
`planning/beads/patches_R5_A.tsv`. New beads BD-540–544 are in `planning/beads/beads_R5_A.tsv`.
Pre-edit part copies, assembled verification outputs and command logs are under
`$BUILD_SSD/tmp/r5_A/`.

## Probe rows

The byte column gives the net plan-text change at the row pass. The subsequent name and sweep work
is accounted for separately below, including the removal of duplicated text.

| Rank | Disposition | Plan locations and outcome | Bead patches; new beads | Net bytes |
|---:|---|---|---|---:|
| 1 | Fixed | §31.4, §31.6, App. H.1. Exact nine headings and seven stub-capable boundary paths. The market regime boundary covers both split submodules. Missing headings and dangling refusal citations give 525/8. | BD-003, BD-025 | +995 |
| 2 | Fixed differently | §31.5, §§35–36.1, App. H. Typed claim and lock digest, exact sealer scope and record hash. Standalone WP-00/WP-01 exports feed one idempotent WP-02 intake. BD-436 uses §10.9 and closes the report with a descriptive zero-resolution lane. | BD-007, BD-025, BD-059, BD-087, BD-089, BD-270, BD-436; new BD-540 | +1,987 |
| 3 | Fixed | §§30.7–30.8, §33.6, App. F.4/H.1. Typed archive rows and empty M0 release allowlist. Full 73-line blob and inclusive 51-line rider each have the independently derived SHA-256. External clearance follows OPEN-SUB-RIDER and OPEN-AUTH-1. | BD-014, BD-015, BD-106 | +1,192 |
| 4 | Fixed | §§30.6–30.9 and App. H.1. Resolved RNG, clock, thread, process and S0/K capability rules with concrete test and layer exceptions. BD-011 owns the separate 515 negative. | BD-013 | +793 |
| 8 | Fixed differently | §§14.9, 31.5, 35.2 and App. F.1/H.2. FVS source terms and rider decisions precede the offline build and capture. Explicit handoff, SBOM paths and distinct refusal outcomes. WP-08 validates the same capture schema after the early offline export. | BD-106, BD-153, BD-155, BD-271 | +1,634 |
| 9 | Fixed differently | §§27.20, 35.3, 36.1 and App. H. Synthetic controls assert custody, replay and disclosure properties. The paired timing check compares release slots. The one bounded manual session logs selected synthetic controls and binds its transcript. BD-083 supplies the early probe. | BD-086, BD-087, BD-252, BD-340 | +2,080 |
| 15 | Fixed differently | §§28.16, 31.5 and App. H.2. Separate card, plan and label hashes, four defect counts, explicit ambiguity and time rules, empirical results and exact reference controls. The real Sim DTO corpus comes after the M2 close to avoid cycles. | BD-407, BD-416; new BD-541 | +1,353 |
| 16 | Fixed | §§16.3–16.4, 16.8–16.9, 30.6, 31.5. Pure K3 caps and LP-bound checks, S1 resources and T oracle. The lab binary hash is due at D-11 under OPEN-SCHED-1 and the probe remains Pending without it. | BD-124, BD-150, BD-151, BD-350, BD-356, BD-357, BD-362; new BD-542 | +1,970 |
| 20 | Fixed | §§13.8–13.9, 14.8, 31.5, 33.4 and 33.8. Synthetic OR Coast and BC Crown baskets, typed terrain bounds, separated regional growth fixtures and FS-1 golden round trips. The M3 trial inherits the actual M2 geospatial disposition and records its own BET-LB-1 outcome. | BD-470, BD-499; new BD-543/544 | +907 |

Row 8's initial edge from BD-153 to WP-08 exit pulled M1's GATE-ORACLE-01 under M0. The final graph takes
the source disposition through BD-119 and the S0 codec through BD-059. It keeps 264/7 for protected raw
payloads, 526/6 for pins and 269/7 for suite release checks. For row 15, both BD-226 and BD-389 reached
BD-407 transitively, so the M3 corpus takes their evidence through BD-348. BD-416 consumes the corpus and
retains outbox isolation and the Sim authority ceiling.

The HiGHS version is a planned lab pin. The version and tagged options source were checked against upstream.
[HiGHS v1.12.0](https://github.com/ERGO-Code/HiGHS/releases/tag/v1.12.0) ·
[Tagged options parser](https://raw.githubusercontent.com/ERGO-Code/HiGHS/v1.12.0/app/HighsRuntimeOptions.h)

The Sunshine Coast TSA is a geographic anchor for a synthetic fixture. Acreage, slope bands and card-time
limits are planning choices exercised by the lane repro where applicable.
[British Columbia Sunshine Coast TSA review](https://engage.gov.bc.ca/govtogetherbc/engagement/sunshine-coast-tsa-public-review/)

## Name

- `Runtime` is defined once in §30.8 as the S1 owner of a private `asupersync::Cx`. BD-072 builds the root
  and tests child/parent accounting at quiescence.

## Sweep

- Gate bootstrap and intake. BD-009/026/027/059 validate or write exports at their actual milestone.
  BD-340 uses the same host/build/UID/GID/mode tuple as BD-087/252. The M1 suite binds 619/3 and 620/3
  before any counted receipt. §35.1 names Discipline and Security and preserves a single primary claim.
- Registry schema and ownership. Closed layer, lift and allowlist TOML encoding at BD-005/017/004 and the
  two mirror registries at BD-098/115. App. H.1 carries their format/owner links and the registered upstream
  ask format. Existing versioned source, dialect, resolver, card-convention and mill-event rows retain their
  owners. §33.4 embeds the typed FS-2 terrain thresholds in the producer manifest.
- Delivery vocabulary. Replaced the five active bead references to the absent `xtask deps` command with
  the layer or closure check that owns the observation. BD-153 also uses the existing closure scan.
- Size. Consolidated repeated licence, atlas/gate, sealer, and verb-inventory prose within the sections
  being repaired. Kept the source contracts and verifier predicates at their owning sections.

### Lead dependency candidates

| Candidate | Decision |
|---|---|
| BD-188 → BD-228 | Wording. The lift checks transplant parity. GATE-GROW-VOI-01 independently checks zero-lead and same-delay cases. |
| BD-343 → BD-185 | Move receipt attachment to BD-349, which already requires the two gates. Keep BD-343's build match on gym KAs. |
| BD-362 → BD-357 | Add the same-WP edge. D-11 consumes a tested fallback after the kill. |
| BD-450 → BD-460 | Wording. Separate parser refusal ownership from the analogues' law checks. Shared reader is BD-449. |
| BD-014 → BD-012 | Use BD-006 for the shared refusal catalogue. BD-012's pin fixture is independent of the archive/license and duplicate coverage tests. |
| BD-100 → BD-046 | Route through the WP-01 freeze BD-059. The FIADB reader has the 113 edition contract without depending on another WP's internal bead. |
| BD-018 → BD-300 | WP-00 freezes the FMT-VERBS-1 wire schema and stages static rows. BD-300 validates the expanded rows and BD-329 runs live CLI fixtures. No reverse U dependency. |

## Checks and size

| Check | Result |
|---|---|
| `verify_all.py --out-dir $BUILD_SSD/tmp/r5_A/verify` | Clean. Log `$BUILD_SSD/tmp/r5_A/verify-complete.log`. |
| Assemble and registers | 0 problems in each assembly mode and register generation. |
| Cross-references | 0 unresolved sections/IDs/verbs and 0 uncited register entries. |
| Type check | 0 undefined names in the assembled snapshot. `Runtime` resolves. |
| Bead generator | 512 beads, 1,574 edges, 0 cycles, 0 warnings. All 124 exit-gate placements pass. |
| Bead ancestry | 0 candidates on any bead, including the lane's 47 patched IDs and five new IDs. 0 ambiguous owners. |
| Repro | `r5_A_checks.py` exits 0 with `drift=0`. All bundled R4 and App. D repros also report `drift=0`. |
| Lane TSVs | 70 patch rows and five new rows, valid headers and field counts. All new IDs are in Lane A's range. |

Net UTF-8 plan bytes from the lane's exact hunks, with concurrent changes in shared files excluded.

| Part | Net bytes |
|---|---:|
| P3A | +1,919 |
| P4 | +1,537 |
| P5A | +1,985 |
| P5B | +1,253 |
| P6_lead | +1,909 |
| PH_appendixH_lead | −341 |
| **Total** | **+8,262** |

Name +101 B. Sweep and deduplication −4,750 B. The plan delta stays below the lane's +12 KB cap
and each part's +2 KB cap. Bead, repro and report files are outside the plan-text delta.

## Handoff

- Existing OPEN decisions carry external authority and pinning. Owner/counsel own OPEN-GROW-13 and
  OPEN-SUB-RIDER at M0 with Oracle-only/held defaults. Owner/substrate owns OPEN-AUTH-1 at M2.
  The lab owner supplies the admitted HiGHS executable digest at M2. Landbase and §23 owners supply
  the region/edition terrain rules at M3. Actual source acceptance and calibration are build-time gates.
- Lane C's row 21 owns the field crate unlock. The lead owns the combined fresh probe and steady-state exit.
