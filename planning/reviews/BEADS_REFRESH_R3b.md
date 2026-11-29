# FrankenForestry bead refresh R3b

2026-11-28 · P2, P3A, P3B and lead reconciliation

**Beads checked 503/503.** The sweep covered all 499 existing rows and the four new rows against the current
part text for registered names, section and gate citations, verb spellings, and the lead’s terminology changes.
The detailed outcome review covered **118/118 routed existing beads** across the three integration bead
sections and accepted review rows, including **18/18 R3a second-pass routes**. Of the 118, 113 received patches
and five matched the landed plan or the existing handoff. The sweep also patched 22 existing beads outside
that routed set.

Appended **163 field patches** across **135 existing beads** in `lead_patches.tsv` (151 done_when, five title and
seven depends+). Whole replacements carry the full current field in `old`. The four new rows are appended to
their owning WP files. The longest assembled done_when is 795 characters.

## Patches by work package

| WP | Checked | Existing beads patched | Patches | New beads |
|---|---:|---|---:|---|
| WP-00 | 29 | BD-006 | 1 | — |
| WP-01 | 29 | BD-030, BD-033, BD-034, BD-038, BD-040, BD-041, BD-044, BD-045, BD-047, BD-050, BD-052, BD-054, BD-055, BD-056 | 15 | — |
| WP-02 | 30 | BD-062, BD-065, BD-070, BD-088 | 4 | — |
| WP-03 | 30 | BD-096, BD-103, BD-105, BD-114, BD-116 | 6 | — |
| WP-04 | 25 | BD-120, BD-121, BD-127, BD-128, BD-136, BD-138, BD-140 | 7 | — |
| WP-05 | 40 | BD-150, BD-151, BD-154, BD-155, BD-157, BD-160, BD-161, BD-164, BD-166, BD-167, BD-169, BD-170, BD-171, BD-172, BD-176, BD-184, BD-186, BD-189 | 20 | BD-158, BD-183 |
| WP-06 | 40 | BD-191, BD-192, BD-195, BD-196, BD-197, BD-198, BD-199, BD-200, BD-201, BD-205, BD-206, BD-210, BD-212, BD-213, BD-215, BD-220, BD-221, BD-222, BD-223, BD-225, BD-226, BD-228 | 32 | BD-208, BD-209 |
| WP-07 | 37 | BD-236, BD-256, BD-260, BD-266 | 5 | — |
| WP-08 | 28 | BD-270, BD-273, BD-274, BD-276, BD-277, BD-278, BD-280, BD-281, BD-283, BD-285, BD-286, BD-287, BD-290, BD-292, BD-293, BD-295, BD-296 | 19 | — |
| WP-09 | 18 | BD-303 | 1 | — |
| WP-10 | 20 | BD-335, BD-345, BD-349 | 4 | — |
| WP-11 | 40 | BD-350, BD-351, BD-352, BD-354, BD-355, BD-357, BD-358, BD-359, BD-360, BD-362, BD-364, BD-366, BD-369, BD-370, BD-371, BD-372, BD-373, BD-374, BD-375, BD-376, BD-377, BD-389 | 27 | — |
| WP-12 | 28 | — | 0 | — |
| WP-13 | 19 | BD-428, BD-432, BD-433, BD-435, BD-437, BD-439 | 8 | — |
| WP-14 | 30 | BD-464 | 1 | — |
| WP-15 | 30 | BD-470, BD-471, BD-495 | 3 | — |
| WP-16 | 30 | BD-518, BD-519, BD-520, BD-521, BD-522, BD-524, BD-526 | 10 | — |

## Outcomes and dependency decisions

- **WP-00–WP-02.** Refusal schema and exit map, typed quantity and time fixtures, claim and envelope invariants,
  full gate legs, writer epoch fencing, ledger verbs and the KILL-DET-1 record.
- **WP-03–WP-05.** Canonical source keys, S0 mill DTO projection, auction archive design inputs, canonical Landbase
  IDs and route/layout fixtures, GrowthValidity, FIADB estimators and holdout separation, NVEL licence fallback
  and the request budget. BD-155 waits on the permitted WP-03 exit BD-119, which already depends on BD-106. Its
  outcome names BD-106’s exact OPEN-GROW-13 disposition. WP-05’s two free IDs went to the gate runs. BD-186
  carries the regime-search build, and BD-349 depends on its gate run BD-183.
- **WP-06.** Per-state contract cash and recognition, quota pricing, road and reconciliation fixtures, practical
  capacity HHI, the fixed-λ exclusion rule, VOI and PlanOfRecord evidence. BD-225 gives **23.6% at 4/36**.
  BD-210 records M2 FF-NX-00 admission for BD-208. BD-226 includes BD-208 in M2 and BD-205 cites BD-209 at M1.
- **WP-07–WP-10.** OwnImpact’s field names, normal planning versus t-quantile admission counts, forecast monitors
  and typed receipts, registered auction power, and the M1 regime-search gate. BD-260/292/293 use **R = 500**,
  stack acceptance **[375, 425]**, foil **S′ ≤ 349**, **3,500 worlds** including the null suite and **about 42 core-h**
  with the foil. At foil coverage 0.65 the whole gate passes with 0.957.
- **WP-11.** Verified schedule checks and tile relax-and-repair, exact bounds and every-draw legality, M2 yield,
  mill types, option and fibre-balance KATs, and the M3 kiln e2e with its gate. All 40 WP-11 IDs are occupied.
  BD-357 carries the tile work, and BD-364 carries the yield verb and its single GATE-SCHED-YIELD-01 record.
- **WP-13–WP-16.** The M2 GATE-DATA-04 run is BD-435. Its M4 re-check is inside BD-437’s GATE-LIVE-01 report.
  MeasUnit appears in the surface wire fixture, WorldTreeSlab in the FS-2 compatibility fixture, and the M4 market
  re-check uses the registered auction design. The company rows assert all nine QoE classes, exact acquisition
  allocation, timed dispositions and Infeasible with a Blocked card.
- **Verified dispositions.** BD-021 and BD-106 already supply the named evidence. BD-042 and BD-132 now have their
  type definitions in the plan. BD-202 is the existing LEV base for BD-209’s separate timing kernel.

## New beads

| WP | Bead | Outcome and graph placement |
|---|---|---|
| WP-05 | BD-158 | M1 GATE-GROW-FIAEST-01 records 16/16 EVALIDator parity cells and 4/4 planted cases. Under BD-189. |
| WP-05 | BD-183 | M1 GATE-REG-SEARCH-01 records the exact rotation, 200 holdout trials and 139/143 fixtures. Depends on BD-186 and sits under BD-349. |
| WP-06 | BD-208 (NB-1) | M2 MinCostWelfare gives 90/30 flows, node-1 band [21.9, 22.1], the bypass result and byte-identical integer replay. Depends on BD-200 and BD-210 and sits under BD-226. |
| WP-06 | BD-209 (NB-2) | M1 ReservationSchedule gives the exact timing answers, 64-bin enclosure and 178 without a martingale control. Depends on BD-198 and BD-202 and sits under BD-205. |

## Items for the lead

1. **P7 §40.3–§40.4 and the gate map.** Decide whether the three P3A additions are formal milestone exit gates.
   The work graph carries GATE-GROW-FIAEST-01 (M1 BD-158), GATE-REG-SEARCH-01 (M1 BD-183) and
   GATE-SCHED-YIELD-01 (M2 BD-364). Formal promotion needs matching P7 and `gate_beads.tsv` rows in the same edit.
2. **P3B §19.13.** Replace the 13-informative-mismatch example with the fixed-λ §10.3 rule. The old example
   comes from the plug-in bet. At default λ=1.8, eight consecutive mismatches cross the K=5 bar of 100
   (seven give about 89.4 and eight about 169.8). At K=1 the bar is 20 and five mismatches cross it.
   Reconcile the 540-sale clipped-design example with the 546-sale M4 planning figure in P2 §10.9.
3. **P3A §13.4 and §14.3, P2 §8.4.** Pin the CRS registry’s NAD83↔WGS84 Helmert parameter-set ID or the numeric
   identity tolerance. Replace the P3A prose/register alias UA-FSIM-QMC with UA-FSIM-13 from §34.4.
   Add TileId to P2’s S0 homes table beside CellId and UnitId as P3A §13.4 specifies. Bring the §14 response
   text and §15.4 treatment table into line with ADR-REG-04’s Assumed default until a Human ElicitationRecord.
4. **P3B §17.10 and §26.11, P3C §25.3.** Give G-SEP-1 the §16.5 every-draw and separable-objective or dominance
   conditions. Bring the caller-built VoiProblem and `--cards`, `--ownership`, `--sizes` into §26.11 as specified
   by §14.7. Point QoE class 1 at SustainedYieldClaim and give its class-4 road input an explicit home.
5. **P3B §19.3 and P5A §30.6.** Keep NB-1’s fnx import check scoped to MinCostWelfare. FF-NX-00 also admits the
   separately gated dispatch consumer. The bypass fixture’s expected quantity is zero traded flow, with only
   bypass flow when every bid is below every ask.
6. **R4 carry-forward.** Pin P4 §29.12 journey scripts and the §27.15/§27.20 interaction allocation, variance
   denominator and TTPT cutoff. Pin the §5.2 WA/BC numeric table-bench fixture. The §27.20 t-quantile distinction
   for BD-256 is now carried in the bead. If a standalone build bead is desired for any P3A work combined above,
   allocate additional IDs in the relevant WP range. The current prose is 11,748 lines and 1,052,988 bytes, above
   the soft caps of 11,000 lines and 1,000,000 bytes.

## Checks

| Command or audit | Result |
|---|---|
| `python3 -I planning/beads/assemble_beads.py planning/beads` | Exit 0, 503 beads. |
| `python3 -I planning/beads/gen_beads.py planning/beads --p7 planning/plan_parts/P7_lead.md` | Exit 0, 0 warnings, 1,475 dependency edges, 0 cycles, 0 unknown dependencies and 121 mapped exit-gate runs. |
| `python3 -I planning/tools/assemble_plan.py --check` | Exit 0, `problems=0`. Soft prose-size warning recorded above. |
| `check_xrefs.py` on a scratch assembly | Exit 0, 503 mapped bead rows, zero unresolved refs/IDs/verbs and zero uncited registered IDs. |
| Append-only and naming audit | Existing patch and writer-file bytes are exact prefixes. Four IDs were free and within range. NB-1/NB-2 done_whens match the reviewer verbatim. All rows fit the 800-character cap and the canonical term sweep passes. |
| Protected inputs | All plan parts, the bead README, the gate map and the root assembled plan match their starting SHA-256 digests. |

Scratch evidence is under `$BUILD_SSD/tmp/beads_r3b/`.
