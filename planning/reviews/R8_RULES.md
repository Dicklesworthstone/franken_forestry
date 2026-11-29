# Round 8: close the semantic seams that probe R7 found (lead, 2026-11-28)

## 1. Why

Probe R7 (`planning/reviews/VALIDATION_PROBE_R7.md`) graded the plan after rounds 6–7:

- Fresh beads: 9/20 pass (45%; R5 was 15%), with 0 No. Regression: 20/27 pass.
- Verdict: **not converging**, below the 60% floor.
- What R7 found differs from R5. Structural ownership is closed (`check_ownership` 0). What remains are semantic
  seams:
  - one-sided seams created by repairs;
  - contradictions between sections;
  - engines and formats with no owner;
  - types owned only at a later milestone;
  - verb registration placed after the kernels that run the verbs;
  - schemas missing the field a test needs;
  - ADR rejection reasons stripped by R6 rewrites.

Round 8 closes the 20 routed rows of probe §9.2 and the 7 `verb.order` candidates. The new checker rule
`verb.order` requires a bead that names a registered verb key to have one of its registering beads as an ancestor.

## 2. Inputs (read in this order)

1. `VALIDATION_PROBE_R7.md`:
   - §9.2 (routing table) and §9.3 (classes);
   - for each bead in your rows, its row in §4 or §5;
   - §6.2 (the whole-plan ADR screen, which names every stripped ADR);
   - §7.3 and §7.4 (the hand DAG and the population-wide ownership gaps).
2. `planning/reviews/MO/R7_SWEEP_LANE.md`: the Hard rules and Procedure, with `r7` read as `r8`.
3. `planning/reviews/MO/R5_FIX_LANE.md`: the Edits, Repro and Checks rules.
4. Your part files, plus the plan sections each row cites, in a freshly assembled plan.

## 3. Lead decisions (binding; do not re-decide them)

- **D1 (row 6, unknown vs locked verbs).**
  - FFOREST-REF-322 is only for a verb name in a generated locked-name table. The table is built from the
    `registries/verbs.toml` rows above the current milestone ceiling, names only.
  - Every other unknown verb is FFOREST-REF-110.
  - BD-302 builds the table. The §31.9 523 row text and §27/§28 must say the same.
- **D2 (row 16, `contracts` home).**
  - `contracts` stays in `fforest-market`, as the §31.4 atlas has it. Only `woodflow` moves to `fforest-woodflow`
    at M2.
  - K2 order is `market < woodflow`: woodflow may import market, never the reverse.
  - `FixedOutletPrice` stays in `market::contracts`. A woodflow fact that `contracts` needs is referenced through an
    S0 id.
  - If that is infeasible, report the exact type that forces the cycle; do not pick another design.
- **D3 (row 7, the FIA pair crossing).**
  - P3A defines `FMT-FIAPAIR-1` in §14.4 for `FiaPairCorpus` and `FiaHoldoutManifest`, with fields, encoding and a
    golden reader.
  - P5 adds it to the INV-SUB-1 table, row "FIA pair corpus and hold-out manifest | ingest → main |
    FMT-FIAPAIR-1 | P3A §14".
  - P5 also audits every other S0 DTO that is produced in ingest and read in main, and lists it or names its format.
- **D4 (row 13, BD-197).**
  - At M1, BD-197 covers only `not_certified`. "Tight-but-feasible passes" moves to BD-354 (M2), which has the
    M2 row checker.
  - `unmatched_volume` and `stranded_lots` get definitions.
- **D5 (row 10, registration order).**
  - Each verb-registration bead depends only on BD-329 and on the beads that build its family's types. The kernel
    and e2e beads that run the verbs depend on the registration bead.
  - Cross-WP edges still go only to exit beads or named interface beads. Ask the lead in your report for any README
    interface row you need.
- **D5 clarification (lead, after the P2 lane).** The BD-329 edge applies only to families registered at M1 or later.
  An M0 registration bead (BD-070, BD-049, BD-051, BD-289) does not depend on the M1 BD-329, which would pull the
  M0 exits into M1. It still precedes the kernels and e2e beads that run its verbs.
- **D6 (ADR reasons).** Restore one short reason per rejected alternative from `planning/snapshots/plan_after_R5.md`,
  or write one if R5 had none. A Why must give evidence; the 10-word ADR-REG-04 Why is restored.

## 4. Lanes

| Lane | Files you own | Rows (probe §9.2) and extra items | New bead ids |
|---|---|---|---|
| P2 | `plan_parts/P2.md` | 1 (BD-046); 3 (BD-116/BD-289: FMT-BOOTCHAIN-1 in §10.7); 20 (P2's ADRs); `verb.order` ledger bundle and ledger replay (BD-067/BD-068/BD-070) | 840–844 |
| P3A | `plan_parts/P3A.md` | 5, 7 (P3A side, D3), 8, 9, 11, 12, 17; 13 (§16 side, D4); 20 (P3A's ADRs); `verb.order` schedule check (BD-361/BD-364) | 845–854 |
| P3B | `plan_parts/P3B.md` | 10 (BD-199 after BD-196, D5); 13 (BD-197, D4); 16 (§17 side, D2); 20 (P3B's ADRs); `verb.order` plan status (BD-222/BD-404) | 855–859 |
| P3C | `plan_parts/P3C.md` | 10 (BD-805/BD-806, D5); 18; 19; 20 (P3C borderline ADRs); §7.4's §631 kernel owner for BD-513; `verb.order` acct bridge and acct qoe (BD-515/BD-516/BD-806) | 860–864 |
| P4 | `plan_parts/P4.md` | 4 (BD-081/BD-230/BD-245); 6 (P4 side, D1); 15 (BD-400, Clearance, G-COI-ALLOC) | 865–869 |
| P5 | `plan_parts/P5A.md`, `plan_parts/P5B.md` | 2 (BD-096/BD-097, FMT-DIALECT-1 `suppressed`); 6 (§31.9 523 row, D1); 7 (INV-SUB-1 row and the crossing audit, D3); 16 (§31.4/§31.5 side, D2); the pre-existing ADR-SCOPE-03 and ADR-SUB-01 labels; `verb.order` substrate drift (BD-018/BD-019) | 870–874 |
| Lead | `P7_lead.md`, `PH_appendixH_lead.md`, `beads/README.md` | 14 (BD-620 grants, OPEN-PARTNER-1); every App. H row a lane hands off (rows 3, 7, 14, 15); interface rows; §40.8 month-0 clock lag for BD-430 | 875–879 |

- App. H rows and README interface rows are the lead's. Put the exact row text you need in your report's Handoffs
  section; do not edit those files.
- Bead files: `planning/beads/patches_R8_<LANE>.tsv` (columns id, field, old, new, reason) and, only if needed,
  `planning/beads/beads_R8_<LANE>.tsv`.

## 5. Size

Plan prose is 1,203,385 B, 18% above the 1,040,000 B soft cap. Each lane may grow its files by at most +4 KB net.
Pay for any growth by removing duplicated restatements inside your own files (probe §9.2 last row names examples),
keeping one canonical statement. Never cut a requirement, number or fixture.

## 6. Exit

- Every row closed or proven already closed.
- `verify_all` is `VERIFY: clean` with `check_ownership` at 0, including `verb.order`.
- Lane report `planning/reviews/R8_lane_<LANE>.md`: one table row per item with defect, fix, locations, beads and net
  bytes, then Handoffs, then the Checks table.
- Final line exactly `R8 LANE <LANE> DONE planning/reviews/R8_lane_<LANE>.md`.

After every lane is done, the lead applies the handoffs and runs probe R8: the R7 non-passing beads plus a fresh
sample. Beads-level residuals that remain then go into the br conversion's elaboration lanes
(`planning/beads/BR_CONVERSION_PLAN.md` §B3), which check every bead's interfaces again.
