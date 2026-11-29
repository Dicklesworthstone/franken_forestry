# B3 lane WP-15b report

Lane WP-15b (WP-15, M3) covers 17 beads: BD-488…BD-499, BD-543, BD-544, BD-582, BD-804 and BD-805.

- I wrote BD-494…BD-499, BD-543, BD-544, BD-582, BD-804 and BD-805 myself.
- The lane's one fork sub-agent wrote BD-488…BD-493 (field), and I checked them.

All 17 beads meet the B3 format:

- the nine headings, in order;
- the plan done_when as the verbatim acceptance prefix, followed by an "Added by B3" list;
- the plan_final sha256 in Provenance;
- labels `b3` and `open-b3` (every bead has an open request); gate beads keep `gate`, and BD-499 keeps `milestone-exit` and `wp-exit`.

Scratch files are in `$BUILD_SSD/tmp/brconv/b3/WP-15b/`: `<plan-id>.md`, `<plan-id>.add.txt`, `reqs/`, `scripts/` and `check.md`.

The decisions TSV is `planning/beads/br_lanes/B3_DECISIONS_WP-15b.tsv`. It has 29 rows:

- B3D-WP-15b-01…20, filed by me;
- B3D-WP-15b-50…58, filed by the fork.

There are no splits. Two edges were added. `br dep cycles` reports 0.

## Beads

"Tests named" counts the named unit, property and metamorphic tests, plus the e2e script (each script logs NDJSON with exactly ts, bead, step, input_sha256, expected, observed, verdict, exit_code). The OPEN-B3 column lists requests filed by this lane; each bead's Considerations also lists the requests it cites from other lanes.

| br id | plan id | description bytes | tests named | edges added | splits | OPEN-B3 ids filed (B3D-WP-15b-) |
|---|---|---|---|---|---|---|
| ff-bd-488-fuzi | BD-488 | 28,391 | 23 + `e2e/field_reconcile.sh` | — | — | 50, 51, 52 |
| ff-bd-489-0ugk | BD-489 | 21,200 | 22 + `e2e/field_contractors.sh` | — | — | 53, 54 |
| ff-bd-490-ldkq | BD-490 | 15,898 | 9 + `e2e/gate_field_01.sh` | — | — | 55, 56 |
| ff-bd-491-25fs | BD-491 | 11,940 | 8 + `e2e/gate_field_02.sh` | — | — | 50, 55 |
| ff-bd-492-3f7q | BD-492 | 14,284 | 10 + `e2e/gate_field_03.sh` | — | — | 55, 57 |
| ff-bd-493-pnzl | BD-493 | 16,821 | 17 + `e2e/field_sends.sh` | — | — | 58 |
| ff-bd-494-iqye | BD-494 | 20,494 | 16 + `e2e/m3_kills_bets.sh` | — | — | 11, 12, 13 |
| ff-bd-495-vtn3 | BD-495 | 20,931 | 15 + `e2e/gate_fcst_03.sh` | — | — | 10 |
| ff-bd-496-2ii4 | BD-496 | 26,389 | 14 + `e2e/agent01_m3.sh` | → BD-497 | — | 09 |
| ff-bd-497-biuk | BD-497 | 19,389 | 16 + `e2e/gate_parity_m3.sh` | → BD-804 | — | 07, 08 |
| ff-bd-498-z3go | BD-498 | 20,619 | 12 + `e2e/gate_seal_m3.sh` | — | — | 06 |
| ff-bd-499-hfp5 | BD-499 | 29,550 | 19 + `e2e/m3_close.sh` | — | — | 16, 17, 18, 19 (cites 08) |
| ff-bd-543-debo | BD-543 | 15,605 | 11 + `e2e/fs2_mvc1_corpus.sh` | — | — | 14 |
| ff-bd-544-gfn2 | BD-544 | 15,092 | 15 + `e2e/bench_pnwbc.sh` | — | — | 15 |
| ff-bd-582-2uw6 | BD-582 | 24,961 | 14 + `e2e/carbon_verbs.sh` | — | — | 01, 20 |
| ff-bd-804-ks5u | BD-804 | 18,932 | 11 + `e2e/risk_verbs_m3.sh` | — | — | 02, 03, 20 |
| ff-bd-805-8lpg | BD-805 | 26,410 | 14 + `e2e/field_verbs.sh` | — | — | 04, 05, 20 |

### Edges added (same WP)

- ff-bd-497-biuk → ff-bd-804-ks5u (BD-497 depends on BD-804). Reason: GATE-PARITY-01's M3 arm must cover "every M3 verb", and BD-804 registers the M3 risk rows.
- ff-bd-496-2ii4 → ff-bd-497-biuk (BD-496 depends on BD-497). Reason: §29.14 says MCP parity waits on GATE-PARITY-01, so the GATE-AGENT-01 MCP arm runs after the parity record.

### BD-499 (M3 exit)

BD-499's acceptance lists every M3 exit criterion the plan names:

- **Exit gates (13, §40.5):**
  - GATE-WOOD-02.
  - GATE-MILL-02, or its KILL-MILL-1 fallback.
  - GATE-AGENT-01 and GATE-PARITY-01, re-run on the M3 surface.
  - GATE-CARB-01, as a Pass or as a Fail with KILL-CARB-RENDER (render stays 125).
  - GATE-CARB-02, checked separately.
  - GATE-CARB-03, required.
  - GATE-SOV-01.
  - GATE-FIELD-01/02/03, on frozen synthetic fixtures.
  - GATE-SEAL-01, re-run.
  - GATE-SLICE-01 v2 on FS-2.
- **Disposition reports (3):** GATE-FCST-03, GATE-REVIEW-01 in Sim and GATE-OPEX-01. Their ceilings need their own Passes.
- **Receipt gating:** receipts wait on the SEAL-01 M3 Pass.
- **Aliases and conditionals:**
  - the GATE-FIELD-04 alias, with BD-493's NDJSON digest;
  - the GATE-PARITY-01 verbs.toml digest at the exit commit;
  - the conditional GATE-WOOD-05/04/03, which close NotApplicable citing BD-216.
- **Kills (all 15 §37 M3 checked-at):** KILL-OPEX-1, KILL-CLAIM-1, KILL-UNIT-1, KILL-WOOD-1, KILL-MILL-1, KILL-MILL-2, KILL-RISK-PHYS, KILL-CARB-CFBRANCH, KILL-CARB-RENDER, KILL-GYM-SEAL, KILL-AUTH-RATIFY, KILL-AUTH-DECOMP, KILL-SURF-ERGO, KILL-DATA-02 and KILL-DATA-03.
- **Bets (11 M3):** BET-3, BET-8, BET-FCST-1, BET-LB-1 (FS-2 trial), BET-GROW-6, BET-RISK-1, BET-RISK-2, BET-CARB-1, BET-CARB-2, BET-OBL-1 and BET-AUTH-3.
- **FS-2 dispositions:** the BD-543, BD-544 and BD-470 dispositions.
- **Ceilings and flags:**
  - the §40.7 M3 ceiling rows;
  - all six no-claim flags false, with `carbon_verification_claim` false;
  - OPEN-FIELD-2's status.
- **Closure mechanics:**
  - run ownership: all 16 M3 runs are in BD-499's ancestry and none is in BD-348's, checked with `br dep tree`;
  - `xtask gate closure --milestone M3` lists every run as closed;
  - `xtask check-close-reasons` passes.

## Handoffs

### Requests filed by this lane (all with the lead)

- B3D-WP-15b-01, -02, -04 (unpinned): the FMT-VERBS-1 values the plan does not give for the carbon (BD-582), risk (BD-804) and field (BD-805) rows.
- B3D-WP-15b-03 (unpinned): the `risk contrast` row if KILL-RISK-PHYS fires (BD-804, BD-474).
- B3D-WP-15b-05 (contradiction): BD-805's "five rows … contractor show|verify" against §24.6's `contractor register` and one row per leaf. This touches BD-489.
- B3D-WP-15b-06 (unpinned): the GATE-SEAL-01 M3 attack rows for the carbon branch harness, and who adds them (BD-498, BD-479). This is for WP-15a and WP-07.
- B3D-WP-15b-07 (unpinned): the GATE-PARITY-01 M3 fixtures and comparison rule (BD-497).
- B3D-WP-15b-08 (producer): M3 rows outside BD-497's ancestry, such as BD-217's conditional woodflow rows (WP-06). The recommendation is a digest check in BD-499 and no edge.
- B3D-WP-15b-09 (unpinned): who seals JT-M3-FS2, and the M3 variant fill (BD-496, BD-313 in WP-09).
- B3D-WP-15b-10 (unpinned): GATE-FCST-03's ClaimType, scope, applicability and null generator (BD-495, BD-526 in WP-16).
- B3D-WP-15b-11 (contradiction): armed-kill assessments must ride in BD-482's and BD-483's records (LEAD DECISION B3D-WP-06b-01), but BD-494 evaluates those kills after the records exist. This is for WP-15a.
- B3D-WP-15b-12 (milestone): the FS-3 legs of BET-RISK-2 and BET-CARB-2 at M3 (BD-494).
- B3D-WP-15b-13 (unpinned): the case generators for the five M3 bets (BD-494).
- B3D-WP-15b-14 (unpinned): BD-543's seed, masks and scoped-hold form (BD-470 in WP-15a).
- B3D-WP-15b-15 (layer): `run_pnwbc_bench` is K4 with no I/O. The open points are its input path, report semantics, Variant values and allowlist kind (BD-544, BD-470).
- B3D-WP-15b-16 (producer): no M3 bead records KILL-DATA-02 or KILL-DATA-03 (BD-499, BD-112, BD-118 in WP-03). The same gap is open as B3D-WP-10-07 for M1 and B3D-WP-10-09 for M2.
- B3D-WP-15b-17 (unowned): the OPEN-GYM-14 registered reference policy, a §40.5 M3 deliverable. The recommendation is that BD-479 (WP-15a) registers it.
- B3D-WP-15b-18 (milestone): whether the M3 exit records each M3-due OPEN item's status (§39.1).
- B3D-WP-15b-19 (milestone): the M4 unlock, and the M3 close ADR that the M4 allowlist row cites (BD-499, BD-529 in WP-16). Related: B3D-WP-10-08.
- B3D-WP-15b-20 (contradiction): LEAD DECISION B3D-WP-09-10 makes the registering bead write each adapter, but the library functions land after BD-582, BD-804 and BD-805, in beads that are not their ancestors:
  - carbon: BD-477, BD-478, BD-480 and BD-481 (WP-15a);
  - risk: BD-474 and BD-475 (WP-15a);
  - field: BD-487, plus BD-488, BD-489 and BD-493 in this lane.

  The lead may also want this ruled for WP-09.
- B3D-WP-15b-50…58 (from the fork):
  - 50: field bias model and design (BD-488, BD-491);
  - 51: exclusive-origin and physical-composition hypotheses (BD-488);
  - 52: DepletionEpoch persistence and the reconcile chain (BD-488);
  - 53: FMT-CONTRACTOR-1 persistence and capacity (BD-489);
  - 54: producer: no bead writes a FieldPrescription (BD-489). If option (a) is accepted, BD-805 adds a `field rx put` row; BD-805 notes this;
  - 55: ClaimTypes for GATE-FIELD-01/02/03;
  - 56: the GATE-FIELD-01 fuzz corpus;
  - 57: producer: the GATE-FIELD-03 batch source (BD-492);
  - 58: GATE-FIELD-04 alias evidence (BD-493, cited by BD-499).

### Requests to other WPs and the lead

- **WP-15a:**
  - BD-479 for 15b-06, 15b-17 and the reference policy;
  - BD-482 and BD-483 for 15b-11 (where the kill assessments live);
  - BD-470 for 15b-14 and 15b-15;
  - BD-474 for 15b-03.
- **WP-15a, cited open items this lane depends on:**
  - B3D-WP-15a-02 and -03: BD-543's FMT-LB-1 owner and basket contents;
  - B3D-WP-15a-70: the GATE-CARB-02 verdict, which BD-499 needs;
  - B3D-WP-15a-56: carbon handler ownership, for BD-582;
  - B3D-WP-15a-20: the frozen field fixtures, for BD-488, BD-490 and BD-805;
  - B3D-WP-15a-14: the insurance retention type, for BD-804.
- **WP-06:** BD-217's conditional woodflow rows under GATE-PARITY-01 M3 (15b-08). BD-227 is bound by BD-499 under LEAD DECISION B3D-WP-06b-01; that is already folded.
- **WP-09:**
  - BD-313 for the JT-M3-FS2 sealer (15b-09);
  - the adapter-ownership conflict in 15b-20.
- **WP-12:** BD-412 (GATE-EFFECT-01). BD-493 reads its single M2 record for the GATE-FIELD-04 alias (15b-58). Related: B3D-WP-12-52 and B3D-WP-12-03 (the M2/M3 field split with BD-402).
- **WP-05:** BD-164. BD-488 maps DepletionEpochs to K1 `HarvestBooking` rows; this is folded as LEAD DECISION B3D-WP-05a-82.
- **WP-16:**
  - BD-511 consumes BD-488's depletion epochs at M4;
  - BD-526 for 15b-10;
  - BD-529 for 15b-19.
- **WP-03:** BD-112 and BD-118 for 15b-16.
- **Lead:**
  - 15b-17, 15b-18 and 15b-19 (BD-499's milestone gaps);
  - 15b-20 (adapters).
- **Routed rows for this lane in `ROUTED.tsv`.** All five are folded into the beads and are still `pending` in ROUTED.tsv, which this lane does not edit:
  - BD-488 / B3D-WP-05a-82;
  - BD-499 / B3D-WP-06b-01;
  - BD-496 / B3D-WP-09-38;
  - BD-496 / B3D-WP-09-39;
  - BD-498 / B3D-WP-00F-a.

  The lead may want to run `b3_route.py --done WP-15b`.
- **Decisions folded late.** Entries that became decided during the lane were folded as LEAD DECISION:
  - B3D-WP-09-10 into BD-582, BD-804 and BD-805;
  - B3D-WP-09-16 and -23 into BD-497;
  - B3D-WP-09-36, -38, -39 and -40 into BD-496;
  - B3D-WP-03-52 into BD-495;
  - B3D-WP-00F-a into BD-498.

## br_check

`python3 -I planning/tools/br_check.py --workspace . --phase B3 --out $BUILD_SSD/tmp/brconv/b3/WP-15b/check.md` reports:

- problems=163 (structure 163), issues=639, tasks=618, plan_beads=618, phase=B3;
- **0 problems on this lane's 17 beads**.

Two "pointer instead of content" findings on BD-496 and BD-805 were fixed in this lane. The 163 remaining problems are on beads outside this lane (unelaborated skeletons such as ff-bd-751-gf11, ff-bd-806-fo9p, ff-bd-860-a9w8 and ff-bd-895-4ew6).

The final checks were:

- `br dep cycles`: no cycles;
- `br sync --flush-only --json`: success, no errors.
