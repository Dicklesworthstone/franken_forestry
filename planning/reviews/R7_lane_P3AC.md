# Round 7 sweep lane — P3AC (§13–§16 in P3A, §21–§25 in P3C)

Scope: `planning/plan_parts/P3A.md` (§13 Landbase, §14 growth and belief, §15 silviculture, §16 scheduling),
`planning/plan_parts/P3C.md` (§21 risk, §22 carbon, §23 obligations, §24 field, §25 accounting), the bead files
`planning/beads/patches_R7_P3AC.tsv` (18 rows) and `planning/beads/beads_R7_P3AC.tsv` (new BD-780, BD-781 and
BD-800–BD-806), and new checks in `planning/repro/r6_P3AC_checks.py` (`checks_r7_sweep`). Backups are in
`$BUILD_SSD/tmp/r7_P3AC/pre/`. Edit scripts are in `$BUILD_SSD/tmp/r7_P3AC/` (`p3a_r7.py`,
`p3c_r7.py`, `p3c_row28.py`, `beads_r7.py`, `repro_add.py`, `wrap.py`). No file was deleted, and no allow row was
added. The lane was finished by a Claude subagent after the Gemini agent ran out of quota.

When the lane started, the checker reported 82 candidates. 29 of them are owned by §13–§16 or §21–§25: owner is
decided by section for verbs and formats, and by the first user's work package for crates (WP-05 belief and cards,
WP-11 hazard and obligations, WP-15 carbon). **Result: 29 fixed, 0 allowed, 0 remaining.** The final run reports
0 candidates over the whole plan.

## Candidates fixed (29)

| Rule | Subject | How |
|---|---|---|
| `crate.contract` | `fforest-belief` | New BD-780 (WP-05, M2) unlocks it (allowlist and `layers.toml` K1), moves `fforest-growth::inventory` in and writes `fforest-belief/CONTRACT.md`. BD-188 (the L-07 lift into `inventory::kg`) gains `depends+ BD-780`; §14.3 ADR-GROW-06 names the bead |
| `crate.contract` | `fforest-cards` | New BD-781 (WP-05, M2) does the same for `fforest-growth::cards` (K0) and requires the card types to import only S0 and K0 types. `ClimateClassSet` and `RegimeClassSet` move from the K1 state block into the cards block, because `GrowthValidity` is a card type. BD-348 gains `depends+ BD-781` |
| `crate.contract` | `fforest-carbon` | BD-476 (already the M3 unlock) now names the allowlist, the `layers.toml` K2 row and `fforest-carbon/CONTRACT.md` |
| `crate.unlock`, `crate.contract` | `fforest-hazard` | New BD-800 (WP-11, M2) follows BD-581's pattern; BD-380 (the first hazard kernel) gains `depends+ BD-800`; §21.1 names it. The checker had found BD-680 (M3) as the first user, but the real first user is BD-380 (M2) |
| `crate.unlock`, `crate.contract` | `fforest-obligations` | New BD-801 (WP-11, M2); BD-382 (the first obligations kernel) gains `depends+ BD-801`; §23.1 names it |
| `verb.unregistered-family` | `schedule *` | BD-364 (§16.7 verbs) registers propose, check, certify, explain, diff and yield. §16.7 tagged four of them M1, but every §16 kernel (BD-350–BD-363) is M2, so the tags are now M2 (LD7-2) |
| `verb.early` | `risk contrast`, `risk insurance`, `risk transmission` | BD-580 now registers only the six M2 rows (title and done_when no longer say `fforest risk *`). New BD-804 (WP-15, M3) registers the three rows with their kernels BD-474 and BD-475; BD-499 gains `depends+`. §21.8 states the split, and its 156-character line is split |
| `verb.unregistered-family` | `obligations *` | New BD-803 (WP-11, M2) registers req, list, transition, exemption and liability; BD-389 gains `depends+`. `consult` registers with its M3 kernel (BD-485 done_when) |
| `verb.unregistered-family` | `field *` | New BD-805 (WP-15, M3) registers the five §24.6 rows after BD-487, BD-488 and BD-489; BD-499 gains `depends+` |
| `verb.unregistered-family` | `acct *` | New BD-806 (WP-16, M4) registers the nine §25.6 rows after their kernels, including `acct qoe --entity --period --rules-version --basis` (P3B handoff); BD-529 gains `depends+` |
| `registry.schema` | FMT-LB-1 | §13.4 byte-layout table (LD7-3): 40 B atom row, u64 tile sum, BLAKE3 `Digest32` root over sorted (table key, digest) pairs and the manifest. The prose bullet keeps the load checks |
| `registry.schema` | FMT-BELIEF-1 | §14.4 inventory-block caption naming the persisted structs (`BeliefSpec` through `RollForward`, plus `Evidence` events); the duplicate prose list is removed |
| `registry.schema`, `registry.owner` | `registries/measurements.toml` (FMT-MEAS-1) | Typed `MeasurementRow` struct in §14.4 (id, `Design`, `operator_params` as name → `ExactQty`, `Money` cost per design unit, lead days, confounds, separating measurement); the untyped prose field list is removed; BD-161 title names it |
| `registry.schema`, `registry.owner` | `registries/rights_compat.toml` (FMT-RIGHTSCOMPAT-1) | §22.6 caption on `CompatibilityRow`, with §22.5 giving the TOML flattening; BD-481 title names it |
| `registry.owner` | FMT-CONTRACTOR-1 | BD-489 title |
| `registry.owner` | FMT-FAKEY-1 | BD-504 title |
| `registry.owner` | FMT-CASHBRIDGE-1 | BD-501 title (it round-trips the `CashBridge` goldens) |
| `layer.field` | `Evidence.ScaleTicket.lot: LotId` | K1 evidence now carries `ticket: ScaleTicketRef` (S0, §12.4). §17.9 `CustodyEvent::Scale` already joins a ticket to its lot (the P3B handoff text) |
| `layer.field` | `FiaPairCorpus.evalids: StateCode`, `FiaPairTree.species: SpeciesCode`, `BcPlotPairTree.species: SpeciesCode` | `SpeciesCode` and `StateCode` move down into the S0 FIA DTO block. That block now runs contiguously (FIA DTO, `DbhProtocol`, BC DTO), and its end is stated (LD7-4). The fit contract is K1 `fforest-growth::fit`, the WP-17 taxa, posture and format-replay types are K1, the bench types are K4 `fforest-bench-pnwbc`, and FS-16 is K1 |
| `layer.field` | `RightsBundle.rights: FootprintRef` | `FootprintRef` and `FootprintGranularity` move to S0 `fforest-core::ids` in §13.4 (the lowest layer that uses them) |
| `layer.field` | `PeriodId.kind: PeriodKind` | §25.4 `PeriodKind` carries the S0 time tag; P2 §8.4 already lists it in `time` |

LD7-4 check: no fix embeds a higher-layer type. Every type that moved went down only, and the K1 or K4 users still
compile against the S0 types.

## Candidates allowed

None.

## Candidates handed to another lane

None remain. At lane start, FMT-ORACLE-1 was first mentioned in §16.3, but App. H.2 puts its definition in §35.2
(lead, P6). It reads 0 in the final run. Earlier non-owned candidates (P3B §17–§20 and §26, P5 §30–§34, P2 §11.4,
P4 §28.16, lead §6.1) were left to those lanes and read 0 at the end.

## Lead handoffs applied in R7

| Source | Item | Disposition |
|---|---|---|
| P3B lane (R5 probe row 28, P3C half) | §25.3 QoE classes 4–9 formulas, §25.4 QoE input DTOs (`ObligationSpendSchedule`, `RoadMaintNeed`, `InventoryBookLine`, `SameAssetCohortRoic`, `MillSpreadSeries`), §25.6 `acct qoe --entity N --period P --rules-version E --basis B` | Applied from `$BUILD_SSD/tmp/r6_P3B/handoff/p3c_row28.py`. Each old string was checked to occur exactly once in the current P3C.md, then replaced by `p3c_row28.py`; +1,516 B. BD-516 already names the S0 `QoeCheckReport` and the class formulas, so no bead change was needed |
| P3B lane | `acct *` registration includes `acct qoe` with its four flags | BD-806 |
| P3B lane | `Evidence.ScaleTicket` as a typed reference | `ScaleTicketRef` (above) |
| R6 P5 handoff 1 (FS-02, §33.8 native support) | `ResolutionCertificate.source_product` and ADR-LB-01 | Applied in R6 (`R6_register_P3AC.md` §1.1); unchanged here |
| R6 P5 handoff 2 (FS-16/FS-17 cards, §32.5) | `SiteCapitalState`, `FuelTreatmentSpec`, `Action::FuelTreatment` are the definitions §32 points to; each card names the decision it changes | Applied in R6; the FS-16 comment now sits under the K1 home comment |
| R6 P5 handoff 3 (WS-CHAR consumer) | §21.5 reads the §32.8 `WS-CHAR` surface; BD-691 consumes it | Applied in R6. The P5A §32.5 edit is still open for the lead or P5. Old: `WS-CHAR feeds prescribed-burn stem injury (BD-643)`. New: `WS-CHAR feeds prescribed-burn stem injury (§21.5, BD-691 → BD-643)` |

## Probe rows

| Row | Status |
|---|---|
| 22 (P3A + P5B, hollow FS-2 bench) | Closed in R6 (`R6_register_P3AC.md`, FS-06 row: WP-17 BD-670–BD-689, §14.4 bench types, `EPSG:26910`) |
| 28 (P3C + P3B, QoE DTOs and `acct qoe` flags) | P3C half closed here (handoff above); P3B closed its half (`R7_lane_P3B.md`) |

## Checks

Final run: `python3 -I planning/tools/verify_all.py --out-dir $BUILD_SSD/tmp/r7_P3AC/verify`.

| Check | Result |
|---|---|
| assemble `--out` / `--check` | problems=0 / problems=0 |
| gen_registers | problems=0 |
| check_xrefs | xref problems=0 (refs 0, ids 0, verbs 0, uncited 0) |
| repro (all scripts, `appendix_d.py`) | drift=0. `r6_P3AC_checks.py` adds 12 R7 checks: FMT-LB-1 bytes and tile area, S0 block membership, the moved types, M2 schedule tags, `acct qoe` flags, milestones of BD-780–BD-806, unlock wording, kernel-after-unlock edges and the BD-580/BD-804 split |
| check_types | defined 3,074, used 2,557, undefined 0 |
| gen_beads | 602 beads, 1,899 edges, 0 cycles, 0 warnings |
| check_ancestry | candidates=0, ambiguous owners=0 |
| check_edges | candidates=0 (cite 0, ref 0, layer 0) |
| check_ownership | candidates=0 (crate 0, verb 0, registry 0, layer 0) |
| VERIFY | clean |

New-bead milestones are verified through closer ancestry. BD-780, BD-781 and BD-800–BD-803 are under BD-348 and not
under BD-349. BD-804 and BD-805 are under BD-499 and not under BD-348. BD-806 is under BD-529 and not under BD-499.

## Net bytes

| File | Pre (R7 start) | Now | Net | This lane |
|---|---:|---:|---:|---|
| `P3A.md` | 194,467 | 195,306 | +839 | +839 (§13.4 byte table and S0 footprint types, §14.3/§14.4 S0 block, `MeasurementRow`, caption, §16.7 tags) |
| `P3C.md` | 144,905 | 146,683 | +1,778 | +262 own (§21.1, §21.8, §22.6, §23.1, §25.4) + 1,516 P3B row-28 handoff |
| **Lane total** | | | **+2,617 B** | within the +12 KB budget (LD7-6) |

## Notes for the lead

- `beads_R7_P3AC.tsv`: every new bead depends only on exit beads (BD-029, BD-059, BD-189, BD-329, BD-349) or on
  beads in its own work package. BD-348 gains one `depends+` (BD-781), as the sweep orders allow for a
  milestone-closer obligation.
- BD-150's M0 done_when still says `xtask` enforces the M2 inventory and cards splits. The checker reads that as an
  M0 unlock signal, but the real unlocks are BD-780 and BD-781.
- ADR-OBL-09 (legacy liabilities) had no bead before R7. BD-802 (M2) now implements it, so that `obligations
  liability show` has a kernel when BD-803 registers it.
- Still open from R6 (`R6_register_P3AC.md` §4): BD-167 (955 characters) and BD-168 (814) exceed the 800-character
  done_when guide, and `ancestry_allow.tsv` rows 134–137 (BD-179) no longer match a hit.
