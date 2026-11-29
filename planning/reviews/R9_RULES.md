# Round 9: close the 23 cross-part seams that probe R8 routed (lead, 2026-11-29)

## 1. Why

Probe R8 (`planning/reviews/VALIDATION_PROBE_R8.md`) graded the plan after round 8:
- **Plan text is steady.** Word churn is 0.015 and no section is at or above 0.15.
- **Fresh beads pass at 7/20 (35%), with 3 No.** The verdict is **not converging**.

Round 8 closed every row it was given. Each fresh draw, however, finds new section-level seams at about the same
rate. The classes, in order of size:
1. engines, data sources, fallbacks and formats with no owner;
2. contradictions between sections, or between a bead row and its section;
3. repair seams, where a fix adds a consumer requirement but never extends the producer;
4. milestone or layer inversions;
5. WP-20 research beads specified only by a §5.3 table sentence.

Round 9 closes the 23 routed rows of probe §9.3. Rows that span parts are decided below so that no lane has to
negotiate them. Round 9 also adds one rule, D0, aimed at class 3.

## 2. Inputs (read in this order)

1. `VALIDATION_PROBE_R8.md`:
   - §9.3, the routing table, with the full Fix column;
   - §9.2, the defect classification;
   - for each bead in your rows, its row in §4 or §5;
   - §7.3, the hand DAG.
2. `planning/reviews/MO/R7_SWEEP_LANE.md`: the Hard rules and Procedure, with `r7` read as `r9`.
3. `planning/reviews/MO/R5_FIX_LANE.md`: the Edits, Repro and Checks rules.
4. Your part files, plus the plan sections each row cites, in a freshly assembled plan
   (`python3 -I planning/tools/assemble_plan.py --out <your scratch>/plan.md`).

## 3. Lead decisions (binding; do not re-decide them)

- **D0 (producer-side rule, every lane).** Any fix that adds a requirement on a type, format, verb, engine, fixture
  or data source must also do one of two things:
  - extend the producer, in the same lane;
  - write the exact producer text the owning part needs into your report's Handoffs.

  Your report lists every requirement you add, each with its producer location. A requirement without a producer
  is a defect, the same as the ones you are fixing.
- **D1 (row 5, sealed replay).**
  - Sealed replay is an in-service path.
  - §27.7's sealer socket keeps exactly four calls, and `BD-865`'s frames are unchanged.
  - Replay reports only match, or 219, through `status`.
  - P2 rewrites §12.6 to say this; P4 makes §27.7 agree.
- **D2 (row 2, the snapshot event and its witness).**
  - The snapshot event is a named `RecordKind` variant in §12.4. P2 gives its name, cell and body.
  - Ingest cannot reach the ledger, so ingest emits only the FMT-SNAP-1 digest. Main computes the witness at import
    over that digest; this main-side record is `FMT-WITNESS-1`.
  - P5B states the ingest side, and P5A keeps the §30.5 closure row consistent with it.
  - P2 types `Snapshot.witness` as that record.
- **D3 (row 3, `BD-116`).**
  - P2 writes the byte-level encoding of FMT-FCST-1 and FMT-FCST-2 once, in §10.6: the P-8 JSON forms of
    `Representation`, `Support`, `ScoringRule`, `Principal`, `SegmentKey`, `Interval<ForestTime>` and `Ratio`, plus
    the enum tag shape.
  - `Ratio` gets one form, used everywhere.
  - FMT-BOOTCHAIN-1 cites §10.6.
  - Fix the DAG so that no bead consumes the codec before the bead that builds it (`BD-277`).
- **D4 (row 3, `BD-113`, the KILL-SUB-FSQL fallback).**
  - The fallback gets its own bead (P5A, ids 905–909): sqlite3 export to CSV or NDJSON through quarantine,
    `Transferred`.
  - Scope: user tables only; `sqlite_*` and GeoPackage R-tree shadow tables are excluded.
  - Extraction: `quote()` or hex, exact for REAL.
  - P5A names the owner of the sqlite3 FF-ORA pin. P5B fixes the 553 row.
  - PL states in §36.1/§37 that a KILL-SUB-FSQL Fail closes only when the fallback bead passes.
- **D5 (row 9, `BD-157`).**
  - The M0 gate times c_buck and t_table on the X-B2-1 synthetic K1 kernel at M0, and says so.
  - The M1 KILL-GROW-COST evaluation gets an M1 owner bead (P3A). P3B §17.4 agrees.
- **D6 (row 12, `BD-691`).**
  - `FuelTreatment` is an `experimental/` type owned by the WP-20 bead, with no FMT-REGIME-1 change. `BD-180`'s
    frozen enum is untouched.
  - The crew is an S0 id, not `ResourceId`.
  - `BD-691` depends on `BD-499`.
  - P3C writes the fuel-stratum state, transition and decay in §21.5, or scopes `BD-691` to a stated subset.
  - Every fixture gets an expected sign or interval.
  - P3B §16.4 and PL §5.3 agree.
- **D7 (row 13, `BD-260`).**
  - `BD-292`, the freeze, becomes an ancestor of `BD-260`.
  - P2 types the three challenges in §10.9 (variant, magnitude, node, duration). P2 also specifies the
    single-global-posterior foil and the quantity scored at J, each with an owner bead.
  - P4 §27.20 agrees.
- **D8 (row 14, `BD-502`).**
  - `BD-502` asserts the manifest at the pinned FA commit `b91345bc…`. It does no re-pin.
  - Any later re-pin is a separate step through GATE-SUB-02.
  - P5A §34.2 and P3C §25.1 agree.
- **D9 (row 15, `BD-467`).**
  - The worker emits a claim table in a new format, which P5A names; main compares it with the forestry side.
  - P5A adds the INV-SUB-1 row, defines the store query, and defines equality: tolerance plus unit mapping, or
    bitwise, stated per field.
  - Remove or replace the unrelated `BD-781` edge.
- **D10 (row 17, `BD-638`).**
  - P3A extends `VoiProblem` in §14.8 to a measurement set with a budget and two-stage acquisition.
  - The exact oracle is enumeration with App. D.9's EVSI. P3A pins the fixtures and registers the mill-scale repair.
  - `BD-638` depends on `BD-348`. PL's §5.3 row agrees.
- **D11 (row 18, `BD-214`).**
  - P3B writes the product-mix bridge in §17.5: weights, delivered-only selection, haul netting and the miss rule.
  - P5B gives REIT-MACRO-CHECK a capture bead (FMT-SNAP-1, ids 905–909) that is an ancestor of `BD-214`.
- **D12 (row 21, the outcome container).**
  - `programs.toml` gets an `[[outcome]]` record with fields program, experiment, outcome and evidence ref.
  - PL writes it in §36.1 and §5.3. The lead adds any App. H row.
- **D13 (row 22, `BD-639`).**
  - `BD-639` becomes a specification bead. Its done_when is a reviewed spec of the game, allocation rule,
    constraints, failure model, fixture world and pass test.
  - Program D has no build bead until that spec passes.
- **D14 (row 1, `BD-623`).**
  - `partners.toml` gets `dependents = []`, the bead or capability ids that wait on the agreement. The lead edits
    H.1.
  - The planted late-agreement fixture moves into `BD-620` (M0).
  - PL places the clock at one milestone, consistent with `BD-623`'s ancestry, and states it once in §40.2 and §40.8.
  - PL defines "late" in schedule units.

## 4. Lanes

| Lane | Files you own | Rows (probe §9.3) | New bead ids |
|---|---|---|---|
| P2 | `plan_parts/P2.md` | 2 (§12.4, D2), 3 (`BD-116`, D3), 5 (§12.6, D1), 13 (§10.9, D7) | 880–884 |
| P3A | `plan_parts/P3A.md` | 7 (`BD-163`), 8 (`BD-168`), 9 (`BD-157`, D5), 9 (`BD-169`), 11 (`BD-173`), 12 (§15.4 side, D6), 17 (§14.8, D10), 19 (`BD-470`) | 885–894 |
| P3BC | `plan_parts/P3B.md`, `plan_parts/P3C.md` | 9 (§17.4 side), 12 (§16.4 and §21.5, D6), 14 (§25.1 side, D8), 18 (§17.5, D11), 20 (`BD-474`) | 895–899 |
| P4 | `plan_parts/P4.md` | 5 (§27.7 side, D1), 6 (`BD-081` request key), 13 (§27.20 side), 16 (`BD-400`), 23 (ADR-AUTH-01/09/12 reasons) | 900–904 |
| P5 | `plan_parts/P5A.md`, `plan_parts/P5B.md` | 2 (D2 ingest and closure sides), 3 (`BD-113`, D4), 14 (§34.2, D8), 15 (`BD-467`, D9), 18 (REIT-MACRO-CHECK capture, D11), 23 (ADR-SUB-01's second reason) | 905–909 |
| PL | `plan_parts/P01_lead.md`, `plan_parts/P6_lead.md`, `plan_parts/P7_lead.md` | 1 (`BD-623`, D14), 3 (§36.1/§37 side of D4), 12 (§5.3 side, D6), 17 (§5.3 side, D10), 21 (D12), 22 (`BD-639`, D13) | 910–914 |
| Lead | `PH_appendixH_lead.md`, `beads/README.md`, `planning/tools/` | App. H rows the lanes hand off; README interface rows; the three checker rules in probe §7.3 | 915–919 |

- App. H rows and README interface rows are the lead's. Put the exact row text you need in your report's Handoffs
  section; do not edit those files.
- Bead files:
  - `planning/beads/patches_R9_<LANE>.tsv`, with header `id field old new reason`;
  - only if needed, `planning/beads/beads_R9_<LANE>.tsv`, with header `id wp title depends done_when`.

  The assembler refuses a file without its header. A done_when is at most 800 characters, counted on the unquoted
  value.
- Edit only your own files. Use exact-match replacement on your own part file; never rewrite another lane's file.

## 5. Size

Plan prose is 1,224,194 B, 17.7% above the 1,040,000 B soft cap. Each lane may grow its files by at most +3 KB net.
Pay for growth by removing duplicated restatements inside your own files, keeping one canonical statement. Never
cut a requirement, number or fixture. Report bytes before and after.

## 6. Exit

- Every row is closed, or proven already closed, and every D0 requirement has its producer.
- `python3 -I planning/tools/verify_all.py --out-dir $BUILD_SSD/tmp/r9_<LANE>/verify` ends with
  `VERIFY: clean`.
- The lane report is `planning/reviews/R9_lane_<LANE>.md`. It contains, in order:
  1. one table row per item: defect, fix, locations, beads and net bytes;
  2. the D0 requirement and producer list;
  3. Handoffs;
  4. the Checks table.
- The report's final line is exactly `R9 LANE <LANE> DONE planning/reviews/R9_lane_<LANE>.md`.
