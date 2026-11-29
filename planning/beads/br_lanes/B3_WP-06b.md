# B3 lane WP-06b report

- **Lane:** WP-06b, the second half of WP-06 (woodflow, wood-basket market and value). It covers:
  - comps and returns;
  - KILL-WOOD-2 and the REIT-MACRO-CHECK capture;
  - the D-12 offer, quote and dispatch chain (GATE-WOOD-05, -04 and -03);
  - dispatch escalation;
  - DecisionCards, the VOI engine and the measurement portfolio;
  - Operating Plans;
  - GATE-DEC-01/02/03 and GATE-GROW-VOI-01;
  - KILL-WOOD-1 and the KILL-GROW-COST M1 evaluation;
  - the kpis and products registries;
  - the WP-06 M2 sub-exit and the WP-06 exit.
- **Beads:** 23: BD-213 through BD-229, BD-583, BD-701, BD-703, BD-886, BD-887 and BD-907. WP-06a owns BD-190 to
  BD-212, and none of those beads was edited.
- **Plan:** `planning/snapshots/plan_final.md`, sha256 80d74cffead2d72132e3b0232f2f38863161f804b4b7ab445be6df5218b76523.
- **Scratch:** `$BUILD_SSD/tmp/brconv/b3/WP-06b/`. It holds:
  - the descriptions `<plan-id>.md` and the built acceptance files `acc/<plan-id>.acc.txt`;
  - the scripts `assemble.py`, `apply.py`, `decisions.py`, `reach.py` and `mycheck.py`;
  - the before-images `shows/<plan-id>.before.json` and the verbatim acceptance texts `verb/`;
  - `apply.log`, `edges.log`, `cites.json` and `check.md`.
- **Decision requests:** `planning/beads/br_lanes/B3_DECISIONS_WP-06b.tsv`, 19 rows (B3D-WP-06b-01 to -19), 9
  fields each.

## How the beads were applied

1. **Write.** Each description was written with the nine template headings in order.
2. **Validate.** `assemble.py` checked every description for:
   - the heading order;
   - the Acceptance section starting with the bead's br acceptance text verbatim, which contains the
     `planning/beads/beads.tsv` done_when;
   - no `see/per/as in/cf. §` pointer outside Provenance;
   - size between 1,500 and 40,000 bytes;
   - every `OPEN-B3` id being a row of this lane's TSV whose `beads` list matches the beads that cite it.

   It then built `acc/<id>.acc.txt` as the done_when, a blank line, `Added acceptance (B3):`, and single-line
   bullets.
3. **Apply.** `apply.py` ran `br update <id> --description-file … --acceptance-criteria … --add-label b3
   [--add-label open-b3] --no-auto-import --no-auto-flush --json` with argument lists, retrying on lock. All 23
   updates returned rc 0. The descriptions read back from br match the files byte for byte.

No bead was split.

## Beads

| br id | plan id | desc bytes | tests named (e2e script) | edges added | splits | OPEN-B3 |
|---|---|---|---|---|---|---|
| ff-bd-213-fljz | BD-213 | 18119 | 14 (`e2e/value_decompose.sh`) | — | — | 03, 18 |
| ff-bd-214-lvc8 | BD-214 | 12275 | 10 (`e2e/kill_wood_2.sh`) | — | — | 01, 02 |
| ff-bd-215-ysm9 | BD-215 | 15478 | 20 (`e2e/offer_admission.sh`) | — | — | — |
| ff-bd-216-dp4e | BD-216 | 10442 | 7 (`e2e/gate_wood_05.sh`) | — | — | 01, 09, 10 |
| ff-bd-217-vh1q | BD-217 | 15000 | 21 (`e2e/woodflow_quote_reserve.sh`) | — | — | 09, 10, 13 |
| ff-bd-218-eb1h | BD-218 | 8105 | 6 (`e2e/gate_wood_04.sh`) | — | — | 08, 10 |
| ff-bd-219-wzs7 | BD-219 | 10119 | 9 (`e2e/gate_wood_03.sh`) | → ff-bd-439-oyv4 (BD-439) | — | 09, 10 |
| ff-bd-220-j407 | BD-220 | 18029 | 23 (`e2e/decision_cards.sh`) | — | — | 19 |
| ff-bd-221-mc6v | BD-221 | 14025 | 25 (`e2e/decision_voi.sh`) | — | — | 04, 19 |
| ff-bd-222-202i | BD-222 | 15105 | 13 (`e2e/plan_verbs.sh`) | → ff-bd-389-uq4p (BD-389) | — | 16 |
| ff-bd-223-ryc5 | BD-223 | 8763 | 9 (`e2e/gate_dec_02.sh`) | — | — | 04 |
| ff-bd-224-ocs3 | BD-224 | 6713 | 5 (`e2e/gate_dec_03.sh`) | — | — | 05 |
| ff-bd-225-nrv8 | BD-225 | 10795 | 8 (`e2e/gate_dec_01.sh`) | — | — | 01, 06 |
| ff-bd-226-eapz | BD-226 | 7631 | xtask checks only (`e2e/wp06_m2_subexit.sh`) | — | — | 01 |
| ff-bd-227-xwqn | BD-227 | 6957 | 7 (`e2e/kill_wood_1.sh`) | — | — | 01, 07 |
| ff-bd-228-kpfe | BD-228 | 10060 | 9 (`e2e/gate_grow_voi_01.sh`) | — | — | — |
| ff-bd-229-bc0v | BD-229 | 10517 | xtask checks only (`e2e/wp06_exit.sh`) | — | — | 11, 12, 18 |
| ff-bd-583-iq93 | BD-583 | 8943 | 12 (`e2e/kpis_registry.sh`) | — | — | 11 |
| ff-bd-701-0b5t | BD-701 | 9284 | 13 (`e2e/dispatch_escalation.sh`) | — | — | 13 |
| ff-bd-703-69nn | BD-703 | 10158 | 10 (`e2e/products_registry.sh`) | — | — | 12 |
| ff-bd-886-1b0y | BD-886 | 11652 | 5 (`e2e/kill_grow_cost_m1.sh`) | — | — | 01, 14 |
| ff-bd-887-o361 | BD-887 | 13552 | 10 (`e2e/voi_portfolio.sh`) | — | — | 17 |
| ff-bd-907-tsp9 | BD-907 | 14798 | 9 (`e2e/reit_macro_check.sh`) | → ff-bd-299-tion (BD-299) | — | 15 |

How to read the table:

- **OPEN-B3** gives the B3D-WP-06b-NN suffix. Every bead with an OPEN-B3 line carries the label `open-b3`, and all 23
  carry `b3`.
- **tests named** counts the named unit and property tests.
- Every e2e script logs JSON lines (`ts`, `bead`, `step`, `input_sha256`, `expected`, `observed`, `verdict`,
  `exit_code`) to `e2e/logs/<name>.jsonl`, run with `bash e2e/<name>.sh`.

### Arithmetic re-derived while writing

Each of these was checked in exact rationals:

| Item | Result |
|---|---|
| BD-214 bridge KA | C_top = [$9, $12]/t; a $10 prior holds and a $6.50 prior fires |
| GATE-WOOD-03 OC | 0.970 / 0.042 / 0.264; CP(3/24) = 29.2% |
| GATE-DEC-01 OC | 0.968 / 0.127 / 0.034; CP(4/36) = 23.6% |
| GATE-WOOD-01 | CP(0/36) = 8.0% |
| GATE-DEC-02 decoy regrets | reserve 7 → all-weather 48 |
| P1–P6 portfolio nets | 30, 6, 14, 26, 70, 9 |
| P6 EVSIs | 15 vs 23/5 |
| KA-6 closed form | 119.683 (the contradiction is B3D-WP-06b-04) |

For BD-886, W_request = 291.84e9·c_rec + 16.815e9·c_buck core-s.

- W is 17.448 core-h at c_rec = 100 ns and 33.66 core-h at 300 ns.
- The cap "before rounding" is 2 × 13.6167 = 27.2333 core-h, or 98,040 s. §27.20 says "2× its 13.62 core-h
  physics".
- That cap gives c_rec > 220.7031 ns (d = 0.10) and 234.7604 ns (d = 0.05). These match §14.8's 220.7 and 234.8.
- The printed 27.23 cap gives 220.66 and 234.72 instead. The bead and its test pin the unrounded cap
  (`r4_p3a_checks.py`, lines 215–264).

## Decision requests (summary)

| req | beads | kind | topic |
|---|---|---|---|
| 01 | BD-214, 216, 225, 226, 227, 886 | unpinned | Format, home and close reason for decision entries that no gate run arms: KILL-WOOD-2, KILL-WOOD-1, the KILL-GROW-COST M1 evaluation, BET-DEC-1 and the OPEN-WOOD-1 decision. Same family as B3D-WP-02a-16. |
| 02 | BD-214 | unpinned | 10-K bridge details: the S_p series, product map, per-product prior, H endpoints, filing-year unit, band edges and fallback width |
| 03 | BD-213 | unpinned | Comps and returns details: cost view, operating_yield/appreciation inputs, flat-price/capital-call/partial-sale/multi-root KA numbers, exposure/tenure/mix/terms fields, unit_val_k sources, the lane-mix refusal code |
| 04 | BD-221, 223 | contradiction | KA-6: App. D.9 $119.68/ac vs the closed form 119.683 (and 119.66 / 119.7 elsewhere) |
| 05 | BD-224 | unpinned | The five anchored fields of PolicyArtifact and PlanCertificate for GATE-DEC-03 |
| 06 | BD-225 | unpinned | GATE-DEC-01's 36 configurations, 4 disruptions, exact comparator, checked hold, held-out seeds, and the BET-DEC-1 gain CI and stress conditions |
| 07 | BD-227 | unpinned | KILL-WOOD-1's sort table, world set, statistic and decision rule |
| 08 | BD-218 | unpinned | GATE-WOOD-04's 4 crash points, capacities and replay semantics |
| 09 | BD-216, 217, 219 | unpinned | The first-window persistence baseline (224) bootstrap, the uninspected attestation, the tenant resolver |
| 10 | BD-216, 217, 218, 219 | milestone | The D-12 chain needs MVC-2 (M4) data but GATE-WOOD-05 is M2. Covers the fail-closed Verdict and the re-open path. |
| 11 | BD-583, 229 | unpinned | kpis.toml spellings and launch rows; `rules_version` is optional in the type but its absence refuses 512 |
| 12 | BD-703, 229 | unpinned | products.toml keys; retention, penetration and acceptance have no field in IntendedUseSpec; the supersession mechanism; the double-sale enforcer; the launch rows |
| 13 | BD-701, 217 | unpinned | Dispatch escalation: the algorithms, predicate computation, replay model and the six fixtures' numbers |
| 14 | BD-886 | unpinned | t_buck formation from the [U] 1.5 buckings rate; no bead builds the H-B2-C fallback. Host and stem set are cited from B3D-WP-05a-35/-36 (7) and B3D-WP-00-12. |
| 15 | BD-907 | unpinned | `us.sec.10k.south` row values, the 10-K FMT-DIALECT-1 row, the text-match procedure, the RYN CIK choice, and how a 10-K/A (with its own accession) is keyed to the release it restates. Cites B3D-WP-03-46 and B3D-WP-03-30. |
| 16 | BD-222 | unpinned | The salted_commitment salt for ordinary plans, recipients semantics, the trigger-key registry, the `draft --from-policy` compile, and the packet contents |
| 17 | BD-887 | unpinned | `scale-check` row fields and the $6 unit, plus engine edge cases: a > 8-row menu, Philox keys for the roster and inner draws, the tie-break, the resolved-verdict mapping |
| 18 | BD-213, 229 | milestone | ValueOpinion (BD-203, M1) needs the ReturnDecomposition/CompSet types that BD-213 delivers at M2, which affects the `value` API frozen at the M1 exit |
| 19 | BD-220, 221 | producer | DecisionCard embeds VoiEstimate, but the VOI builder (BD-221) depends on BD-220 |

Other lanes' requests are cited, not re-filed:

- B3D-WP-00-12 (HostId) and B3D-WP-00-15 (check-close-reasons inputs);
- B3D-WP-02a-16 (decision-entry family);
- B3D-WP-03-30, B3D-WP-03-37 and B3D-WP-03-46;
- B3D-WP-05a-35 and B3D-WP-05a-36.

## Edges added

All three edges go to another WP's exit bead and are at the same or an earlier milestone. `br dep cycles` reports 0
cycles after adding them. No edge was removed.

| Child | Parent | Why | Check |
|---|---|---|---|
| ff-bd-219-wzs7 (BD-219, M3) | ff-bd-439-oyv4 (WP-13 exit, M2) | GATE-WOOD-03 scores against CELL-FCST DispatchVolumeForecast records with the WP-13 prospective resolver and scoring | Before: no path either way |
| ff-bd-907-tsp9 (BD-907, M2) | ff-bd-299-tion (WP-08 exit, M1) | The snapshots must be imported main-side (BD-880, FMT-SNAP-1 import and FMT-WITNESS-1 receipt) before BD-214 cites them and Claims reference them | Before: BD-907 did not reach BD-880; BD-299 does; BD-299 does not reach BD-907 |
| ff-bd-222-202i (BD-222, M2) | ff-bd-389-uq4p (WP-11 exit, M2) | `plan check` must resolve each line's §16 PlanCertificate at its price mode | Before: no path either way. Not to BD-419 (WP-12 exit), which reaches BD-404 → BD-222 and would form a cycle. |

## Handoffs

**To WP-06a (BD-190–BD-212).**

- B3D-WP-06b-18: BD-203's ValueOpinion `returns` field type at M1 depends on BD-213's M2 types. It must be decided
  before BD-229 freezes the `value` API.
- BD-226 depends on WP-06a's BD-208, BD-210, BD-211 and BD-212. BD-229 depends on BD-190 to BD-207. No WP-06a bead
  was touched.
- BD-215 (mine) and BD-701 (mine) both follow BD-210. The §17.9 dispatch types are verbatim, so either order yields
  the same golden bytes, and no edge was added.

**To WP-05.**

- BD-886 reuses BD-157's c_rec record, stem set and HostId, per B3D-WP-05a-35 and -36 (7).
- If KILL-GROW-COST fires at M1, no bead builds the H-B2-C diameter-class fallback (B3D-WP-06b-14 item 4). WP-05 is
  the natural owner.
- BD-887's `scale-check` row is an FMT-MEAS-1 row beside BD-161's rows (B3D-WP-06b-17).
- BD-221 and BD-887 consume the BD-161 error models and BD-186 lift parity through BD-189.

**To WP-03.**

- BD-907 adds a `registries/resolvers.toml` row and a `registries/dialects.toml` row on WP-03's readers.
- B3D-WP-03-46 (source_key), -30 (SEC User-Agent and redirect allowlist) and -37 (expected TTPT issues) decide which
  filings BD-907 captures and how.

**To WP-08.** BD-907 now depends on the WP-08 exit for BD-880's snapshot import.

**To WP-11 and WP-12.**

- BD-222 is the named interface bead consumed by BD-404 (WP-12 Journey C).
- BD-222 now depends on the WP-11 exit for §16 certificates.

**To WP-13.** BD-219 now depends on the WP-13 exit.

**To the lead.** All 19 requests are listed above. The ones that block freezing goldens or gates are:

- 04 (the KA-6 value);
- 05 and 06 (gate manifests frozen before the runs);
- 10 (D-12 milestone);
- 12 (FMT-PRODUCT-1 bytes, before BD-196 freezes FMT-MKTOBS-1);
- 16 item 1 (PlanOfRecord bytes);
- 18 (M1 value API);
- 19 (card/VOI producer order).

## br_check result

`br sync --flush-only --json` exported 639 issues, 2,645 dependencies and 1,967 labels (`errors: []`).

`python3 -I planning/tools/br_check.py --workspace . --phase B3 --out
$BUILD_SSD/tmp/brconv/b3/WP-06b/check.md` reported `br_check: problems=712 (fidelity 27, structure 685);
issues=639 tasks=618 plan_beads=618 phase=B3`. None of those problems is in this lane's beads:

- `check.md` lists no row for any of the 23 ids.
- br_check caps its notes at 400, so `mycheck.py` re-ran the same rules over the 23 ids alone against
  `.beads/issues.jsonl`, using br_check's own HEADINGS, POINTER, EXIT_TITLE, norm and edges.
  - It covered headings, non-empty acceptance, pointers, size, done_when containment, plan edges, parent epic and
    dependents, plus the `b3` and `open-b3` labels.
  - It returned `my_problems 0`.
- `br dep cycles` reported 0 cycles.
- The remaining fidelity and structure problems belong to beads that other B3 lanes have not yet applied, or have
  applied with a modified done_when (BD-030 to BD-083, BD-274, BD-303, BD-315, BD-653/654, BD-700, BD-733/734,
  BD-751, BD-811 and BD-813).
