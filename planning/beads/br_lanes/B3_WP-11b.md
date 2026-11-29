# B3 lane WP-11b report

- **Lane:** WP-11b, covering WP-11 at M2 and M3: mills, hazard, obligations, the fsci admission, the risk and schedule verb rows, and the WP-11 exit.
- **Beads:** 23.
- **Requests:** 33 filed in `planning/beads/br_lanes/B3_DECISIONS_WP-11b.tsv`, ids B3D-WP-11b-01..19 and -30..43.
- **Graph changes:** one B3 edge added; no splits, deletions or closures.

## Per-bead table

Edge notation is `child → parent`. "Tests named" counts the distinct test names in the bead's Tests section. Every bead also names its own e2e script, which logs NDJSON with the keys `ts`, `bead`, `step`, `input_sha256`, `expected`, `observed`, `verdict` and `exit_code`. In the OPEN-B3 column, `11b-nn` means B3D-WP-11b-nn, and the other ids are open requests from other lanes, cited rather than duplicated.

| br id | plan id | description bytes | tests named (e2e) | edges added | splits | OPEN-B3 ids |
|---|---|---|---|---|---|---|
| ff-bd-374-bsyj | BD-374 | 19,103 | 23 (`e2e/mill_kiln_envelope.sh`) | none | none | 11b-03, 11b-04, 11b-05, 11b-06 |
| ff-bd-375-6aoj | BD-375 | 15,026 | 19 (`e2e/gate_mill_01.sh`) | none | none | 11b-01, 11b-07; WP-11a-42, -44, -46, -47, -48 |
| ff-bd-376-gato | BD-376 | 12,794 | 21 (`e2e/gate_mill_03.sh`) | none | none | 11b-01, 11b-08; WP-11a-49, -51, -52 |
| ff-bd-377-j6jx | BD-377 | 13,299 | 16 (`e2e/mill_kiln_run.sh`) | none | none | 11b-01, 11b-05, 11b-09; WP-04-17 |
| ff-bd-378-xotf | BD-378 | 10,034 | 11 (`e2e/mill_fs3_universe.sh`) | none | none | 11b-10; WP-04-17 |
| ff-bd-379-54l8 | BD-379 | 8,298 | 12 (`e2e/mill_subexit_m2.sh`) | none | none | 11b-01 |
| ff-bd-380-yu12 | BD-380 | 25,272 | 46 (`e2e/hazard_eventset_m2.sh`) | none | none | 11b-03, 11b-11, 11b-12, 11b-13; WP-04-13, WP-07a-28 |
| ff-bd-381-cclf | BD-381 | 13,299 | 19 (`e2e/risk_cvar.sh`, plan name) | none | none | 11b-03, 11b-14 |
| ff-bd-382-q5k4 | BD-382 | 25,975 | 31 (`e2e/obligations_reqset.sh`) | none | none | 11b-03, 11b-33, 11b-34, 11b-35, 11b-36; WP-07a-37, WP-11a-41 |
| ff-bd-383-7g00 | BD-383 | 8,614 | 9 (`e2e/gate_risk_tail_01.sh`) | none | none | 11b-01, 11b-16 |
| ff-bd-384-eld9 | BD-384 | 10,493 | 14 (`e2e/gate_risk_backbone_01.sh`) | none | none | 11b-01, 11b-17; WP-04-17 |
| ff-bd-385-5a9h | BD-385 | 12,834 | 21 (`e2e/gate_risk_abs_01.sh`) | none | none | 11b-01, 11b-19; WP-11a-56 |
| ff-bd-386-qya6 | BD-386 | 16,296 | 11 (`e2e/gate_obl_01.sh`) | none | none | 11b-01, 11b-38, 11b-39; WP-11a-57, -61 |
| ff-bd-387-569t | BD-387 | 10,285 | 8 (`e2e/gate_obl_02.sh`) | none | none | 11b-01, 11b-35, 11b-39 |
| ff-bd-388-k7uc | BD-388 | 11,072 | 8 (`e2e/gate_obl_03.sh`) | none | none | 11b-01, 11b-33, 11b-40, 11b-41; WP-04-17 |
| ff-bd-389-uq4p | BD-389 | 10,674 | 10 (`e2e/wp11_exit_m2.sh`) | none | none | 11b-01, 11b-17, 11b-38; WP-06a-45, WP-10-04, WP-11a-85 |
| ff-bd-542-vttk | BD-542 | 15,102 | 12 (`e2e/fsci_admission.sh`) | none | none | 11b-42 |
| ff-bd-580-srii | BD-580 | 12,048 | 8 (`e2e/risk_verbs_m2.sh`) | BD-580 → BD-367 (ff-bd-580-srii → ff-bd-367-batz) | none | 11b-02, 11b-14, 11b-15, 11b-18, 11b-32; WP-11a-55 |
| ff-bd-800-j8xu | BD-800 | 15,249 | 9 (`e2e/hazard_unlock_m2.sh`) | none | none | 11b-02, 11b-03, 11b-11, 11b-18 |
| ff-bd-801-cvvp | BD-801 | 22,354 | 7 (`e2e/obligations_unlock.sh`) | none | none | 11b-02, 11b-03, 11b-43; WP-10-08, WP-11a-65 |
| ff-bd-802-a4r5 | BD-802 | 11,610 | 11 (`e2e/obligations_liability.sh`) | none | none | 11b-03, 11b-37 |
| ff-bd-803-hujc | BD-803 | 16,307 | 12 (`e2e/obligations_verbs.sh`) | none | none | 11b-02, 11b-31, 11b-32, 11b-36; WP-09-05, WP-11a-58, WP-11a-65 |
| ff-bd-845-x8aw | BD-845 | 14,683 | 13 (`e2e/schedule_rows.sh`) | none | none | 11b-30, 11b-32; WP-09-05, WP-11a-01, -04, -15, -81 |

### How every bead was applied

- **Command:** `br update --description-file --acceptance-criteria --add-label b3 --no-auto-import --no-auto-flush --json`, passing the arguments as a list.
- **Labels:** all 23 cite OPEN-B3, so all 23 also got the `open-b3` label.
- **Acceptance:** it begins with br's existing acceptance verbatim, followed by "Added by B3:" bullets.
- **Verification:** the stored description and acceptance were read back with `br show`, and both matched the files byte for byte on every bead.

### Edges

- **Added:** one, BD-580 → BD-367.
  - Why: BD-580's `risk absence show` and `risk vintage show` rows list refusals 122, 402, 403 and 491, which only BD-367's survey, guard and render functions raise.
  - Source: the WP-11a handoff, relayed by the lead.
  - Checks before adding: BD-367 does not reach BD-580, both beads are M2, and the edge was not already implied.
  - The reason is written in BD-580's Considerations.
- **Plan edges:** all kept. BD-267 → BD-389 (from WP-07b) is kept.
- **Cycles:** `br dep cycles` reports no cycles.

### Edges rejected because they would make cycles

These are recorded in each bead's Considerations:
- BD-386 → any WP-12 bead (cycles via BD-419 → BD-412 → BD-389 → BD-386). Filed as B3D-WP-11b-38.
- BD-803 → BD-222 (`plan list`); BD-222 already descends from BD-803.

The claim that BD-377 and BD-580 reach the job verbs BD-810 through BD-329 was checked with an ancestor query: both reach it.

### Accepted lead decisions written into beads

These replaced earlier OPEN-B3 citations or added pinned specifics:
- **B3D-WP-00-03** (BD-800): the `active` row, `approval_path`/`approval_sha256`, `boundaries`, and `Main` closure keys.
- **B3D-WP-01a-16** (BD-380, BD-385): the Philox identity tuple bytes.
- **B3D-WP-05a-49** (BD-385, BD-383): the shared SeedRoot domain rule.
- **B3D-WP-01a-53** (BD-385): inclusive q_min, required min_coverage, exact i128 posteriors, and the absence types moved to K0.
- **B3D-WP-05b-13** (BD-382): BD-180's synthetic Sim editions until FMT-REQSET-1 exists.
- **B3D-WP-00-07** (BD-800, BD-580): BD-006 seeds every App. I row at commit 1.
- Also cited where relevant: B3D-WP-02b-11, B3D-WP-00-15, B3D-WP-00-17, B3D-WP-00-20, B3D-WP-01a-54, B3D-WP-01a-61 and B3D-WP-02a-22.

## Handoffs

- **BD-007 owner (WP-02b):** B3D-WP-11b-01 asks for the primary ClaimType and scope string of the nine WP-11b gates that carry none (GATE-RISK-ABS-01 is pinned KnownAnswer). BD-007 seeds them, under B3D-WP-02b-11.
- **BD-006 and refusal-row owners (WP-00):**
  - B3D-WP-11b-18 asks who completes the fix_cmd, retry and docs fields of §21 codes 123, 127, 402 and 403.
  - B3D-WP-11b-36 asks the same for §23 codes 408, 409, 410, 412 and 413. It overlaps B3D-WP-11a-65 for 412, so decide them together.
- **BD-367 owner (WP-11a):** BD-580 now depends on BD-367.
  - GATE-RISK-ABS-01 (BD-385) needs a registered joint-law row for its half-correlated lawful controls. Under B3D-WP-01a-54, production refuses 122 without one (B3D-WP-11a-56).
  - BD-385's stream roster is B3D-WP-11b-19.
- **BD-364 and BD-369 owners (WP-11a):**
  - BD-389 files and verifies the GATE-SCHED-YIELD-01 record but never re-runs it. Which bead runs `xtask gate record` remains B3D-WP-11a-85.
  - BD-845 registers the six schedule rows. Their values are B3D-WP-11b-30, and the `schedule yield` latency is B3D-WP-11a-81.
- **BD-368 owner (WP-11a):** BD-803's `obligations transition` follows B3D-WP-11a-58, the VerifiedHumanAct scope and role table. BD-801 only checks the S0 `PlanLineStaleNotice` placement; no bead builds the DTO yet (B3D-WP-11a-65).
- **WP-12 (BD-412, GATE-EFFECT-01):** GATE-OBL-01's race and FA-Sent fence arms cannot depend on WP-12 effects without a cycle (B3D-WP-11b-38). The recommendation is to run them on BD-368's frozen epoch projection, and leave the effect-side proof to BD-412.
- **WP-09 (BD-300, BD-302, BD-497):**
  - B3D-WP-11b-32 asks what "MCP parity pass" means for the M2 rows of BD-580, BD-803 and BD-845, when GATE-PARITY-01's MCP arm is M3.
  - The row-value answers to B3D-WP-09-05, -07 and -15 govern these rows' fields.
- **WP-15 (BD-804, BD-474, BD-475):** the `risk` MCP cluster packing changes when the three M3 rows land. Under B3D-WP-00-20, BD-804 updates BD-580's rows in the same commit.
- **Hazard maintainer (OPEN-RISK-1, OPEN-RISK-7):**
  - BD-380's damage laws (B3D-WP-11b-12) and event-set details (-13) are recommended to live on the OPEN-RISK-7 card.
  - If that card misses M2 while KILL-RISK-BACKBONE does not fire, GATE-RISK-BACKBONE-01 stays Pending and BD-389 cannot close (B3D-WP-11b-17, milestone; recommended: a predeclared NotApplicable).
- **Mill fixture authors (BD-371, BD-372, BD-373):** GATE-MILL-01 and -03 freeze fixture digests only after B3D-WP-11a-42, -47, -48 and -52 and B3D-WP-11b-07 and -08 are ratified.
- **Assembled plan text:** plan_now.md still shows the pre-B3D-WP-00-17 P-7 text and the inline-table §29.4 example. The beads cite the lead decisions, B3D-WP-00-17 and B3D-WP-00-20, rather than that text.

## br_check result

Run after `br sync --flush-only --json`, which reported 639 issues, 2,708 dependencies, errors [] and 33 dirty cleared:

```
python3 -I planning/tools/br_check.py --workspace . --phase B3 --out $BUILD_SSD/tmp/brconv/b3/WP-11b/check.md
br_check: problems=381 (structure 381); issues=639 tasks=618 plan_beads=618 phase=B3
```

- **This lane:** 0 problems on any of the 23 WP-11b beads.
- **Other problems:** all 381 are structure findings on beads other lanes have not yet elaborated (for example ff-bd-390-xzmz onward).
- **Graph:** no fidelity, graph or cycle findings.
