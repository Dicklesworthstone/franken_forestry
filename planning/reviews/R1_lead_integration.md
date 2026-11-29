# R1 lead integration (LD-01…LD-22)

Integrated into P01_lead, P6_lead, P7_lead, PA, PC, PD, PG, PH, PI and `planning/tools/assemble_plan.py`. New
scripts: `planning/repro/appendix_d.py` (re-derives every worked number in Appendix D, §1.4, §2 and §36.2; exit 8
on drift; drift=0) and `planning/repro/critical_path.py` (longest bead chains for §41.2). Every number below was
re-derived before it entered the plan. Nothing in `planning/beads/` was edited.

## Wholeheartedly agree

- **LD-01.** Plan side only, as ruled. §40.1 names the exit beads (BD-330, BD-349, BD-348, BD-499, BD-529) and says
  each exit gate's bead must be an ancestor of its exit bead. §41.2 lets only milestone exit beads depend on
  another WP's internal bead. The exit bead is BD-348 (cc_1's), not the review's BD-530.
- **LD-02.** GATE-SCHED-CHECK-01 moves to M2, GATE-MKT-02 to M4 (BD-526), and GATE-REVIEW-01 to M3 (in Sim). GEO-01…03
  and LB-04 get the month-9 grace as written. §6 L5 now cites check-close-reasons, re-derivable records and the
  bead-graph exit check.
- **LD-04.** GATE-VALUE-01 scores only the modelled levers, logging and haul plus rotation; overhead goes to
  OPEN-THESIS-2. Re-derived figures: annuity 15.3725, SNR 0.3948 at $2.1, joint n = 82 per condition, P(pass)
  0.804 at $2.1, and 0.221 per condition at $0.7. KILL-VALUE-1 is registered, and BET-6 and RISK-02 are restated.
- **LD-05.** Definitions live in `gates.toml` (FMT-GATE-1). Records are `GateMeasurementRecord` ledger entries
  (FMT-GATEREC-1), exported to `docs/delivery/`. Both formats are registered in P6, and §40.1 and H.1 agree.
- **LD-06.** §36.2 is written: re-run j spends α/[(j−1)j], with a lifetime bound of 2α. The exact binomial
  reproduces k ≤ 83/80/76 with P(pass) 0.998/0.947/0.042, 0.995/0.897/0.020 and 0.982/0.788/0.006. Deterministic
  batteries spend no α.
- **LD-07.** `claim_ceiling.toml` and guard G-CEIL-1 are registered (P7 block, H.1). A claim over the ceiling exits
  3 under a P2 code in 490–499, and NoClaimWording is kept as a separate guard. The two overstated §40.7 rows are
  fixed. Since R1, P2 has registered FFOREST-REF-491. The point that a word ban is not a ceiling still stands.
- **LD-11.** D governs nothing; the owning part governs. KA-1a is $333.53/−$366.47 in exact rationals, and KA-1b
  is $436.85/−$263.15. D.2 follows ADR-GYM-07, D.4 follows P2's R rule, and D.5 gives 270–325 (C099, C066) and
  12–55 / 7–35 (C059). D.1 cites C070 only.
- **LD-12.** Two waves of 7, each under the alarm of 8. Wave 1 is schedule, mill, hazard, obligations, authd,
  effects and authz (split). Wave 2, by month 9, is field, mcp and the cards, belief, woodflow, value and score
  splits. P5A confirms the order.
- **LD-14.** OPEN-GYM-2 is restated and OPEN-GYM-1 is attributed to the gym lead. OPEN-THESIS-1 and OPEN-THESIS-2
  are added to §39.2, as ruled. The host-setup row now names BD-087.
- **LD-16.** Each metamorphic relation now states the worlds where it holds (η = 0 for cash doubling, `PriceTaker`
  for an extra mill).
- **LD-17.** Appendix I exit 9 now reads "outcome unknown", closed by `effect reconcile --occurrence --evidence`.
  The spine §S10 still needs the same edit (listed below).
- **LD-19.** §1.4 inputs are audited, and the lead's own figures are marked DERIVATION. The market-model share is
  9.5%. At 4 t/ac/yr FS-1 nets about $30, or $17–44 across the input ranges, so lever shares multiply by about 2
  (1.4–3.6 across the range). The review's "1.3–2×" understated the low end.
- **LD-21.** §0.2 range is E001–E322, [A] is defined, and formats point to App. H. The Disclosure bullet is removed,
  and L3 now says WP-02 (BD-072, BD-077).
- **LD-22.** Known answers are KA-1a, KA-2…KA-12, following P4's naming as the coordinator asked. The KA-1 values
  are exact, the GATE-SEAL-01 statement and its M1 battery are rewritten, and OPEN-GYM-14 is added at M3. "M9–M12"
  and "M24" are fixed in lead files, Appendix C rows included.

## Somewhat agree

- **LD-03.** Agree that arming must be explicit and the per-milestone lists generated. But arming is one `ARMS` map
  in `assemble_plan.py`, not edits to 52 KILL lines owned by eight parts. It covers gate, count:, date:, test:,
  event: and BET- triggers, and the assembler exits 8 if any registered kill is missing or a cited gate or bet is
  unregistered.
  - `GEN:KILLS-M0…M4` lists are compact, giving the id and what arms it, with the fallback in §37. Full rows would
    have added about 6 KB.
  - Milestones are parsed only from "**Exit gates.**" blocks, using a lowercase-suffix regex (COST-01a, CARD-01a now
    resolve), and kills_for matches exact ids. The NULL-01 → KILL-FF-GROWTH misattribution is gone.
  - The prose-ID check already exists in check_xrefs.py.
- **LD-08.** Changed per the lead ruling, not the review's GATE-GROW-CONTRAST-01 gate. The gym confirms thinning
  only family-conditionally, across `MisspecKind::TreatmentResponse`. Any thinning value over a competent operator,
  and any promotion beyond family-conditional, waits for FIA-remeasurement or trial calibration (§1.4; Journey B
  receipt).
- **LD-09.** Agree on all six rows. BET-4 uses ≈ 370, the anytime-valid n_req at α_1 (fcst03 script), because
  270–325 is the α = 0.05 figure. BET-5 follows P5B's current per-branch fallback (pooled Gulf South FIA), not
  Western WA.
- **LD-10.** The premise is stale, since Appendix C exists. The re-check found 8 one-liners that differed from the
  audited statements: C006, C013, C015, C019, C036, C038, C062 and C099. All were corrected.
  - The C.1 header now says that a design rule after a finding is the auditor's `decision_impact`, not the graded
    statement; 22 rows follow that pattern.
  - Lead citations were fixed to match the ledger: C041 figures are labelled DERIVATION, C048 has no "dominates",
    C036's 39% is cumulative, C033 is "at or above $60", C037/C043 are model-scoped, and C024 adds C041.
  - Pass ids (MOR P00/P01/P02) are replaced by C031, C048 and C099.
- **LD-13.** RISK-02, RISK-11 (22.4 core-h or 2× physics) and the PM-12 ids are applied as proposed.
  - RISK-03 and PM-6 are instead re-keyed to C100's calendar slippage: a TTPT issue more than 88 days late, or
    fewer than 5 epochs at M12. The review's projected n_eff < n_req(δ = 0.35) also fires almost by construction:
    δ 0.35 needs 51 against 12–55.
  - Nine pre-mortem rows duplicated risk rows, so §38.1 keeps PM-1, PM-3 and PM-9 and maps the other nine onto
    RISK rows. That saves 2 KB.
- **LD-15.** KILL-RISK-PHYS's table is "0 sign inversions, ≥ 34/41 in band" (§21.9 register), not 0/12. GATE-WOOD-01
  already covers bucking (12 stems against enumeration), so no ask to P3B is needed. The growth invariant is
  INV-GROW-2, alongside INV-WOOD-1. GATE-ORACLE-01 is registered at M1.
- **LD-18.** Of the review's seven files:
  - `sod_policy.toml` belongs to franken_accounting.
  - `truth_families.toml` and `conversion_laws.toml` are cited nowhere, so they were not added.
  - The cited ones were added (signature_acts, attacks, layers, tax_rules), plus sources, requirements,
    distribution_targets and `franken-stack.lock` (from P5A) and claim_ceiling.
  - The assembler now fails if a cited `registries/*.toml` has no H.1 row.
- **LD-20.** The live graph differs from the review. The M0 chain is 36 beads (32 of them work) and runs WP-00 →
  WP-14 lifts → WP-01 → WP-02 → WP-08 (GATE-FCST-01) → BD-330, so WP-02 *is* on it. M0 closes by day 91 only at ≤
  2.84 agent-days per bead. The longest chains to M1–M4 are 48/59/63/71 work beads. The figures come from
  critical_path.py, since gen_beads output belongs to cc_1.

## Disagree

None.

## Other items folded in

- Coordinator:
  - bare KA-1 → KA-1a.
  - Rider default → allowlisted `distribution_targets.toml` / FFOREST-REF-269. The owner's decision never gates M0
    (P6 PM-11, RISK-04, §39.2; P7 §40.2).
  - GATE-LIFT-01's L-05 row is at M1.
  - GATE-FSIM-01 now cites §32.13.
  - H.1 gains distribution_targets and franken-stack.lock.
- xref, lead-owned findings: 18 → 0. The fixes cover P01 KILL-GYM-PX/KILL-ERGO/KILL-FF-DATA/PX-1 and its verbs
  (`gym discover run`, `gym qualify`, `decision card build`), P6 GATE-BUCK-01/GATE-ORACLE-01/KILL-RATIFY,
  P7 §36.2/FMT-GATE-1, PA GATE-CARD-01 and PH FMT-GATE-1.
- Size:
  - Generated Appendix I drops its repeated Block column for a one-line legend (about −9 KB).
  - §40's per-milestone "What may be claimed" blocks are folded into the §40.7 table, which feeds
    `claim_ceiling.toml`.
  - The assembled plan is 1,174,159 bytes, against 1,178,089 when the baseline lead files are assembled with today's
    other parts (−3,930). The lead part files alone are +4,727 bytes and +24 lines; the generated text shrank more.
    The plan is still above the 1.15 MB soft cap.

## Items for other parts

- **cc_1 / beads:**
  - BD-349 should drop BD-142…145 and BD-360 (GEO at month 9; SCHED-CHECK at M2, so retitle BD-360 "(M2)"). Those
    beads belong upstream of BD-348.
  - BD-416 should be retitled "(M3, Sim)" and placed upstream of BD-499, not BD-348.
  - BD-526 should be retitled "(M4)", depend on BD-499 and sit under BD-529. BD-499 should drop BD-526.
  - README line 41 conflicts with LD-05. Records are FMT-GATEREC-1 ledger entries exported to `docs/delivery/`;
    `gates.toml` holds definitions. BD-389 and BD-495 say `gates/*.toml`.
  - BD-495 checks KILL-FCST-2 at M3, but P2 checks it at the end of M0.
  - BD-263 should use LD-04's spec: task `fs1-value-robust`, logging/haul plus rotation only, 82 pairs per
    condition, and a KILL-VALUE-1 entry.
  - BD-342 says `gym confirm`; the verb is `gym qualify`.
  - Add the gen_beads milestone-closure check (LD-01).
- **P2:**
  - Allocate the claim-ceiling refusal for G-CEIL-1 in 491–499, exit 3. 490 is UnbudgetedUnknowns.
  - Add a GATE-DET-01 bead.
- **P3A:**
  - Change the GATE-SCHED-CHECK-01 register "M1" to M2.
  - In GATE-GEO-01…03 and GATE-LB-04, change "M1" to the month-9 grace.
  - At §15 line 1049, KA-1a should read 333.53/−366.47 exact.
  - Confirm KILL-GROW-COST's "> 1 µs (M1)" against COST-01a's 100 ns at M0.
- **P3B:**
  - The GATE-MKT-02 register should say M4 (a re-check of FCST-03's count) and keep n_req ≈ 370.
  - Write GATE-DEC-01 as "months 9–12" and GATE-MKT-01 as "month 24".
- **P4:**
  - BD-416 and §28.16 agree on M3; no change needed.
  - Name the gates or tests behind KILL-GYM-1, -2, -5 and -6. ARMS uses "test:" for them.
- **P5A:**
  - Confirm the LD-12 wave order.
  - Add a GATE-INT-FSQL-02 bead upstream of BD-330.
- **P5B:** none. The KILL-DATA-01 branches are already stated.
- **Spine (lead):**
  - §S10 exit 9 should read "outcome unknown … reconcile by occurrence id with evidence" (LD-17). PLAN_SPINE.md was
    outside this pass's file list.
- **Remaining xref problems (not lead-owned):** P5A 10, P2 2, P3C 2, P5B 2, beads 11 (30 in total).
