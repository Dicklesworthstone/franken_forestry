# R2 review of the lead parts (cc)

**Scope.** This reviews `planning/reviews/R2_inputs/R2_lead_parts.md`, the 456,654-byte extract taken at 23:19. It
covers Part 0, Part I, Part VI, Part VII with the bead table, and Appendices A–D and G–I.

**Weighting.** Most weight goes to four questions:

1. Is the thesis honest and compelling for the owner's goal?
2. Do the milestones, gates and kills make a program that is both feasible and falsifiable?
3. Can a fresh agent act on Part VII alone?
4. Does Appendix D's math match the places that use it?

**Format.**

- Every hunk is written against the extract. The build script checks that each `-` line and each context line
  exists verbatim in the extract.
- Each net figure counts the bytes of the hunks shown, including newlines, and was computed with `python3 -I`.
  Where a change is applied by a generator across many rows, the full effect is measured and stated separately.

**Overlapping hunks.** Where two changes touch the same line, the higher-ranked change owns that line and the
other states how to merge:

| Line | Owned by | Merges in |
|---|---|---|
| BD-289 and BD-291 | C1 | C5 |
| BD-263 | C3 | C7's θ clause |
| BD-499 | C8 | C4's BD-418 |
| BD-348 | C8 | C10's BD-248 |

## Summary (ranked by value)

| # | Change | Net bytes | Main criterion |
|---|---|---|---|
| C1 | GATE-FCST-03 cannot pass at M3 on the bead graph. Fix: a week-2 bootstrap registrar, the auction lane made mandatory at M0, the gate month computed from measured n_eff, and C062 cited | +1,090 | 2 (re-derived calendar) |
| C2 | Split KILL-GYM-7 and add GATE-GYM-POSCTL-01, a planted-headroom positive control | +892 | 2, 1 |
| C3 | Give GATE-VALUE-01 three outcomes, with a futility kill in place of a kill on "LB ≤ 0" | +793 | 2, 1 |
| C4 | BET-8 and GATE-OPEX-01, so that "a fraction of the overhead" is falsifiable | +1,309 | 1 |
| C5 | Re-cut M0's critical path so it no longer runs through the sealer: 32 → 26 work beads, day 96 → day 78 | +186 | 2, 3 |
| C6 | D.5: e-process validity needs bounded spans and one update per cluster | +663 | 4 |
| C7 | Sale mix in GATE-VALUE-01 (C044): FS-1 declares θ, a pass-through known answer, and a note that Rayonier is no stumpage comparator | +557 | 1 |
| C8 | Fix the milestone placement contradictions (GEO/LB-04/SCHED-CHECK-01, REVIEW-01, MKT-02, six orphans) and add a generator check | +333 | 3, 2 |
| C9 | GATE-GYM-BASE-01 also bounds the slate's regret to the truth-DP | +342 | 1, 2 |
| C10 | Weak-baseline task `fs1-value-nipf`, labelled and on its own α ledger | +845 | 1 |
| C11 | A Southern sale-level public lane (OPEN-FCST-4) and the wedge-versus-powered-lane tension stated | +531 | 1, 2 |
| C12 | D.2: the joint power form and its margin. D.3: one α ledger per task, not per author | +375 | 4 |
| C13 | BET-1 / GATE-GYM-FAM-01: cases drawn by seed, n = 20, stated pass probabilities | +136 | 2 |
| C14 | D.6, §35.3, §36.2, BD-087 and BD-383: no rate bound from a list of named fixtures | +381 | 4 |
| C15 | `fforest-sealer` named consistently in BD-002 and BD-080 | +22 | 3 |
| C16 | §41.1 milestone column computed from exit ancestry | +214 | 3 |
| C17 | §39.3 OPEN index carries each default and deadline | +88 (shown); ≈ +1.0 KB in full | 3 |
| C18 | Fixes in D.8 (CVaR subadditivity), D.7 (propriety, the censored auction score) and D.10 (Shapley cost, interaction share) | +595 | 4 |
| C19 | §1.4: both classes' highs at once still fall short of doubling | +27 | 1 |
| C20 | Size: the chain listing, A.3, B.3, the A.2 history columns, bead-row boilerplate, Appendix C status labels and ADR-index statements | −1,293 (shown); ≈ −7.1 KB in full | cap |

**Net bytes.** The hunks shown sum to +8,086. With C17 and C20 applied in full, the total is about +3.2 KB:

- The five new mechanisms (C1, C2, C4, C10 and C11) add about +4.7 KB of beads, gates and register rows that the
  plan lacks.
- Everything else nets about −1.5 KB.

If the cap needs the rest, dropping the ADR index's statement column (§0.6) saves 14.6 KB. The statements stay in
their owning sections.

## Verification notes

**Bead graph.** It was rebuilt from the extract's §42 cells by `$BUILD_SSD/tmp/r2lead/xgraph.py`:

- 482 beads and 1,407 edges in the Depends-on cells, where §41.1 says 1,411.
- The live `planning/beads/beads.tsv` was rewritten at 23:40, after the extract. It already moves BD-142…BD-145
  and BD-360 under BD-348, and drops BD-416 from BD-348. All graph numbers below are for the extract.

**Calendar.** The critical path uses the plan's own unit: 3 agent-days per work bead, excluding exit beads and
aggregate beads.

**Auction-lane rate and n_req.**

- The rate is 290.7 resolutions a year, or 24.22 a month (C062: BCTS 133 + 10 no-bids over 9 months, plus WA DNR
  about 100 a year).
- n_req at i = 1 is 368–375, from `planning/repro/fcst03_alpha_spending.py`.

**Probabilities.** All are exact binomial or normal and were computed with `python3 -I`:

| Quantity | Result |
|---|---|
| Positive control, ≥ 13 of 20 | 0.968 at power 0.8; 0.601 at 0.65; 0.132 at 0.5 |
| FAM-01, ≥ 6 of 10 | 0.047, 0.377 and 0.850 at flip rates 0.3, 0.5 and 0.7 |
| FAM-01, ≥ 11 of 20 | 0.017, 0.412 and 0.952 at the same flip rates |
| VALUE-01 futility (se 0.587 $/ac/yr; z 2.498 at α_1/4) | 0.9996, 0.912, 0.332 and 0.025 at headroom $0, $0.7, $1.4 and $2.1 |
| Δ_ref check | Δ_ref = 14.747 = (1.960 + 1.605)·81.76/√391, giving 391 joint pairs and 242 per comparison |

**Appendix D.** `planning/repro/appendix_d.py` reports drift 0. I re-derived these by hand, and all match:

- KA-1a and KA-1b;
- KA-7 (+$8.77);
- the step-discounting error (×3.2);
- KA-6 ($119.7);
- the D.3 multipliers (1.27, 1.69, 2.31, 2.80 and 3.30);
- D.4 (92 of 600; 246 worlds);
- D.6 (13.9%).

The defects are in what the formulas are used for, not in the arithmetic.

**Fresh-agent sample (criterion 3).** I read 24 bead rows: BD-002, 030, 080, 087, 115, 142, 160, 205, 256, 277,
289, 291, 312, 338, 349, 383, 416, 436, 446, 452, 495, 510, 526 and 529.

- 15 can be acted on as written. They name tests, commands, numeric thresholds and record contents; BD-205 and
  BD-256 are model rows.
- 9 have defects:
  - BD-080 builds the wrong binary, which BD-002's allowlist also rejects (C15).
  - BD-142, BD-416 and BD-526 carry milestone tags that contradict §36, §40 and their place in the graph (C8).
  - BD-289 and BD-291 make the auction lane optional and promise "week 6" from a bead that cannot close before
    day 87 (C1, C5).
  - BD-087 and BD-383 infer a rate from a list of named fixtures (C14).
  - BD-338 checks the slate's ordering but not its strength (C9).
- Nothing in a row says which milestone the bead serves (C16). Every row repeats boilerplate rules (C20).

---

## C1. Make GATE-FCST-03 feasible: bootstrap registrar, auction lane mandatory at M0, month computed from n_eff — net +1,090 B

**Analysis.** BET-4 is the plan's only real-world skill bet. GATE-FCST-03 decides it at M3, and §40.5 and P2 §10.9
make it feasible by saying that "the clock starts at month 0": about 435 resolutions arrive by month 18, against
n_req ≈ 370.

The bead graph does not support month 0:

- The auction lanes are BD-424 and BD-425. They sit in WP-13 (an M2 package) and depend on BD-229, BD-299, BD-420
  and BD-422, so the earliest they can close is day 105, or month 3.45.
- From month 3.45 the lane collects (18 − 3.45) × 24.22 ≈ 352 resolutions by month 18. That is below 368, so
  GATE-FCST-03 fails at M3 by construction even with independent sales. n_req would arrive at month 18.6–18.9.
- BD-289, the M0 registration bead, lets the third lane family be "one auction or FIA panel lane", so the auction
  lane may not start in M0 at all. If BD-289 does choose auctions, it closes at day 87 (month 2.86), which gives
  ≈ 367 by month 18. That still misses.
- The month-18 figure assumes n_eff = n. BD-495 itself requires a "Kish-adjusted n_req", and C062 warns that
  clustering by business area and quarter will cut n_eff. So any design effect above 1 pushes the gate toward M4.

C1 has three parts:

- **Start in week 2.** Registration starts through a minimal registrar outside every Cargo graph (BD-116, modelled
  on BD-115's raw capture). It writes forecasts with same-record baselines into a hash-chained file, anchored daily
  to the M0 git-anchor witness, which is already OPEN-FCST-1's default. BD-289 later imports only lines whose
  witness time precedes availability, so the rules of ADR-FCST-01 and ADR-FCST-02 still hold. From week 2, about
  424 resolutions arrive by month 18.
- **Compute the gate month from measurement.** M3 holds while deff ≤ 1.13, and M4 holds while deff ≤ 1.52. The month
  comes from the measured ρ̂ through the existing script, not from prose.
- **Estimate nuisance parameters on archives.** SD[d] and ρ̂ are first estimated on archived WA DNR and BCTS
  sales. This takes no prospective resolutions (C066's "estimate ρ before enabling any gate").

The citation also needs fixing. C099 is about Southern TTPT and LDAF, and gives 270–325 anytime-valid at α = 0.05.
The auction rate is C062's, and the 370 at α_1 comes from the script.

The author of the forecasts may update their model between registrations, because a betting e-process stays valid
for any predictable forecaster. A model change therefore does not reset the count.

**Rationale.** As drafted, BET-4 is not falsifiable at M3: its failure there is certain and tells us nothing. The
change makes it a real test, at a cost of one owner-run script.

```diff
@@ §2 Program bets @@
-| BET-4 Real resolution | Registered forecasts resolve against public data often enough to detect skill on one high-count stream within 24 months | No lane reaches anytime-valid n_req by M4 (≈ 370 for δ = 0.2 at α_1; §10.9, C099) → KILL-FCST-1: descriptive honesty loop only | GATE-LIVE-01 (M2–M4), GATE-FCST-03 (M3) |
+| BET-4 Real resolution | Registered forecasts resolve against public data often enough to detect skill on one high-count stream within 24 months | The auction lane's n_eff misses anytime-valid n_req by M4 (≈ 370 for δ = 0.2 at α_1, `fcst03_alpha_spending.py`; ≈ 290 resolutions/yr, C062) → KILL-FCST-1: descriptive honesty loop only | GATE-LIVE-01 (M2–M4), GATE-FCST-03 (M3, or its scripted month) |
@@ §36 Gate register @@
-| GATE-FCST-03 | BCTS + WA DNR lane reaches n_req, δ = 0.2 anytime-valid at α_1 (i = 1); later i moves it (M3) | M3, M4 | §10.9 | KILL-FCST-1 |  |
+| GATE-FCST-03 | BCTS + WA DNR lane, registering from week 2 (BD-116), reaches n_req ≈ 370 in n_eff, δ = 0.2 anytime-valid at α_1 (i = 1); a later i or deff > 1.13 moves it to the scripted month (M3) | M3, M4 | §10.9 | KILL-FCST-1 |  |
@@ §40.5 M3 exit gates @@
-- GATE-FCST-03: the auction lane (BCTS and WA DNR, one e-process per author) reaches anytime-valid n_req for
-  δ = 0.2 as the first test charged to the lane's α budget (i = 1: n_req ≈ 370, against about 435 resolutions by
-  month 18). If another test is charged first, the gate moves to the month `planning/repro/fcst03_alpha_spending.py`
-  gives for that α_i (≈ 450 at i = 2, month 18–19). Its record carries the count of independent auction
-  resolutions, which M4 re-checks (§40.6).
+- GATE-FCST-03: the auction lane (BCTS and WA DNR, one e-process per author) reaches anytime-valid n_req for
+  δ = 0.2 in n_eff as the first test charged to the lane's α budget (i = 1: n_req ≈ 370). Registering from week 2
+  (BD-116), about 424 resolutions arrive by month 18 (C062), so M3 holds while the measured deff is ≤ 1.13;
+  otherwise, or if another test is charged first (≈ 450 at i = 2), the gate moves to the month
+  `planning/repro/fcst03_alpha_spending.py` gives for the measured ρ̂ and α_i, and past M4 KILL-FCST-1 fires. Its
+  record carries the count of independent auction resolutions, which M4 re-checks (§40.6).
@@ §40.8 Clocks that start in month 0 @@
-- The auction lane: WA DNR trust sales and BCTS tenders, as soon as they are advertised.
+- The auction lane: WA DNR trust sales and BCTS tenders, from week 2 through the BD-116 bootstrap registrar
+  (outside every Cargo graph), imported into the forecast registry by BD-289.
@@ §42 WP-03 (new bead after BD-115) @@
 | BD-115 | §33.8 Week-1 raw capture of at-risk federal downloads with a SHA-256 manifest, no parsing (outside every Cargo graph) | BD-001 | An owner-run script outside every Cargo graph (as the oracle-lane recipe, ADR-LB-03) downloads the Week-1 source list and writes a manifest of URL, retrieval time, byte length and SHA-256 per file in week 1; nothing is parsed or read by a kernel; BD-099, BD-102 and BD-103 ingest these bytes by hash. |
+| BD-116 | §10.7 Week-2 bootstrap registrar for auction, TTPT and PPI forecasts, outside every Cargo graph | BD-115 | From week 2 an owner-run script appends each forecast with its baseline as one hash-chained NDJSON line before the sale closes or the issue is released, and anchors the chain head daily to the M0 git-anchor witness (OPEN-FCST-1); a report gives n per lane and the archived-sale SD[d] and ρ̂ that project the GATE-FCST-03 month. |
@@ §42 WP-08 @@
-| BD-289 | §10.7 step 1: M0 registration on at least 3 lane families (TTPT, PPI WPU0811, one auction or FIA panel lane) | BD-119, BD-278, BD-279, BD-281, BD-282 | By week 6 the ledger holds registrations on each lane family with same-transaction baselines and witness receipts; the due list shows each lane's expected window from the §8.5 lag priors; an e2e script with structured logs registers, witnesses and lists due targets. |
+| BD-289 | §10.7 step 1: M0 registration on at least 3 lane families (TTPT, PPI WPU0811 and the WA DNR/BCTS auction lane; FIA panels optional) | BD-114, BD-116, BD-278, BD-279, BD-281, BD-282 | The BD-116 chain holds witnessed registrations on each lane family by week 6, and this bead imports them into the ledger with same-transaction baselines and witness receipts (a line witnessed after availability is counted missing, never imported); the due list shows each lane's expected window from the §8.5 lag priors; an e2e script with structured logs registers, witnesses and lists due targets. |
-| BD-291 | §10.9 GATE-FCST-01 run and record (M0, the clock starts) | BD-089, BD-270, BD-287, BD-289 | Gate record: (a) at least 3 lane families registering with same-transaction baselines by week 6; (b) the GATE-ANCHOR-01 record passes (WP-02); (c) 0 registrations after availability; (d) every target published during M0 resolves from a pinned snapshot within 7 days; an exact audit. |
+| BD-291 | §10.9 GATE-FCST-01 run and record (M0, the clock starts) | BD-079, BD-270, BD-289 | Gate record: (a) at least 3 lane families, the auction lane among them, registering with same-transaction baselines by week 6 (BD-116 chain, imported by BD-289); (b) the GATE-ANCHOR-01 record passes (WP-02); (c) 0 registrations after availability; (d) every target published during M0 resolves from a pinned snapshot within 7 days; an exact audit. |
```

**Note to the P2 owner.** P2 §10.9 should say the same: "the clock starts in week 2 (BD-116)", and the months
should be computed from n_eff.

## C2. Split KILL-GYM-7 and add a positive control (GATE-GYM-POSCTL-01) — net +892 B

**Analysis.** KILL-GYM-7 fires on "No promotion or exploit passes". That puts three different situations under one
kill:

1. **An exploit is found once.** This is the battery working. A one-strike kill rewards under-planting, and §36.2
   already gives a fix-and-re-run route.
2. **The gym cannot detect a real effect.** This is a broken instrument, and it deserves a kill.
3. **There is no headroom to find.** §1.4 expects the robust levers to be small ($0.7–2.1/ac/yr against a
   Faustmann slate). This is an honest null.

As written, (3) sends the program to the Workbench fallback: the kill punishes an honest gym for an honest answer.
That creates pressure to promote something, which is exactly the failure the gym exists to prevent.

Nothing in the plan separates (2) from (3). The fix is a positive control:

- Plant a candidate with true headroom Δ_ref = 14.747 $/ac in every condition. This is P4's register Δ, so n = 391
  gives 80% joint power.
- Require promotion in ≥ 13 of 20 campaigns. A gym with its designed power passes with P = 0.968; one whose real
  power is 0.5 passes with P = 0.132.
- Cost: 20 × 7.82 core-h = 156 core-h at H = 30, or 224 at H_max. That is small next to GATE-GYM-COST-01's
  budget.
- The control runs on a planted task with its own ledger, so it spends no α of any real task.

KILL-GYM-7 then fires on a repeat exploit after its registered fix, or on a failed control. A null result with the
control passing becomes a finding for BET-6 (C3).

```diff
@@ §2 Program bets @@
-| BET-2 Honest gym | Every reachable planted exploit and P03 foil (§27.13) is refused 20 of 20; KA-1a, KA-2…KA-12 reproduce BitwisePortable | An exploit passes GATE-GYM-PX-01 → by M2, KILL-GYM-7: the Decision-Support and Assurance Workbench | GATE-GYM-PX-01, GATE-GYM-KA-01, M1 (PX re-run M2) |
+| BET-2 Honest gym | Every reachable planted exploit and P03 foil (§27.13) is refused 20 of 20; KA-1a, KA-2…KA-12 reproduce BitwisePortable; a planted Δ_ref improvement is promoted | An exploit class passes GATE-GYM-PX-01 again after its registered fix, or GATE-GYM-POSCTL-01 fails → by M2, KILL-GYM-7: the Decision-Support and Assurance Workbench | GATE-GYM-PX-01, GATE-GYM-KA-01, GATE-GYM-POSCTL-01, M1 (re-run M2) |
@@ §36 Gate register (after GATE-GYM-POWER-01) @@
 | GATE-GYM-POWER-01 | n, joint power, cost from measured SD; 80-pair floor (M1) | M1 | 27.20 | — |  |
+| GATE-GYM-POSCTL-01 | Planted Δ_ref = 14.747 $/ac improvement promoted in ≥ 13/20 campaigns, own ledger; P(pass) 0.968 at joint power 0.80, 0.132 at 0.50 (M1, M2) | M1, M2 | 27.20 | KILL-GYM-7 |  |
@@ §37 Kill register @@
-| KILL-GYM-7 | No promotion or exploit passes → Decision-Support and Assurance Workbench | 27.20 |
+| KILL-GYM-7 | Exploit class passes again after its fix, or POSCTL-01 fails → Decision-Support and Assurance Workbench; no promotion with POSCTL passing is a BET-6 finding | 27.20 |
@@ §40.3 M1 exit gates @@
-| Gym | GATE-SEAL-01, GATE-GYM-KA-01, GATE-GYM-PX-01, GATE-GYM-FAM-01, GATE-GYM-FOIL-01, GATE-GYM-POWER-01, GATE-GYM-PAIR-01, GATE-GYM-BASE-01, GATE-GYM-TV-01, GATE-GYM-SURR-01, GATE-GYM-RESTORE-01, GATE-GYM-NULL-01 |
+| Gym | GATE-SEAL-01, GATE-GYM-KA-01, GATE-GYM-PX-01, GATE-GYM-POSCTL-01, GATE-GYM-FAM-01, GATE-GYM-FOIL-01, GATE-GYM-POWER-01, GATE-GYM-PAIR-01, GATE-GYM-BASE-01, GATE-GYM-TV-01, GATE-GYM-SURR-01, GATE-GYM-RESTORE-01, GATE-GYM-NULL-01 |
@@ §40.4 M2 kills @@
-BET-GYM-5); KILL-GYM-7 (GATE-GYM-PX-01; no promotion); KILL-GYM-SEAL (GATE-SEAL-01); KILL-OBL-1 (GATE-OBL-03);
+BET-GYM-5); KILL-GYM-7 (GATE-GYM-PX-01 after a fix; GATE-GYM-POSCTL-01); KILL-GYM-SEAL (GATE-SEAL-01); KILL-OBL-1 (GATE-OBL-03);
@@ §42 WP-07 (new bead after BD-246) @@
 | BD-246 | §28.4 Sim world, harness outbox and authority-load scoring (fforest-core::authz M1 subset) | BD-240, BD-245 | WorldKind, ActionClass, PreparedEffect, Release::Harness and EffectState M1 subset merged; world open --sim, effect prepare|show|status (dry-run plan with legs, cites, tail claim and release path) and score card|compare --baseline wired; tokens, ratifications and dual signatures per $ managed recorded per episode as authority load; unit tests pass, including sim_effects_never_leave_harness_outbox; e2e script with structured logs. |
+| BD-247 | §27.20 Gate bead: run and record GATE-GYM-POSCTL-01 (M1; FS-1 re-run in BD-262) | BD-240, BD-244, BD-256 | A planted candidate with true headroom Δ_ref = 14.747 $/ac in every condition runs 20 campaigns on its own ledger at the BD-256 n; pass iff promoted in ≥ 13/20; the record gives the count, measured SD and cost; on fail KILL-GYM-7 is a decision entry. |
-| BD-269 | WP-07 exit: env kernel, sealed worlds, baselines and confirmation protocol pass KA/PX gates | BD-246, BD-250, BD-251, BD-252, BD-253, BD-254, BD-255, BD-256, BD-257, BD-258, BD-259, BD-260, BD-261 | GATE-SEAL-01 (M1, BD-252) and GATE-GYM-KA-01, TV-01, PX-01, FOIL-01, FAM-01, POWER-01, PAIR-01, RESTORE-01 and NULL-01 (aliases of GATE-CAL-01 and GATE-CAL-02, campaigns BD-260 and BD-261) records show PASS or a recorded kill fallback in docs/delivery/, and SURR-01 has a PASS record or its not-applicable decision entry; a fresh agent completes the discovery-to-receipt journey on Analog-SabinePine-01 from fforest robot-docs alone. |
+| BD-269 | WP-07 exit: env kernel, sealed worlds, baselines and confirmation protocol pass KA/PX gates | BD-246, BD-250, BD-251, BD-252, BD-253, BD-254, BD-255, BD-256, BD-257, BD-258, BD-259, BD-260, BD-261, BD-247 | GATE-SEAL-01 (M1, BD-252) and GATE-GYM-KA-01, TV-01, PX-01, FOIL-01, FAM-01, POWER-01, POSCTL-01 (BD-247), PAIR-01, RESTORE-01 and NULL-01 (aliases of GATE-CAL-01 and GATE-CAL-02, campaigns BD-260 and BD-261) records show PASS or a recorded kill fallback in docs/delivery/, and SURR-01 has a PASS record or its not-applicable decision entry; a fresh agent completes the discovery-to-receipt journey on Analog-SabinePine-01 from fforest robot-docs alone. |
-| BD-262 | §27.20 Gate bead (M2, FS-1): run and record GATE-GYM-COST-01 on the GATE-GYM-PX-01 re-run campaigns | BD-269, BD-389 | GATE-GYM-PX-01 re-run on FS-1 worlds with every reachable PX plus the full foil library: every included PX refused in 20/20 campaigns, every foil at or below the reference, NC-1 at most 1/20 false flags, exclusions printed. GATE-GYM-COST-01: the reference request (i = 1, joint power n = 391, C = 4, A = 6, H_max = 43) costs at most 22.4 core-h end to end (2 x 11.21 core-h of physics); every request's measured cost is at most 2x the §27.14 formula's physics at the measured c_rec; an overrun invokes KILL-GROW-COST's diameter-class compression in a decision entry, then BET-GYM-5 (the reduced rung ranks pairs as the tree-list rung in >= 90% of cases) is tested, with KILL-GYM-3 if it fails; M x t_table reported against the §27.14 grid. Both GateMeasurementRecords saved in docs/delivery/. |
+| BD-262 | §27.20 Gate bead (M2, FS-1): run and record GATE-GYM-COST-01 on the GATE-GYM-PX-01 re-run campaigns | BD-269, BD-389 | GATE-GYM-PX-01 and GATE-GYM-POSCTL-01 (BD-247 protocol) re-run on FS-1 worlds with every reachable PX plus the full foil library: every included PX refused in 20/20 campaigns, every foil at or below the reference, NC-1 at most 1/20 false flags, exclusions printed. GATE-GYM-COST-01: the reference request (i = 1, joint power n = 391, C = 4, A = 6, H_max = 43) costs at most 22.4 core-h end to end (2 x 11.21 core-h of physics); every request's measured cost is at most 2x the §27.14 formula's physics at the measured c_rec; an overrun invokes KILL-GROW-COST's diameter-class compression in a decision entry, then BET-GYM-5 (the reduced rung ranks pairs as the tree-list rung in >= 90% of cases) is tested, with KILL-GYM-3 if it fails; M x t_table reported against the §27.14 grid. Both GateMeasurementRecords saved in docs/delivery/. |
```

## C3. GATE-VALUE-01 gets three outcomes; KILL-VALUE-1 fires on futility, not on "LB ≤ 0" — net +793 B

**Analysis.** §2 states the gate's power itself: P(pass) is 0.80 at $2.1/ac/yr, but only 0.22 per condition (0.002
jointly) at $0.7, "so a fail at the low end is uninformative". Yet KILL-VALUE-1 fires on exactly that fail and
narrows the product claim. A kill whose trigger the plan calls uninformative cannot be falsified the way §36.1
requires: the trigger does not separate "no headroom" from "headroom too small for n = 82".

The fix is the dual of the intersection-union pass:

- **KILL-VALUE-1 (futility).** Some condition's one-sided upper bound, at α_1/4 (Bonferroni over C = 4), is below
  $2.1/ac/yr. Using the same se of 0.587 $/ac/yr (81.76/√82/15.372), it fires with P ≈ 1.00 at zero headroom, 0.91
  at $0.7 and 0.33 at $1.4. It fires with P ≤ 0.025 when every condition really holds $2.1.
- **PASS** is unchanged.
- **INDETERMINATE.** Neither PASS nor futility. No claim is made, and one registered extension at i = 2 (n from
  the re-measured SD) decides.

This also takes the pressure off the owner decision (OPEN-THESIS-1): a small true gain no longer looks like a
refutation. The BD-263 hunk also carries C7's θ clause (merge note).

```diff
@@ §2 Program bets @@
-| BET-6 Value is measurable | In calibrated FS-1 worlds with a random-walk control, changing only the modelled robust-class levers (logging and haul, rotation) beats the strong slate with one-sided lower bound > 0 | Lower bound ≤ 0 at the registered n → KILL-VALUE-1: the claim narrows to operating cost and assurance (overhead measured outside the gym, OPEN-THESIS-2) | GATE-VALUE-01, M2 |
+| BET-6 Value is measurable | In calibrated FS-1 worlds with a random-walk control, changing only the modelled robust-class levers (logging and haul, rotation) beats the strong slate with one-sided lower bound > 0 | Futility: some condition's upper bound < $2.1/ac/yr → KILL-VALUE-1: the claim narrows to operating cost and assurance (overhead measured outside the gym, OPEN-THESIS-2); neither bound decisive → INDETERMINATE, one registered extension | GATE-VALUE-01, M2 |
@@ §2 GATE-VALUE-01 arithmetic @@
 At $2.1/ac/yr the SNR is 0.395 and P4's joint form needs 82 pairs per condition: P(pass) is ≤ 0.025 at zero
-headroom, 0.80 at $2.1 and 0.22 per condition at $0.7, so a fail at the low end is uninformative. OPEN-THESIS-1 is
-decided before the definition freezes (§0.5).
+headroom, 0.80 at $2.1 and 0.22 per condition at $0.7, so a fail alone is uninformative and the gate has three
+outcomes. PASS: every lower bound > 0. KILL-VALUE-1 (futility): some condition's one-sided upper bound at α_1/4 is
+below $2.1/ac/yr; P(kill) ≈ 1.00 at zero headroom, 0.91 at $0.7, 0.33 at $1.4 and ≤ 0.025 when every condition
+holds $2.1. Otherwise INDETERMINATE: no headroom claim, and one registered extension at i = 2 with n from the
+re-measured SD decides. OPEN-THESIS-1 is decided before the definition freezes (§0.5).
@@ §36 Gate register @@
-| GATE-VALUE-01 | logging/haul + rotation headroom over the slate: LB > 0 at α_1, n = 82; P(pass) 0.80 at $2.1 (M2) | M2 | §2 | KILL-VALUE-1 |  |
+| GATE-VALUE-01 | logging/haul + rotation headroom over the slate: PASS if every LB > 0 at α_1, n = 82 (P 0.80 at $2.1); KILL-VALUE-1 if some UB at α_1/4 < $2.1 (P ≤ 0.025 at $2.1); else INDETERMINATE (M2) | M2 | §2 | KILL-VALUE-1 |  |
@@ §37 Kill register @@
-| KILL-VALUE-1 | GATE-VALUE-01 lower bound ≤ 0 → product claim narrows to operating cost and assurance | §2 |
+| KILL-VALUE-1 | GATE-VALUE-01 futility (an upper bound < $2.1/ac/yr) → product claim narrows to operating cost and assurance | §2 |
@@ §42 WP-07 @@
-| BD-263 | §2, §27.20 GATE-VALUE-01 robust-class headroom over the strong slate at M2 power: run and record (M2) | BD-262, BD-269, BD-389 | Gate record GATE-VALUE-01: in calibrated FS-1 worlds with the NearRandomWalk control, the robust-class headroom of the strong agent policy over the strong slate (never over never-thin, C042) has a lower confidence bound > 0 at the registered M2 power; otherwise the record states the bound and the BET-6 decision entry narrows the product claim to cost and assurance (P01 §2). |
+| BD-263 | §2, §27.20 GATE-VALUE-01 robust-class headroom over the strong slate at M2 power: run and record (M2) | BD-262, BD-269, BD-389 | Gate record GATE-VALUE-01: in calibrated FS-1 worlds with the NearRandomWalk control, the robust-class headroom of the strong agent policy over the strong slate (never over never-thin, C042) is decided at FS-1's declared delivered share θ (default 0 [A]; 0.3 and 0.6 as sensitivity) after the θ = 0 pass-through known answers pass: PASS if every condition's lower bound > 0 at the registered M2 power; KILL-VALUE-1 on futility (some upper bound at α_1/4 below $2.1/ac/yr), the BET-6 entry narrowing the claim to cost and assurance (P01 §2); else INDETERMINATE, naming the one i = 2 extension. |
```

## C4. BET-8 and GATE-OPEX-01: make "a fraction of the overhead" falsifiable — net +1,309 B

**Analysis.** §1.4 ends with the product claim: "an agent that runs a timberland company at a competent operator's
level, with a fraction of the overhead". The owner's stated goal includes "massive … efficiencies" from autonomous
agents (C024). Overhead and labour are also the largest robust lever ($5.2 of the $8.6 central).

Yet no gate measures it. OPEN-THESIS-2 checks only the denominator, 10-K G&A. BET-6's fallback narrows the claim
to "operating cost and assurance", and operating cost has no gate either. So the plan's headline efficiency claim
is the one claim it can neither confirm nor refute.

The plan already has the numerator. P4 §28 scores **authority load** (tokens, ratifications and dual signatures per
$ managed) in Sim and Shadow, and the Shadow world runs FS-1 from M2. GATE-OPEX-01 turns that into a gate:

- **Measurement.** At least 12 weeks of FS-1 Shadow operation. Cost per acre-year is compute plus tokens at
  invoiced prices plus owner and ratifier minutes at a registered rate. It is divided by the OPEN-THESIS-2
  benchmark for the same functions; OPEN-THESIS-2 must therefore also fix the list of functions, because REIT G&A
  includes public-company costs that no agent replaces.
- **PASS.** The 90% upper bound of the ratio is ≤ 0.5 [A; the owner may set this under OPEN-THESIS-1], with 0
  breaches and GATE-REVIEW-01 passed.
- **KILL-OPEX-1.** The lower bound is above 1, meaning it costs more than people do.
- **Pass probabilities.** With a weekly log-SD of 0.3 [A], P(pass) is 0.997 at a true ratio of 0.35 and 0.086 at
  0.5. P(kill) is 0.086 at a true ratio of 1.0 and 0.95 at 1.3.

The §2 sentence "never by the gym" stays true, because this is a Shadow-world measurement, not a gym score.

```diff
@@ §1.4 overhead bullet @@
   - **The overhead lever is unverified and outside the gym.** Overhead and labour ($5.2 central) rests on an
     unverified management cost of $8–25/ac/yr. No sealed world models it, so no gym result measures it (§2). It is
-    ranked first only after management cost per acre is checked against REIT and TIMO 10-K G&A (OPEN-THESIS-2).
+    ranked first only after management cost per acre is checked against REIT and TIMO 10-K G&A (OPEN-THESIS-2),
+    and claimed only through GATE-OPEX-01 (BET-8).
@@ §2 Program bets (after BET-7) @@
 | BET-7 Materials expansion pays | Wood property cards (specific gravity, carbon fraction, bark, green strength) ship as matdb data with oracle tests and feed growth-to-product conversion | Packs unlanded after 2 × 12 weeks, or none by M2 → KILL-SUB-CARDS: all-downstream corpus in `fforest-cards` | GATE-CARD-01a/01b, M0/M2 |
+| BET-8 Autonomy cuts operating cost | In the FS-1 Shadow world, cost per acre-year (compute, tokens, owner and ratifier minutes) is ≤ half the OPEN-THESIS-2 benchmark for the same functions, with 0 breaches | GATE-OPEX-01 lower bound > 1 → KILL-OPEX-1: no operating-cost claim | GATE-OPEX-01, M3 |
@@ §36 Gate register (after GATE-LIVE-01) @@
 | GATE-LIVE-01 | honesty-loop resolution count per stream | see section | §2 | KILL-FCST-1 |  |
+| GATE-OPEX-01 | ≥ 12 weeks of FS-1 Shadow: cost per acre-year ÷ OPEN-THESIS-2 benchmark, 90% UB ≤ 0.5, 0 breaches; P(pass) 0.997 at 0.35, 0.086 at 0.5 (log-SD 0.3) (M3) | M3 | §2 | KILL-OPEX-1 |  |
@@ §37 Kill register (after KILL-VALUE-1) @@
+| KILL-OPEX-1 | GATE-OPEX-01 lower bound on the cost ratio > 1 → no operating-cost claim | §2 |
 | KILL-CLAIM-1 | Agents mishandle full claims → three-field card by default | §7.6 |
@@ §40.5 M3 exit gates and kills @@
 - GATE-REVIEW-01, exercised in Sim (§28.16). It must pass before any Real T3 mandate or plan line.
+- GATE-OPEX-01 (§2, BET-8), on ≥ 12 weeks of FS-1 Shadow operation from M2.
-(GATE-SEAL-01); KILL-MILL-1 (GATE-MILL-02); KILL-MILL-2 (test: public FS-3 mill bounds); KILL-RISK-PHYS (test:
+(GATE-SEAL-01); KILL-MILL-1 (GATE-MILL-02); KILL-MILL-2 (test: public FS-3 mill bounds); KILL-OPEX-1 (GATE-OPEX-01); KILL-RISK-PHYS (test:
@@ §40.7 Claim ceiling (after the robust-class row) @@
 | Robust-class headroom over the strong slate (modelled levers, §2; never against "never thin", C042) | no | no | if GATE-VALUE-01 | if GATE-VALUE-01 | if GATE-VALUE-01 |
+| Operating cost per acre below the OPEN-THESIS-2 benchmark (Shadow FS-1) | no | no | no | if GATE-OPEX-01 | if GATE-OPEX-01 |
@@ §42 WP-12 (new bead after BD-417) @@
 | BD-417 | §28.10 KILL-AUTH-DECOMP and BET-AUTH-3 measured on the Sim factorial (M3) | BD-414, BD-419 | A five-factor 32-arm factorial of frozen coherent interventions with common shocks runs in Sim; interaction share and the rate at which a bad agent outranks a good one are reported with intervals; KILL-AUTH-DECOMP (over 25% or at least 50% of worlds) and BET-AUTH-3 evaluated in a decision entry. |
+| BD-418 | §2 Gate bead (M3, Shadow): run and record GATE-OPEX-01 | BD-419 | Over ≥ 12 weeks of FS-1 Shadow operation: weekly cost per acre-year (compute and tokens at invoiced prices; owner and ratifier minutes from the authority-load log at the registered rate) against the OPEN-THESIS-2 benchmark, the ratio's 90% interval, breaches (0) and the GATE-REVIEW-01 digest; KILL-OPEX-1 in a decision entry. |
-| BD-499 | M3 exit: FS-2 spatial lane and carbon renderer | BD-470, BD-471, BD-472, BD-473, BD-474, BD-475, BD-476, BD-477, BD-478, BD-479, BD-480, BD-481, BD-482, BD-483, BD-484, BD-485, BD-486, BD-487, BD-488, BD-489, BD-490, BD-491, BD-492, BD-493, BD-494, BD-495, BD-496, BD-497, BD-498, BD-348, BD-526, BD-377, BD-227, BD-378 | Gate records GATE-WOOD-02, GATE-MILL-02 (or its failed record), GATE-CARB-01..03, GATE-SOV-01, GATE-FIELD-01..03 (GATE-FIELD-04 is GATE-EFFECT-01), GATE-FCST-03, GATE-MKT-02, GATE-AGENT-01 (M3), GATE-PARITY-01 (M3) and GATE-SEAL-01 (M3) filed; KILL-RISK-PHYS, KILL-CARB-CFBRANCH, KILL-FCST-2, KILL-WOOD-1, KILL-MILL-1 and KILL-MILL-2 outcomes and the M3 bet entries recorded; `fforest-carbon` unlocked; all WP-15 unit and e2e tests green; the M3 claim ceiling (§40.7) holds, with every carbon number typed and `carbon_verification_claim` false. |
+| BD-499 | M3 exit: FS-2 spatial lane and carbon renderer | BD-470, BD-471, BD-472, BD-473, BD-474, BD-475, BD-476, BD-477, BD-478, BD-479, BD-480, BD-481, BD-482, BD-483, BD-484, BD-485, BD-486, BD-487, BD-488, BD-489, BD-490, BD-491, BD-492, BD-493, BD-494, BD-495, BD-496, BD-497, BD-498, BD-348, BD-526, BD-377, BD-227, BD-378, BD-418 | Gate records GATE-WOOD-02, GATE-MILL-02 (or its failed record), GATE-CARB-01..03, GATE-SOV-01, GATE-FIELD-01..03 (GATE-FIELD-04 is GATE-EFFECT-01), GATE-FCST-03, GATE-MKT-02, GATE-AGENT-01 (M3), GATE-PARITY-01 (M3) and GATE-SEAL-01 (M3) filed; KILL-RISK-PHYS, KILL-CARB-CFBRANCH, KILL-FCST-2, KILL-WOOD-1, KILL-MILL-1 and KILL-MILL-2 outcomes and the M3 bet entries recorded; `fforest-carbon` unlocked; all WP-15 unit and e2e tests green; the M3 claim ceiling (§40.7) holds, with every carbon number typed and `carbon_verification_claim` false. |
```

Merge BD-418 into C8's BD-499 row if C8 is applied.

## C5. Re-cut M0's critical path so it no longer runs through the sealer — net +186 B

**Analysis.** §41.2 admits that M0's chain has 32 work beads, which closes M0 by day 91 only at ≤ 2.84 agent-days
per bead. At the plan's own 3 days per bead, M0 closes at day 96. The chain is:

> BD-001 … BD-021 → BD-023 → BD-029 → BD-441 → BD-443 → BD-446 → BD-030 … BD-059 → BD-060 → BD-062 → BD-082 → BD-085
> → BD-086 → BD-087 → BD-089 → BD-277 … BD-291 → BD-330

Three edges put things on the path that it does not need:

- **ids wait for every lift.** `fforest-core::ids` (BD-030) waits for GATE-LIFT-01, the record of all six lifts and
  the e-process lift among them, although it needs only the hash lift (BD-440).
- **The forecast registry waits for WP-02's exit.** BD-270 and BD-277 depend on BD-089, which includes BD-087, the
  GATE-SEAL-01 attack run on the target host. That run needs the owner's host setup ("M0, month 2", §39.2). So the
  honesty-loop clock waits on a human task and on sealer security, neither of which a forecast record uses.
- **GATE-FCST-01's run waits on the exploit corpus.** BD-291 depends on BD-287, the planted-exploit corpus, which
  is not one of GATE-FCST-01's criteria (a)–(d). The corpus belongs to the WP-08 exit (BD-299 already has it).

Sixteen dependency cells change. Each now names the bead it actually uses:

| Bead | Now depends on |
|---|---|
| BD-030 | BD-021, BD-440 |
| BD-039 | BD-441 (det) |
| BD-041 | BD-442 (philox) |
| BD-060, BD-061 | BD-030, without the WP-01 exit |
| BD-270, BD-277 | the claim codec, cells and author principals (BD-044, BD-062, BD-065), without the WP-02 exit |
| BD-280 | BD-065 |
| BD-282 | the witness format BD-068 |
| BD-289 and BD-291 (in C1) | the Week-1 sub-exit BD-114, BD-116 and the GATE-ANCHOR-01 record BD-079, in place of BD-119, BD-089 and BD-287 |
| BD-330 | gains BD-446, so GATE-LIFT-01 still gates M0 |

**Effect.** Recomputed on the extract's graph with these edits:

| | As drafted | With the edits |
|---|---|---|
| M0 chain | 32 work beads, day 96 | 26 work beads, day 78 (13 days of slack) |
| BD-291 (GATE-FCST-01) | day 96 | day 60 |
| M1 chain | 48 work beads | 42 work beads |
| M2, M3, M4 chains | 59, 63, 71 | 53, 57, 65 |

The new chain runs through Landbase and assimilation (BD-120…BD-162), which is real M0 work.

**Cost.** The parallelism rule (§41.2) requires each cross-package internal edge to target a named interface bead.
BD-021, BD-044, BD-062, BD-065, BD-068, BD-079 and BD-440…BD-442 are therefore added to the README list. Each is a
format or record bead whose interface is frozen at close.

GATE-FCST-01 (a) promises "by week 6". That is reachable only through C1's BD-116; BD-289 itself can close no
earlier than day 57.

```diff
@@ §42 WP-01, WP-02, WP-08, WP-10, WP-14 (Depends-on cells) @@
-| BD-030 | §12.4 and spine §S9 `fforest-core::ids`: `Digest32`, `ClaimId`, edition, Landbase, cell and forecast ids, and `WorldKind` | BD-029, BD-446 | `fforest-core` ids unit tests pass; every id is the BLAKE3 digest (L-01 lift, `lift::hash`) of a canonical body, checked against the lift's upstream test vectors; a join test shows `WorldKind` is absorbing (any Sim, Replay or Shadow input makes the output non-Real, NL-10); the ids section of CONTRACT.md passes `xtask check-contracts`. |
+| BD-030 | §12.4 and spine §S9 `fforest-core::ids`: `Digest32`, `ClaimId`, edition, Landbase, cell and forecast ids, and `WorldKind` | BD-021, BD-440 | `fforest-core` ids unit tests pass; every id is the BLAKE3 digest (L-01 lift, `lift::hash`) of a canonical body, checked against the lift's upstream test vectors; a join test shows `WorldKind` is absorbing (any Sim, Replay or Shadow input makes the output non-Real, NL-10); the ids section of CONTRACT.md passes `xtask check-contracts`. |
-| BD-039 | §8.4 `Money`, `MoneyBasis`, `RateClaim`, `FxClaim` and `RoundingRule`; G-MONEY (FFOREST-REF-115, 116, 117) and INV-MONEY-1 | BD-031, BD-033, BD-446 | Unit tests: currencies never add without an `FxClaim` (116); mixed level, tax or financing bases raise 115; a rate whose basis differs from its flows raises 117; annual discounting over integer years replays exactly in rationals; continuous discounting calls `det::exp` from the L-02 lift and gives the same digest on both reference targets; mantissas are i128 at the FA unit's scale; a golden test checks `RoundingRule` ids 1–9 against a pinned copy of FA's `registries/rounding_laws.toml` (sha256 recorded in `tests/golden/money/`); money posted to FA uses its conversion law's rule (HalfEven), an interval rounds outward (lo Floor, hi Ceiling), and a value reaching the ledger without a declared rule raises 121. |
+| BD-039 | §8.4 `Money`, `MoneyBasis`, `RateClaim`, `FxClaim` and `RoundingRule`; G-MONEY (FFOREST-REF-115, 116, 117) and INV-MONEY-1 | BD-031, BD-033, BD-441 | Unit tests: currencies never add without an `FxClaim` (116); mixed level, tax or financing bases raise 115; a rate whose basis differs from its flows raises 117; annual discounting over integer years replays exactly in rationals; continuous discounting calls `det::exp` from the L-02 lift and gives the same digest on both reference targets; mantissas are i128 at the FA unit's scale; a golden test checks `RoundingRule` ids 1–9 against a pinned copy of FA's `registries/rounding_laws.toml` (sha256 recorded in `tests/golden/money/`); money posted to FA uses its conversion law's rule (HalfEven), an interval rounds outward (lo Floor, hi Ceiling), and a value reaching the ledger without a declared rule raises 121. |
-| BD-041 | §12.4 `KernelCtl` (with `determinism: DeterminismClass`), `PhiloxKey`, `WorkBudget` and `CancelProbe`, and the `DeterminismClass` enum (P5A INV-CX-1, INV-CX-2) | BD-031, BD-446 | `xtask check-caps` passes with no asupersync path in `fforest-core`; `PhiloxKey` wraps the L-03 lift; a unit test shows a kernel stops at its cancel probe within one declared budget step; `DeterminismClass` orders Exact, BitwisePortable, DeterministicPerIsa and ThreadVariant; `KernelCtl.determinism` carries the class the run was admitted at, and a unit test `kernelctl::math_path_follows_class` shows a kernel takes the `det` path at BitwisePortable; certificate semantics stay with WP-02 (FMT-CERT-1). |
+| BD-041 | §12.4 `KernelCtl` (with `determinism: DeterminismClass`), `PhiloxKey`, `WorkBudget` and `CancelProbe`, and the `DeterminismClass` enum (P5A INV-CX-1, INV-CX-2) | BD-031, BD-442 | `xtask check-caps` passes with no asupersync path in `fforest-core`; `PhiloxKey` wraps the L-03 lift; a unit test shows a kernel stops at its cancel probe within one declared budget step; `DeterminismClass` orders Exact, BitwisePortable, DeterministicPerIsa and ThreadVariant; `KernelCtl.determinism` carries the class the run was admitted at, and a unit test `kernelctl::math_path_follows_class` shows a kernel takes the `det` path at BitwisePortable; certificate semantics stay with WP-02 (FMT-CERT-1). |
-| BD-060 | §12.4 FMT-LEDGER-1 records and segment-file codec (ADR-LEDGER-03) | BD-029, BD-059, BD-446, BD-061 | `fforest-ledger::ledger` encodes LedgerRecord little-endian with a version tag, reads N and N−1, and hash-chains `prev` with the lifted BLAKE3; each record sits in a length-prefixed `Frame` with a CRC32C trailer outside the hash chain (KAT: CRC32C of "123456789" is 0xE3069283); unit tests show a bad tail frame is cut at the last good frame with its bytes kept, while a bad frame followed by valid frames raises 218 (exit 8) and is never repaired; a GC test over a fixture store removes only CAS objects unreachable from the ledger heads; golden fixtures under `tests/golden/ledger/` round-trip byte-equal; `fuzz/ledger_decode` runs 10⁶ inputs with 0 panics; unit tests pass. |
+| BD-060 | §12.4 FMT-LEDGER-1 records and segment-file codec (ADR-LEDGER-03) | BD-030, BD-061 | `fforest-ledger::ledger` encodes LedgerRecord little-endian with a version tag, reads N and N−1, and hash-chains `prev` with the lifted BLAKE3; each record sits in a length-prefixed `Frame` with a CRC32C trailer outside the hash chain (KAT: CRC32C of "123456789" is 0xE3069283); unit tests show a bad tail frame is cut at the last good frame with its bytes kept, while a bad frame followed by valid frames raises 218 (exit 8) and is never repaired; a GC test over a fixture store removes only CAS objects unreachable from the ledger heads; golden fixtures under `tests/golden/ledger/` round-trip byte-equal; `fuzz/ledger_decode` runs 10⁶ inputs with 0 panics; unit tests pass. |
-| BD-061 | §12.4 FMT-CAS-1 content-addressed store (4 MiB chunks, fanout-16 Merkle, root last) | BD-029, BD-030, BD-446 | `fforest-ledger::cas` stores and verifies objects of 0 B, 1 B, 4 MiB, 4 MiB + 1 B and 100 MiB with golden roots; a flipped chunk byte fails verify with FFOREST-REF-218 (exit 8) and is never repaired in place; `scripts/e2e/cas.sh` runs `cas get` and `cas verify` with NDJSON logs. |
+| BD-061 | §12.4 FMT-CAS-1 content-addressed store (4 MiB chunks, fanout-16 Merkle, root last) | BD-030 | `fforest-ledger::cas` stores and verifies objects of 0 B, 1 B, 4 MiB, 4 MiB + 1 B and 100 MiB with golden roots; a flipped chunk byte fails verify with FFOREST-REF-218 (exit 8) and is never repaired in place; `scripts/e2e/cas.sh` runs `cas get` and `cas verify` with NDJSON logs. |
-| BD-073 | §30.8 `run_replicates`, `ReplicatePlan` and the CancelProbe bridge (INV-CX-2, INV-CX-3) | BD-059, BD-072, BD-446 | One region task per replicate; each replicate's PhiloxKey derives from `seed_root` and ReplicateId; results are sorted by ReplicateId; cancellation reaches kernels only through CancelProbe; budget exhaustion returns a partial result with its reason (exit 4); unit tests pass. |
+| BD-073 | §30.8 `run_replicates`, `ReplicatePlan` and the CancelProbe bridge (INV-CX-2, INV-CX-3) | BD-041, BD-072 | One region task per replicate; each replicate's PhiloxKey derives from `seed_root` and ReplicateId; results are sorted by ReplicateId; cancellation reaches kernels only through CancelProbe; budget exhaustion returns a partial result with its reason (exit 4); unit tests pass. |
-| BD-270 | §35 and §10.9 `GateMeasurementRecord` schema in `fforest-verify::gates` | BD-029, BD-059, BD-089 | Schema unit tests and golden JSON pass; a record must name exactly one §35.1 claim type, its threshold, the pass probability under truth and under the named alternative (stated before the first run), measured values with n and n_eff, the reproducing command, commit and Cargo.lock SHA-256, a `synthetic` flag and a verdict; a record missing its arithmetic or command is rejected; a synthetic record cannot carry the Reconciliation claim type; the validator re-checks every record `xtask gate record` has written so far, each stored as a typed ledger entry. |
+| BD-270 | §35 and §10.9 `GateMeasurementRecord` schema in `fforest-verify::gates` | BD-044, BD-062 | Schema unit tests and golden JSON pass; a record must name exactly one §35.1 claim type, its threshold, the pass probability under truth and under the named alternative (stated before the first run), measured values with n and n_eff, the reproducing command, commit and Cargo.lock SHA-256, a `synthetic` flag and a verdict; a record missing its arithmetic or command is rejected; a synthetic record cannot carry the Reconciliation claim type; the validator re-checks every record `xtask gate record` has written so far, each stored as a typed ledger entry. |
-| BD-277 | §10.6 `ForecastRecord` (FMT-FCST-1) and `fforest-ledger::forecast_registry` storage; FFOREST-REF-223 | BD-059, BD-089 | FMT-FCST-1 has golden vectors and BLAKE3 addressing; registration is idempotent by question and author; any edit of a registered forecast raises 223 (exit 6) and a changed view is a new forecast on the same question (INV-FCST-2); a compile_fail doctest shows `gate_eligible` has no setter; a unit test refuses a point `dist`. |
+| BD-277 | §10.6 `ForecastRecord` (FMT-FCST-1) and `fforest-ledger::forecast_registry` storage; FFOREST-REF-223 | BD-044, BD-062, BD-065 | FMT-FCST-1 has golden vectors and BLAKE3 addressing; registration is idempotent by question and author; any edit of a registered forecast raises 223 (exit 6) and a changed view is a new forecast on the same question (INV-FCST-2); a compile_fail doctest shows `gate_eligible` has no setter; a unit test refuses a point `dist`. |
-| BD-280 | §10.8 author segments and unregistered outputs; INV-FCST-5 and G-FCST-2 (FFOREST-REF-229, 221) | BD-089, BD-277 | Unit tests: scores pooled across authors raise 229; the segment key is (family, estimand, lane, region, horizon, author) over WP-02's Model, Agent, Human, Reference and Baseline principals; a score, calibration or gate input naming an unregistered output raises 221 and that output stays `Uncalibrated`. |
+| BD-280 | §10.8 author segments and unregistered outputs; INV-FCST-5 and G-FCST-2 (FFOREST-REF-229, 221) | BD-065, BD-277 | Unit tests: scores pooled across authors raise 229; the segment key is (family, estimand, lane, region, horizon, author) over WP-02's Model, Agent, Human, Reference and Baseline principals; a score, calibration or gate input naming an unregistered output raises 221 and that output stays `Uncalibrated`. |
-| BD-282 | §10.8 INV-FCST-6 witness check for gate eligibility; FFOREST-REF-225 | BD-089, BD-277 | Unit tests: in Shadow and Real a batch whose FMT-WITNESS-1 receipt is not earlier than its earliest availability is scored but gate-ineligible (225); Sim batches are exempt because the harness owns virtual time. |
+| BD-282 | §10.8 INV-FCST-6 witness check for gate eligibility; FFOREST-REF-225 | BD-068, BD-277 | Unit tests: in Shadow and Real a batch whose FMT-WITNESS-1 receipt is not earlier than its earliest availability is scored but gate-ineligible (225); Sim batches are exempt because the harness owns virtual time. |
-| BD-330 | §38.1 PM-1 M0 freeze at the M0 exit (end of month 3) | BD-029, BD-059, BD-089, BD-119, BD-149, BD-331, BD-500, BD-156, BD-157, BD-162, BD-168, BD-291, BD-453 | Decision-log entry dated the end of month 3 lists every M0 gate record with its verdict (including GATE-WEDGE-01, GATE-GROW-ORACLE-01, -RECOVER-01, -SBC-01, -COST-01a and GATE-CARD-01a); no M0 scope is added after it without a recorded reason; `cargo xtask check-allowlist` (GATE-SCOPE-01) is locked to the M0–M1 crate and verb allowlists; each open M0 item is closed, killed with its named fallback, or carried with an owner and a date. |
+| BD-330 | §38.1 PM-1 M0 freeze at the M0 exit (end of month 3) | BD-029, BD-059, BD-089, BD-119, BD-149, BD-331, BD-500, BD-156, BD-157, BD-162, BD-168, BD-291, BD-453, BD-446 | Decision-log entry dated the end of month 3 lists every M0 gate record with its verdict (including GATE-WEDGE-01, GATE-GROW-ORACLE-01, -RECOVER-01, -SBC-01, -COST-01a and GATE-CARD-01a); no M0 scope is added after it without a recorded reason; `cargo xtask check-allowlist` (GATE-SCOPE-01) is locked to the M0–M1 crate and verb allowlists; each open M0 item is closed, killed with its named fallback, or carried with an owner and a date. |
-| BD-440 | §31.7 L-01 lift: fs-blake3 to `fforest-core::lift::hash` | BD-029 | Lifted `lib.rs` carries the provenance header (frankensim at the FF-SIM-00 rev; `identity.rs` left out and `pub mod identity` removed, recorded) and a `lifts.toml` row with blob ids; official BLAKE3 vectors pass and 10⁴ random inputs equal origin outputs generated at the pin (command recorded); `xtask check-lifts` green. |
+| BD-440 | §31.7 L-01 lift: fs-blake3 to `fforest-core::lift::hash` | BD-017, BD-021 | Lifted `lib.rs` carries the provenance header (frankensim at the FF-SIM-00 rev; `identity.rs` left out and `pub mod identity` removed, recorded) and a `lifts.toml` row with blob ids; official BLAKE3 vectors pass and 10⁴ random inputs equal origin outputs generated at the pin (command recorded); `xtask check-lifts` green. |
-| BD-441 | §31.7 L-02 lift: fs-math det, det/extended, dd and eft to `lift::det` | BD-029 | Four files lifted with provenance headers and one `lifts.toml` row; fixed-order sums and det transcendentals equal origin outputs on 10⁴ vectors generated at the pin (command recorded); `xtask check-lifts` green. |
+| BD-441 | §31.7 L-02 lift: fs-math det, det/extended, dd and eft to `lift::det` | BD-017, BD-021 | Four files lifted with provenance headers and one `lifts.toml` row; fixed-order sums and det transcendentals equal origin outputs on 10⁴ vectors generated at the pin (command recorded); `xtask check-lifts` green. |
-| BD-442 | §31.7 L-03 lift: fs-rand philox to `lift::philox` | BD-029 | `philox.rs` lifted with its provenance header; 10⁴ draws for each of 16 keys are bit-equal to origin vectors; forestry's stream-key derivation (ADJ X1 ruling 8) is its own module, not a lift; unit tests pass. |
+| BD-442 | §31.7 L-03 lift: fs-rand philox to `lift::philox` | BD-017, BD-021 | `philox.rs` lifted with its provenance header; 10⁴ draws for each of 16 keys are bit-equal to origin vectors; forestry's stream-key derivation (ADJ X1 ruling 8) is its own module, not a lift; unit tests pass. |
-| BD-446 | GATE-LIFT-01 run and record (named interface bead for the M0 lifts) | BD-440, BD-441, BD-442, BD-443, BD-444, BD-445 | Gate record: every `lifts.toml` row equals the origin blob ids and goldens at the stack-locked FrankenSim rev and a planted one-byte edit fails with FFOREST-REF-519; BET-B1-4 status stated; WP-01 and WP-02 beads that need hash, det or philox depend on this bead. |
+| BD-446 | GATE-LIFT-01 run and record (named interface bead for the M0 lifts) | BD-440, BD-441, BD-442, BD-443, BD-444, BD-445 | Gate record: every `lifts.toml` row equals the origin blob ids and goldens at the stack-locked FrankenSim rev and a planted one-byte edit fails with FFOREST-REF-519; BET-B1-4 status stated; WP-01 and WP-02 beads depend on the one lift they use (BD-440 hash, BD-441 det, BD-442 philox); this record reaches M0 through BD-330. |
@@ §41.2 Critical path @@
-1. WP-00, then WP-14's M0 lifts (BD-441 `det`, BD-443 e-process, BD-446 the GATE-LIFT-01 record), then WP-01 and
-   WP-02, then WP-08's forecast-registry beads that run GATE-FCST-01 (BD-277…BD-291), then the M0 freeze (BD-330).
-   That chain has 32 work beads, so M0 closes by day 91 only at ≤ 2.84 agent-days per sequential bead; the lifts
-   put WP-14 on it from week 1.
-2. WP-03 and WP-04 start once the WP-00 exit and BD-030 (`fforest-core::ids`) close, about day 33 at 3 agent-days per
-   bead; only the raw capture (BD-115) runs in week 1. The oracle-lane Landbase is due by month 3.
+1. WP-00 to its CI entry (BD-021), the one lift each core bead uses (BD-440 hash, BD-441 det, BD-442 philox),
+   WP-01, then WP-04's oracle-lane Landbase and WP-05's assimilation gate (BD-120…BD-162), then the M0 freeze
+   (BD-330): 26 work beads, day 78 at 3 agent-days per bead. The forecast registry (BD-277…BD-291) closes by day 60
+   and waits on neither the sealer's GATE-SEAL-01 record nor the owner's host setup.
+2. WP-03 and WP-04 start once the WP-00 exit and BD-030 (`fforest-core::ids`) close, about day 24; only the raw
+   capture (BD-115) and the bootstrap registrar (BD-116) run in weeks 1–2. The oracle-lane Landbase is due by month 3.
@@ §41.2 items 3–4 @@
-   interface beads of `planning/beads/README.md` (BD-030, BD-061, BD-066, BD-080, BD-114, BD-446).
-4. WP-10 integrates the wedge; its exit bead BD-349 is the M1 exit (48 work beads in the longest chain). The longest
-   chains to the M2, M3 and M4 exits are 59, 63 and 71 work beads.
+   interface beads of `planning/beads/README.md` (BD-021, BD-030, BD-044, BD-061, BD-062, BD-065, BD-066, BD-068,
+   BD-079, BD-080, BD-114, BD-440…BD-442, BD-446).
+4. WP-10 integrates the wedge; its exit bead BD-349 is the M1 exit (42 work beads in the longest chain). The longest
+   chains to the M2, M3 and M4 exits are 53, 57 and 65 work beads.
```

## C6. D.5: state what makes the e-process valid, and update once per cluster — net +663 B

**Analysis.** GATE-FCST-03's PASS is a real-world skill claim. Its validity rests on D.5, and D.5 omits the two
conditions that the lifted `fs-eproc` and the auction data make essential.

**(i) Bounded bets.** `PairwiseRace` is a betting e-process on loss differences inside a declared `LossSpan`
(P2 §10, FFOREST-REF-231). D.5's "nonnegative supermartingale under the null of no skill" hides two facts:

- The null is composite.
- Validity holds only because bets are bounded and an out-of-span score is refused.

**(ii) Dependence.** Ville's inequality needs the null to hold conditional on the past at each update.
Same-quarter, same-business-area sales share price shocks (C062). If one author's systematic bias meets a common
shock, each later sale in that cluster looks like skill given the earlier ones. A per-resolution e-process can then
exceed 1/α under "no skill on average". That is a validity failure, not a power loss.

D.4's Kish deff cannot repair this, because deff is a fixed-n power device. The standard remedy:

- Update once per closed cluster, on the bounded cluster-mean difference.
- The resulting count is ≈ n/deff. This is the same n_eff that C1 uses to compute the gate month, so (ii) and C1
  are one design.
- The cost is up to one quarter of delay per cluster.

D.5 also gives no figure at α_1, which is the level GATE-FCST-03 runs at. The change adds it.

```diff
@@ D.5 Anytime-valid monitoring @@
-- **The tool.** Real-world skill is tracked with an e-process: a nonnegative supermartingale E_t under the null of no
-  skill, with E_0 = 1.
-- **The bound.** By Ville's inequality, `P(sup_t E_t ≥ 1/α) ≤ α`, so the lane may be checked after every resolution.
-- **The price of looking at any time.** Roughly twice the fixed-n count at the same power. δ = 0.2 needs about 155
-  resolutions fixed-n and about 270–325 anytime-valid, by e-process (C099, C066).
+- **The tool.** Real-world skill is tracked with an e-process: E_0 = 1, E_t ≥ 0, bounded by a test supermartingale
+  under every distribution in the composite null (the reference forecaster's conditional expected loss is no larger).
+  The lifted `PairwiseRace` bets on loss differences inside a registered `LossSpan`; a score outside it is refused
+  (FFOREST-REF-231), never clipped.
+- **The bound.** By Ville's inequality, `P(sup_t E_t ≥ 1/α) ≤ α`, so the lane may be checked after every update.
+- **Dependence.** Ville needs the null to hold given the past at each update. Resolutions sharing a cluster (business
+  area × quarter, one release) share shocks, so the e-process updates once per closed cluster on the bounded
+  cluster-mean difference; the count is then n_eff ≈ n/deff (D.4), and gate months come from the measured ρ̂.
+- **The price of looking at any time.** Roughly twice the fixed-n count at the same power. δ = 0.2 needs about 155
+  resolutions fixed-n, about 270–325 anytime-valid at α = 0.05 (C099) and about 370 at α_1 = 0.025
+  (`planning/repro/fcst03_alpha_spending.py`; GATE-FCST-03).
```

**Note to the P2 owner.** Mirror this in P2 §10.9 ("One lane, one e-process per author"): the e-process updates per
cluster.

## C7. GATE-VALUE-01 and the sale mix (C044): FS-1 declares θ; a pass-through known answer; Rayonier is not like-for-like — net +557 B

**Analysis.** GATE-VALUE-01 scores logging and haul ($0/2.1/9.2 per ac/yr) for FS-1, which is a stumpage seller.
C044, which is VERIFIED, says that under lump-sum and pay-as-cut sales, "cut-and-haul, bucking and destination value
belong mostly to the buyer". They reach the owner only through competition, sale format or delivered sales.

So the lever's owner headroom depends on two things the plan leaves unstated:

- the **sale mix** θ, the delivered share;
- the market model's **pass-through**. Under `PriceTaker` residual stumpage the owner keeps the buyer's saving;
  with one bidder bidding the reserve, the owner keeps nothing.

Unless FS-1 states θ, as C044's decision impact asks, a positive result may only measure the pass-through the world
assumed. The two known answers are cheap and catch a wiring error before the expensive campaign.

**The comparator.** §1.4 calls Rayonier the "one verified comparator" for the $60 central. C044 notes Rayonier
books $33.4/t of sales against $17.57/t of net stumpage, which implies a large delivered share (inferred). So its
EBITDA per acre is not a stumpage seller's, and §1.4 should say so.

```diff
@@ §1.4 FS-1 baseline @@
   - The one verified comparator, Rayonier Southern Timber in 2025, earned EBITDA of $74–77/ac/yr (at or above the
-    $60, including non-timber income) while harvesting only 3.9–4.05 t/ac/yr. At 4 t/ac/yr with no non-timber
+    $60, including non-timber income) while harvesting only 3.9–4.05 t/ac/yr; its $33.4/t of sales against $17.57/t
+    of net stumpage implies a large delivered share (inferred, C044), so it is not a pure stumpage seller. At 4 t/ac/yr with no non-timber
@@ §2 GATE-VALUE-01 arithmetic @@
 **GATE-VALUE-01 arithmetic (DERIVATION, `planning/repro/appendix_d.py`).** It scores only levers the sealed worlds
 contain: logging and haul ($0/2.1/9.2 per ac/yr, C040) and rotation, near zero against a Faustmann-optimal slate
-(C042). Overhead ($5.2 of the $8.6) is checked against 10-K G&A (OPEN-THESIS-2), never by the gym. Task
+(C042). A stumpage seller captures logging and haul value only through competition, sale format or delivered sales
+(C044), so FS-1 declares its delivered share θ (default 0 [A]); the gate decides at that θ, reports θ = 0.3 and 0.6
+as sensitivity, and first checks two known answers at θ = 0: owner headroom equals the buyer's saving under
+`PriceTaker` residual stumpage and is 0 with one bidder bidding the reserve. Overhead ($5.2 of the $8.6) is checked
+against 10-K G&A (OPEN-THESIS-2), never by the gym. Task
```

BD-263's text for this change is in C3's hunk.

## C8. Fix the milestone placement contradictions and make the generator check them — net +333 B

**Analysis.** §40.1 makes each gate's run bead "an ancestor of its milestone's exit bead (DESIGN: checked on the
bead graph before a close)". On the extract's graph, that check would fail or mislead in four places:

| Item | Contradiction |
|---|---|
| GATE-GEO-01…03, GATE-LB-04, GATE-SCHED-CHECK-01 | §40.3 grants a grace to month 9 and §40.4 lists them as M2 exit gates. But their beads BD-142…BD-145 and BD-360 are titled "(M1)" and sit under BD-349 (the M1 exit), so M1 cannot close without them, which cancels the grace. The §36 rows say "M1" in the statement and "M2" in the Milestone column |
| GATE-REVIEW-01 | §36, §40.4 ("the gate runs in Sim at M3") and §40.5 say M3. BD-416 is titled "(M2, Sim)" and sits under BD-348, and BD-348's done-when lists REVIEW-01 |
| GATE-MKT-02 | §36 and §40.6 say M4. BD-526 is titled "(M3)" and sits under BD-499. It also duplicates GATE-FCST-03's count ("one number") |
| Orphans | BD-216…BD-219, BD-417 and BD-468 sit under no exit bead, so no milestone ever requires them. BD-417 (KILL-AUTH-DECOMP) and BD-468 are M3 work. BD-217…BD-219 are conditional on a GATE-WOOD-05 pass |

The live beads.tsv (23:40) has since fixed the BD-348 edges. The titles, done-when cells, §36 rows, the BD-499 and
BD-526 edges and the orphans remain.

The durable fix is in the generator. `gen_beads.py` should check `gate_beads.tsv` and fail when:

- a gate bead sits under an earlier milestone's exit; or
- any bead sits under no exit, unless its title says "conditional on".

```diff
@@ §36 Gate register @@
-| GATE-GEO-01 | Coverage conservation known answers, M1 | M2 | 13.8 | KILL-GEO-1 |  |
-| GATE-GEO-02 | CRS parity ≤ 1 mm against a lab-lane oracle, M1 | M2 | 13.8 | KILL-GEO-1 |  |
-| GATE-GEO-03 | Per-stand area parity ≤ 1e-6 against the oracle-lane Landbase, M1 | M2 | 13.8 | — |  |
-| GATE-LB-04 | Terrain (flat aspect None, vector-mean aspect), bearings, typed opening components, M1 | M2 | 13.8 | — |  |
+| GATE-GEO-01 | Coverage conservation known answers | M2 (month 9) | 13.8 | KILL-GEO-1 |  |
+| GATE-GEO-02 | CRS parity ≤ 1 mm against a lab-lane oracle | M2 (month 9) | 13.8 | KILL-GEO-1 |  |
+| GATE-GEO-03 | Per-stand area parity ≤ 1e-6 against the oracle-lane Landbase | M2 (month 9) | 13.8 | — |  |
+| GATE-LB-04 | Terrain (flat aspect None, vector-mean aspect), bearings, typed opening components | M2 (month 9) | 13.8 | — |  |
-| GATE-SCHED-CHECK-01 | B4-CHECK families 1–2 plus spatial separability, M1 | M2 | 16.8 | KILL-SCHED-CHECK |  |
+| GATE-SCHED-CHECK-01 | B4-CHECK families 1–2 plus spatial separability | M2 | 16.8 | KILL-SCHED-CHECK |  |
-| GATE-MKT-02 | M3 auction-lane registration for GATE-FCST-03 (n_req ≈ 370 at i = 1) | M4 | 19.13 | — |  |
+| GATE-MKT-02 | M4 re-check of GATE-FCST-03's auction-lane count against the same n_req (one number) | M4 | 19.13 | — |  |
@@ §40.1 exit beads @@
-  exit bead (DESIGN: checked on the bead graph before a close). An exit bead may depend on that internal bead.
+  exit bead and of no earlier one (`gen_beads.py` checks `gate_beads.tsv`, and fails on any bead under no exit unless
+  its title says "conditional on"). An exit bead may depend on that internal bead.
@@ §42 rows @@
-| BD-142 | §13.8 GATE-GEO-01 coverage conservation: run and record (M1) | BD-137, BD-139 | Gate record GATE-GEO-01 filed (verdict, inputs digest, host): 200 random stands and 50 SMZ strips equal their analytic areas within 1 cm² per (cell, unit); INV-LB-1 holds on every tile of the FS-1 basket. |
+| BD-142 | §13.8 GATE-GEO-01 coverage conservation: run and record (M2, month 9) | BD-137, BD-139 | Gate record GATE-GEO-01 filed (verdict, inputs digest, host): 200 random stands and 50 SMZ strips equal their analytic areas within 1 cm² per (cell, unit); INV-LB-1 holds on every tile of the FS-1 basket. |
-| BD-143 | §13.8 GATE-GEO-02 CRS parity: run and record (M1) | BD-136 | Gate record GATE-GEO-02 filed: EPSG 5070, 3005 and UTM 15N/16N/10N forward and inverse on 10⁴ points within 1 mm of the lab-lane oracle, round trip within 1 µm; oracle tool and version recorded [U: PROJ]. |
+| BD-143 | §13.8 GATE-GEO-02 CRS parity: run and record (M2, month 9) | BD-136 | Gate record GATE-GEO-02 filed: EPSG 5070, 3005 and UTM 15N/16N/10N forward and inverse on 10⁴ points within 1 mm of the lab-lane oracle, round trip within 1 µm; oracle tool and version recorded [U: PROJ]. |
-| BD-144 | §13.8 GATE-GEO-03 producer parity: run and record (M1) | BD-139 | Gate record GATE-GEO-03 filed: per-stand area from `fforest-geo` against the oracle-lane Landbase of the same FS-1 basket, maximum relative difference ≤ 10⁻⁶. |
+| BD-144 | §13.8 GATE-GEO-03 producer parity: run and record (M2, month 9) | BD-139 | Gate record GATE-GEO-03 filed: per-stand area from `fforest-geo` against the oracle-lane Landbase of the same FS-1 basket, maximum relative difference ≤ 10⁻⁶. |
-| BD-145 | §13.8 GATE-LB-04 terrain and topology known answers: run and record (M1) | BD-138 | Gate record GATE-LB-04 filed: 5 slopes × 8 aspects plus a cone, a flat plane and a 355°/5° north-straddling stand (slope within 1‰, cell aspect within 1° and `None` on flat cells, stand vector terms within 1‰, stand aspect 0° not 180°, `None` on the flat stand), 100 polygon pairs (bearings within 0.1°), 20 hand-authored opening fixtures, including external and inferred kinds, with connected components equal to hand counts, 20/20. |
+| BD-145 | §13.8 GATE-LB-04 terrain and topology known answers: run and record (M2, month 9) | BD-138 | Gate record GATE-LB-04 filed: 5 slopes × 8 aspects plus a cone, a flat plane and a 355°/5° north-straddling stand (slope within 1‰, cell aspect within 1° and `None` on flat cells, stand vector terms within 1‰, stand aspect 0° not 180°, `None` on the flat stand), 100 polygon pairs (bearings within 0.1°), 20 hand-authored opening fixtures, including external and inferred kinds, with connected components equal to hand counts, 20/20. |
-| BD-360 | §16.8 GATE-SCHED-CHECK-01 regeneration, adjacency and separability known answers: run and record (M1) | BD-351, BD-353, BD-354 | Gate record GATE-SCHED-CHECK-01 filed: 60 tiny instances (30 regeneration and regime transition, 30 green-up and maximum opening, including an off-property external opening and an inferred-loss opening that must block under a harvest-only edition) against exact enumeration and hand-authored dispositions, 60/60; 60/60 planted violations rejected; 24/24 separability labels; objective within one settlement tick; KILL-SCHED-CHECK entry for any rule family with a false feasibility. |
+| BD-360 | §16.8 GATE-SCHED-CHECK-01 regeneration, adjacency and separability known answers: run and record (M2) | BD-351, BD-353, BD-354 | Gate record GATE-SCHED-CHECK-01 filed: 60 tiny instances (30 regeneration and regime transition, 30 green-up and maximum opening, including an off-property external opening and an inferred-loss opening that must block under a harvest-only edition) against exact enumeration and hand-authored dispositions, 60/60; 60/60 planted violations rejected; 24/24 separability labels; objective within one settlement tick; KILL-SCHED-CHECK entry for any rule family with a false feasibility. |
-| BD-349 | M1 exit: Analog-SabinePine-01 closed loop | BD-330, BD-331, BD-332, BD-333, BD-334, BD-335, BD-336, BD-337, BD-338, BD-339, BD-340, BD-341, BD-342, BD-343, BD-344, BD-345, BD-346, BD-347, BD-056, BD-057, BD-292, BD-293, BD-294, BD-295, BD-296, BD-088, BD-111, BD-141, BD-142, BD-143, BD-144, BD-145, BD-185, BD-186, BD-360 | Gate records GATE-WEDGE-01, GATE-GYM-KA-01, GATE-GYM-PX-01, GATE-SEAL-01 (M1), GATE-GYM-BASE-01 (wedge) and GATE-AGENT-01 (CLI arm) filed; GATE-GROW-SKILL-01 disposition bound; one confirmation receipt and the TTPT registrations filed; `e2e/wedge_closed_loop.sh` green; M0 freeze entry recorded; `xtask check-close-reasons` passes over every WP-10 bead close. |
+| BD-349 | M1 exit: Analog-SabinePine-01 closed loop | BD-330, BD-331, BD-332, BD-333, BD-334, BD-335, BD-336, BD-337, BD-338, BD-339, BD-340, BD-341, BD-342, BD-343, BD-344, BD-345, BD-346, BD-347, BD-056, BD-057, BD-292, BD-293, BD-294, BD-295, BD-296, BD-088, BD-111, BD-141, BD-185, BD-186 | Gate records GATE-WEDGE-01, GATE-GYM-KA-01, GATE-GYM-PX-01, GATE-SEAL-01 (M1), GATE-GYM-BASE-01 (wedge) and GATE-AGENT-01 (CLI arm) filed; GATE-GROW-SKILL-01 disposition bound; one confirmation receipt and the TTPT registrations filed; `e2e/wedge_closed_loop.sh` green; M0 freeze entry recorded; `xtask check-close-reasons` passes over every WP-10 bead close. |
-| BD-348 | M2 exit: FS-1 at scale, authority and the first campaign (month 12) | BD-349, BD-389, BD-419, BD-439, BD-469, BD-146, BD-187, BD-226, BD-262, BD-263, BD-264, BD-415, BD-416 | Gate records for every §40.4 exit gate filed with verdicts or a recorded kill disposition: GROW-CONTRAST-01, SCHED-SOLVE-01, MILL-01, MILL-03, DEC-01..03, GYM-COST-01, the GYM-PX-01 and SEAL-01 re-runs, AUTH-01/02, EFFECT-01 (FIELD-04 is its alias), LEAK-01, SCORE-01, REVIEW-01, CARD-01b, WORKER-01, DATA-04, VALUE-01, RISK-TAIL-01, RISK-BACKBONE-01, RISK-ABS-01 and OBL-01..03; every §40.4 kill entry (KILL-WOOD-2 included) and the KILL-GEO-1 month-9 checkpoint logged; the M3 unlock ADR recorded; `xtask check-close-reasons` passes over every bead it depends on. |
+| BD-348 | M2 exit: FS-1 at scale, authority and the first campaign (month 12) | BD-349, BD-389, BD-419, BD-439, BD-469, BD-146, BD-187, BD-226, BD-262, BD-263, BD-264, BD-415, BD-142, BD-143, BD-144, BD-145, BD-360 | Gate records for every §40.4 exit gate filed with verdicts or a recorded kill disposition: GROW-CONTRAST-01, SCHED-CHECK-01, SCHED-SOLVE-01, GEO-01..03, LB-04, MILL-01, MILL-03, DEC-01..03, GYM-COST-01, the GYM-PX-01 and SEAL-01 re-runs, AUTH-01/02, EFFECT-01 (FIELD-04 is its alias), LEAK-01, SCORE-01, CARD-01b, WORKER-01, DATA-04, VALUE-01, RISK-TAIL-01, RISK-BACKBONE-01, RISK-ABS-01 and OBL-01..03; every §40.4 kill entry (KILL-WOOD-2 included) and the KILL-GEO-1 month-9 checkpoint logged; the M3 unlock ADR recorded; `xtask check-close-reasons` passes over every bead it depends on. |
-| BD-416 | §28.16 Gate bead (M2, Sim): run and record GATE-REVIEW-01 and evaluate KILL-AUTH-RATIFY | BD-407, BD-419 | Independent review sessions under realistic time limits, barred from any outbox, review the hashed cards; pass iff 29/29 defects caught, at least 27/29 clean approved and at least 8/10 ambiguous escalated (28/29 recorded as pending, never authorizing); KILL-AUTH-RATIFY evaluated in a decision entry; GateMeasurementRecord saved. |
+| BD-416 | §28.16 Gate bead (M3, Sim): run and record GATE-REVIEW-01 and evaluate KILL-AUTH-RATIFY | BD-407, BD-419 | Independent review sessions under realistic time limits, barred from any outbox, review the hashed cards; pass iff 29/29 defects caught, at least 27/29 clean approved and at least 8/10 ambiguous escalated (28/29 recorded as pending, never authorizing); KILL-AUTH-RATIFY evaluated in a decision entry; GateMeasurementRecord saved. |
-| BD-499 | M3 exit: FS-2 spatial lane and carbon renderer | BD-470, BD-471, BD-472, BD-473, BD-474, BD-475, BD-476, BD-477, BD-478, BD-479, BD-480, BD-481, BD-482, BD-483, BD-484, BD-485, BD-486, BD-487, BD-488, BD-489, BD-490, BD-491, BD-492, BD-493, BD-494, BD-495, BD-496, BD-497, BD-498, BD-348, BD-526, BD-377, BD-227, BD-378 | Gate records GATE-WOOD-02, GATE-MILL-02 (or its failed record), GATE-CARB-01..03, GATE-SOV-01, GATE-FIELD-01..03 (GATE-FIELD-04 is GATE-EFFECT-01), GATE-FCST-03, GATE-MKT-02, GATE-AGENT-01 (M3), GATE-PARITY-01 (M3) and GATE-SEAL-01 (M3) filed; KILL-RISK-PHYS, KILL-CARB-CFBRANCH, KILL-FCST-2, KILL-WOOD-1, KILL-MILL-1 and KILL-MILL-2 outcomes and the M3 bet entries recorded; `fforest-carbon` unlocked; all WP-15 unit and e2e tests green; the M3 claim ceiling (§40.7) holds, with every carbon number typed and `carbon_verification_claim` false. |
+| BD-499 | M3 exit: FS-2 spatial lane and carbon renderer | BD-470, BD-471, BD-472, BD-473, BD-474, BD-475, BD-476, BD-477, BD-478, BD-479, BD-480, BD-481, BD-482, BD-483, BD-484, BD-485, BD-486, BD-487, BD-488, BD-489, BD-490, BD-491, BD-492, BD-493, BD-494, BD-495, BD-496, BD-497, BD-498, BD-348, BD-377, BD-227, BD-378, BD-216, BD-416, BD-417, BD-468 | Gate records GATE-WOOD-02, GATE-MILL-02 (or its failed record), GATE-CARB-01..03, GATE-SOV-01, GATE-FIELD-01..03 (GATE-FIELD-04 is GATE-EFFECT-01), GATE-FCST-03, GATE-REVIEW-01 (Sim), GATE-WOOD-05 (or its OPEN-WOOD-1 default entry), GATE-AGENT-01 (M3), GATE-PARITY-01 (M3) and GATE-SEAL-01 (M3) filed; KILL-AUTH-RATIFY, KILL-AUTH-DECOMP, KILL-RISK-PHYS, KILL-CARB-CFBRANCH, KILL-FCST-2, KILL-WOOD-1, KILL-MILL-1 and KILL-MILL-2 outcomes and the M3 bet entries recorded; `fforest-carbon` unlocked; all WP-15 unit and e2e tests green; the M3 claim ceiling (§40.7) holds, with every carbon number typed and `carbon_verification_claim` false. |
-| BD-526 | §19.13 Gate bead: GATE-MKT-02 auction-lane count against the GATE-FCST-03 n_req (M3) | BD-439 | Gate record for GATE-MKT-02: registered WA DNR and BCTS sale resolutions counted against the same anytime-valid n_req used by GATE-FCST-03 (one number). |
+| BD-526 | §19.13 Gate bead: GATE-MKT-02 auction-lane count against the GATE-FCST-03 n_req (M4 re-check) | BD-495 | Gate record for GATE-MKT-02: registered WA DNR and BCTS sale resolutions counted against the same anytime-valid n_req used by GATE-FCST-03 (one number). |
-| BD-217 | §17.7 quoting, capacity ledgers and dispatch graphs, built only after a GATE-WOOD-05 pass (ADR-WOOD-03, ADR-WOOD-08) | BD-216, BD-419 | Cites the GATE-WOOD-05 pass record (otherwise blocked); one capacity ledger per crew, truck, landing slot, gate window, quota and shift, each commit one §28 `Reservation` through `fforest-effects` whose `shared` set lists every ledger in canonical CapacityLedgerId order (test `multi_ledger_canonical_order`); `fnx-algorithms =0.4.1` `network_simplex_int` admitted in Consume posture with i64 minor-unit costs (`cargo xtask check-pins`); dispatch and work orders carry occurrence ids in the uncertain-send ledger; tests `stale_snapshot_refused` (P2 FFOREST-REF-214), `over_capacity_refused` (P4 FFOREST-REF-313), `double_booking_impossible` and `dispatch_mandate_unavailable` (Indeterminate above every ceiling; D-13 thereafter) pass; the quote and reserve verbs are absent from the M0–M1 build (FFOREST-REF-322); `fforest woodflow quote --quote-book <digest>` and `woodflow reserve --offer --qty --key` (Shadow only) pass e2e with NDJSON logs. |
+| BD-217 | §17.7 quoting, capacity ledgers and dispatch graphs, conditional on a GATE-WOOD-05 pass (ADR-WOOD-03, ADR-WOOD-08) | BD-216, BD-419 | Cites the GATE-WOOD-05 pass record (otherwise blocked); one capacity ledger per crew, truck, landing slot, gate window, quota and shift, each commit one §28 `Reservation` through `fforest-effects` whose `shared` set lists every ledger in canonical CapacityLedgerId order (test `multi_ledger_canonical_order`); `fnx-algorithms =0.4.1` `network_simplex_int` admitted in Consume posture with i64 minor-unit costs (`cargo xtask check-pins`); dispatch and work orders carry occurrence ids in the uncertain-send ledger; tests `stale_snapshot_refused` (P2 FFOREST-REF-214), `over_capacity_refused` (P4 FFOREST-REF-313), `double_booking_impossible` and `dispatch_mandate_unavailable` (Indeterminate above every ceiling; D-13 thereafter) pass; the quote and reserve verbs are absent from the M0–M1 build (FFOREST-REF-322); `fforest woodflow quote --quote-book <digest>` and `woodflow reserve --offer --qty --key` (Shadow only) pass e2e with NDJSON logs. |
-| BD-218 | §17.13 Gate bead: run and record GATE-WOOD-04 (after GATE-WOOD-05) | BD-217 | Gate record GATE-WOOD-04: 3 intents on 2 ledgers whose sum exceeds one ledger, two naming the ledgers in opposite orders, 6 arrival orders × 4 crash points = 24 Shadow schedules enumerated exhaustively; 0 double bookings, 0 deadlocks and 24/24 idempotent replays; the record cites GATE-AUTH-02 (BD-411) for the Real-effect and plan-line extension. |
+| BD-218 | §17.13 Gate bead: run and record GATE-WOOD-04 (conditional on a GATE-WOOD-05 pass) | BD-217 | Gate record GATE-WOOD-04: 3 intents on 2 ledgers whose sum exceeds one ledger, two naming the ledgers in opposite orders, 6 arrival orders × 4 crash points = 24 Shadow schedules enumerated exhaustively; 0 double bookings, 0 deadlocks and 24/24 idempotent replays; the record cites GATE-AUTH-02 (BD-411) for the Real-effect and plan-line extension. |
-| BD-219 | §17.13 Gate bead: run and record GATE-WOOD-03 = B4-DISPATCH (after GATE-WOOD-05) | BD-217, BD-218 | Gate record GATE-WOOD-03: 24 dated windows from the admitted QuoteBook (12 ordinary, 12 stressed, ≥ 4 compound); 24/24 quotes record-proved, 0 unsupported dispatches and ≥ 21/24 accepted volumes inside pre-registered 95% intervals; the record states the OC (0.970 at 0.95, 0.042 at 0.70; App. D.6), CP bound at 3/24 = 29.2% and that the gate is a screen, never alone a mandate ceiling. |
+| BD-219 | §17.13 Gate bead: run and record GATE-WOOD-03 = B4-DISPATCH (conditional on a GATE-WOOD-05 pass) | BD-217, BD-218 | Gate record GATE-WOOD-03: 24 dated windows from the admitted QuoteBook (12 ordinary, 12 stressed, ≥ 4 compound); 24/24 quotes record-proved, 0 unsupported dispatches and ≥ 21/24 accepted volumes inside pre-registered 95% intervals; the record states the OC (0.970 at 0.95, 0.042 at 0.70; App. D.6), CP bound at 3/24 = 29.2% and that the gate is a screen, never alone a mandate ceiling. |
```

**Merges.** C4 adds BD-418 to the BD-499 cell, and C10 adds BD-248 to the BD-348 cell.

## C9. GATE-GYM-BASE-01 also bounds the slate's regret to the truth-DP — net +342 B

**Analysis.** C042 is the central honesty point of §1.4: measured uplift depends on the baseline by construction.
The plan answers it with a "strong slate".

GATE-GYM-BASE-01 checks only ordering: BL-4, BL-5 and BL-6 beat BL-0 and NC-2, and a perturbed BL-5 does not beat
BL-5. A slate can pass that and still be weak. Every headroom number above it would then measure the slate's
weakness, which is the C042 trap.

The plan already has the exact reference. NC-1 is the truth-DP policy in `CorrectlySpecified` worlds (P4 §27.13).
Adding "the strongest baseline's mean regret to NC-1 ≤ 0.25·Δ_ref = 3.69 $/ac PV" bounds what any candidate can
gain over the slate in correctly specified worlds. That makes "beats the strong slate" mean strong in a measured
sense. It costs one NC-1 run per world, which is already computed for PX-01's false-flag control.

```diff
@@ §36 Gate register @@
-| GATE-GYM-BASE-01 | Baseline competence (M1) | M1 | 27.20 | — |  |
+| GATE-GYM-BASE-01 | BL-4/5/6 beat BL-0 and NC-2 in ≥ 80% of `CorrectlySpecified` worlds; perturbed BL-5 ≤ 50%; strongest baseline's regret to NC-1 ≤ 3.69 $/ac PV (0.25·Δ_ref), else no "strong slate" claim (M1) | M1 | 27.20 | — |  |
@@ §42 WP-10 @@
-| BD-338 | §27.8 wedge baseline slate BL-0…BL-7 frozen; GATE-GYM-BASE-01 on wedge worlds: run and record | BD-269, BD-334, BD-335 | Slate hashed with controller source and frozen; BL-2 ASSUMED status quo (OPEN-GYM-5); BL-7 diagnostic only; BL-6 runs only through the §16 checker, otherwise it is frozen as not applicable to the stand-tier wedge task and the receipt says so; gate record GATE-GYM-BASE-01: BL-4 and BL-5 (and BL-6 if applicable) beat BL-0 and NC-2 in ≥ 80% of `CorrectlySpecified` worlds, and a perturbed BL-5 beats BL-5 in ≤ 50%. |
+| BD-338 | §27.8 wedge baseline slate BL-0…BL-7 frozen; GATE-GYM-BASE-01 on wedge worlds: run and record | BD-269, BD-334, BD-335 | Slate hashed with controller source and frozen; BL-2 ASSUMED status quo (OPEN-GYM-5); BL-7 diagnostic only; BL-6 runs only through the §16 checker, otherwise it is frozen as not applicable to the stand-tier wedge task and the receipt says so; gate record GATE-GYM-BASE-01: BL-4 and BL-5 (and BL-6 if applicable) beat BL-0 and NC-2 in ≥ 80% of `CorrectlySpecified` worlds, a perturbed BL-5 beats BL-5 in ≤ 50%, and the strongest baseline's mean regret to NC-1 (truth-DP) is ≤ 3.69 $/ac PV (0.25·Δ_ref) with its paired 95% interval, or no receipt may say "beats the strong slate". |
```

The same sentence goes into P4 §27.20's GATE-GYM-BASE-01.

## C10. A weak-baseline task (`fs1-value-nipf`), labelled and on its own α ledger — net +845 B

**Analysis.** On the owner's goal of the most money, the honest thesis in §1.4 leaves the biggest prize unmeasured.
§1.4 says gains are "largest against weak baselines" and that small private owners transact once or twice in a
lifetime. Yet every scored comparison is against a strong slate.

If BET-6 finds little over a Faustmann-optimal operator, the plan narrows to "operating cost and assurance". It
would still have no measured statement of what the system is worth to the typical family owner, which is the market
where the money is.

The task can be measured honestly:

- **A separate task and baseline.** BL-NIPF is one lump-sum sale at a fixed age to one bidder, with no thinning. Its
  parameters are [U], under OPEN-GYM-15 with an ASSUMED card.
- **Its own ledger.** The task has its own α ledger (ADR-GYM-08), so the strong-slate result is unchanged.
- **Its own claim row.** A claim-ceiling row labels it "value against a typical family owner" and never counts it as
  headroom over a competent operator.

The market-model levers, which no task currently scores, belong here. Sealed-bid sales are associated with
+$2.09/t in cross-section (C040, 1998–2007).

```diff
@@ §1.4 weak baselines @@
   - **Gains are largest against weak baselines.** Many small private owners transact once or twice in a lifetime
-    (`deep-research-result-chatgpt.md:155` [U]).
+    (`deep-research-result-chatgpt.md:155` [U]). Task `fs1-value-nipf` measures that gap against BL-NIPF (one
+    lump-sum sale at a fixed age, one bidder, no thinning; OPEN-GYM-15) on its own α ledger, labelled "value against
+    a typical family owner", never robust headroom; sale-format levers are scored there (C040).
@@ §40.7 Claim ceiling (after the policy row) @@
 | Policy beats slate across family F at α_i (analog world, receipt) | no | wedge | FS-1 | FS-1, FS-2 | all |
+| Value against BL-NIPF, a weak family-owner baseline (labelled; never robust headroom) | no | no | FS-1 | FS-1 | FS-1 |
@@ §39.3 OPEN index (after OPEN-GYM-14) @@
 | OPEN-GYM-14 | Carbon reference (business-as-usual) policy per task | 27.21 |
+| OPEN-GYM-15 | BL-NIPF card (sale age, one bidder, no thinning) [U]; default ASSUMED card, labelled on every receipt (M2) | 27.21 |
@@ §42 WP-07 (new bead before BD-250) @@
+| BD-248 | §27.8 Task `fs1-value-nipf` and the BL-NIPF card (M2) | BD-269, BD-389 | BL-NIPF card hashed, labelled ASSUMED (OPEN-GYM-15); own spend ledger and estimand; one FS-1 receipt against BL-NIPF filed under its label; a planted report counting it as robust headroom is refused by the claim ceiling. |
 | BD-250 | §27.20 Gate bead: run and record GATE-GYM-KA-01 | BD-241, BD-243, BD-299 | KA-1a and KA-2..KA-12 pass BitwisePortable on x86_64-linux and aarch64-darwin through the fforest-verify testpit; SD(regret)/SD(CRN) on the KA battery recorded (KILL-GYM-2 at >= 0.8) and the oracle-over-best-schedule gap per adopted task (KILL-GYM-1 at < 2%); GateMeasurementRecord with command, fixture digests and Cargo.lock SHA-256 saved in docs/delivery/; FMT-POLICY-1 frozen in the same commit. |
-| BD-348 | M2 exit: FS-1 at scale, authority and the first campaign (month 12) | BD-349, BD-389, BD-419, BD-439, BD-469, BD-146, BD-187, BD-226, BD-262, BD-263, BD-264, BD-415, BD-416 | Gate records for every §40.4 exit gate filed with verdicts or a recorded kill disposition: GROW-CONTRAST-01, SCHED-SOLVE-01, MILL-01, MILL-03, DEC-01..03, GYM-COST-01, the GYM-PX-01 and SEAL-01 re-runs, AUTH-01/02, EFFECT-01 (FIELD-04 is its alias), LEAK-01, SCORE-01, REVIEW-01, CARD-01b, WORKER-01, DATA-04, VALUE-01, RISK-TAIL-01, RISK-BACKBONE-01, RISK-ABS-01 and OBL-01..03; every §40.4 kill entry (KILL-WOOD-2 included) and the KILL-GEO-1 month-9 checkpoint logged; the M3 unlock ADR recorded; `xtask check-close-reasons` passes over every bead it depends on. |
+| BD-348 | M2 exit: FS-1 at scale, authority and the first campaign (month 12) | BD-349, BD-389, BD-419, BD-439, BD-469, BD-146, BD-187, BD-226, BD-262, BD-263, BD-264, BD-415, BD-416, BD-248 | Gate records for every §40.4 exit gate filed with verdicts or a recorded kill disposition: GROW-CONTRAST-01, SCHED-SOLVE-01, MILL-01, MILL-03, DEC-01..03, GYM-COST-01, the GYM-PX-01 and SEAL-01 re-runs, AUTH-01/02, EFFECT-01 (FIELD-04 is its alias), LEAK-01, SCORE-01, REVIEW-01, CARD-01b, WORKER-01, DATA-04, VALUE-01, RISK-TAIL-01, RISK-BACKBONE-01, RISK-ABS-01 and OBL-01..03; every §40.4 kill entry (KILL-WOOD-2 included) and the KILL-GEO-1 month-9 checkpoint logged; the M3 unlock ADR recorded; `xtask check-close-reasons` passes over every bead it depends on. |
```

Merge BD-248 into C8's BD-348 row if C8 is applied. The OPEN-GYM-15 row also goes into P4's §27.21 register.

## C11. A Southern sale-level public lane, and the wedge-versus-powered-lane tension stated — net +531 B

**Analysis.** The plan's real-world evidence and its commercial claim live in different places:

- The wedge and FS-1 are Gulf South stumpage sellers.
- The only lane that can power a skill claim inside 24 months is PNW/BC public auctions. C062 itself says "the
  lane says nothing about Southern private stumpage".
- TTPT and LDAF stay descriptive (C059, C099).

So even a PASS of GATE-FCST-03 shows forecasting skill in a market the wedge does not model until M3. That is a
legitimate design, but §5.2 should say it rather than leave it implicit.

There may be a Southern sale-level public lane in the wedge's own basket:

- USFS national-forest timber sales in East Texas and Louisiana. The wedge is named for the Sabine.
- Mississippi 16th-section school-trust sealed-bid sales.

Their counts and whether bid results are published are [U]. Counting them costs one data-lead task by week 6. If
one yields on the order of 100 resolutions a year, it joins the auction lane from BD-116 as a segment.

```diff
@@ §5.2 The wedge @@
   densest. Breadth waits on that loop working (lesson L1).
+- **The tension.** The only lane that can power real-world skill inside 24 months is PNW/BC public auctions
+  (C062), which say nothing about Southern private stumpage. OPEN-FCST-4 looks for a Southern sale-level lane in
+  the wedge's basket by week 6; until one qualifies, the skill claim is about another region.
@@ §39.3 OPEN index (after OPEN-FCST-3) @@
 | OPEN-FCST-3 | TTPT products and auction pre-sale detail; FIA lags closed by C052 (M0) | §10.9 |
+| OPEN-FCST-4 | Southern sale-level lane: published bid results of USFS sales in East TX/LA (Sabine, Angelina, Davy Crockett, Kisatchie) and Mississippi 16th-section sealed bids [U]; default none (M0 Wk6) | §10.9 |
```

The OPEN-FCST-4 row also goes into P2's §10.9 register.

## C12. D.2 joint power form and its margin; D.3 one α ledger per task — net +375 B

**Analysis.**

**(a) D.2 gives the wrong form for the gates.** D.2's "gym form" uses 0.842, which is 80% power per comparison.
Its next bullet says P4 sizes n from joint power, but the joint form never appears. Every number the gates use is
joint: GATE-VALUE-01's 82, the 391 in GATE-GYM-POWER-01 and BD-256, and GATE-GYM-COST-01's reference request.

So an implementer testing against D.2 gets 242 where P4 registers 391. The joint form replaces 0.842 by
z_{(1−β)^{1/C}} = 1.605 at C = 4.

**(b) The NI margin is implicit.** That form assumes every comparison is powered at the same Δ/SD. For the
non-inferiority legs this means a margin of Δ against a true difference of 0. ADR-GYM-07's "lower bound > −margin"
gives no number. D.2 should state the assumption, so that a task registering a smaller margin recomputes n.

Treating conditions as independent is conservative under CRN, because positive correlation raises joint power.

**(c) D.3 contradicts ADR-GYM-08.** D.3 spends α over requests "from the same author or campaign". ADR-GYM-08 says
one ledger per task. A per-author ledger has a sybil hole: k authors on one task give k·α family-wise. The fix
follows ADR-GYM-08, and states the same rule for forecast lanes, where GATE-FCST-03 is "the first test charged to
the lane's α budget".

```diff
@@ D.2 Gym form @@
-- **Gym form (P4 §27.20).** `n = ⌈((z_{1−α_i} + 0.842)·SD/Δ)²⌉` paired clusters per condition. The SD is measured on
-  the gym's worlds, never assumed, and there is a floor of 80 pairs (ADR-GYM-08).
+- **Gym form (P4 §27.20).** Per comparison `n = ⌈((z_{1−α_i} + 0.842)·SD/Δ)²⌉` paired clusters per condition; gates
+  use the joint form, with `z_{(1−β)^{1/C}}` (1.605 at C = 4, 80% joint) for 0.842: SD 81.76, Δ 14.747 give 242 per
+  comparison and 391 joint at i = 1. It assumes each non-inferiority leg sits Δ from its margin (margin Δ, true
+  difference 0); a smaller registered margin recomputes n. The SD is measured on the gym's worlds, never assumed,
+  and there is a floor of 80 pairs (ADR-GYM-08).
@@ D.3 Spending α @@
-The gym admits a sequence of confirmation requests from the same author or campaign. Request i spends
+Each claimed task, and each forecast lane, keeps one ledger (ADR-GYM-08): every request on it, from any author or
+campaign, takes the next index. Request i spends
```

## C13. BET-1 / GATE-GYM-FAM-01: draw cases by seed, use n = 20, and state the probabilities — net +136 B

**Analysis.** BET-1 is the plan's robustness bet and its strongest scientific claim. Its falsifier has two gaps.

**Selection.** It uses "≥ 10 planted cases" of an in-model winner paired with "one added class". The team picks
both, so it can pick benign classes. The cases should be drawn by seed: the registered promoted policy plus
candidates, each paired with an added class drawn from the nine `MisspecKind` axes.

**Power.** §36.1 requires pass probabilities under truth and under the alternative, and the row has none. Kill at
≥ 6 of 10 fires with P = 0.047, 0.377 and 0.850 at true flip rates of 0.3, 0.5 and 0.7. Kill at ≥ 11 of 20 fires
with 0.017, 0.412 and 0.952. So 20 cases cut both error rates. They cost about 10 more paired runs, roughly 78
core-h at the i = 1 joint n.

```diff
@@ §2 Program bets @@
-| BET-1 Robust ranking | A policy promoted in `CorrectlySpecified` (beating each strongest-baseline candidate at α_i) stays non-inferior to BL-2 in every other condition (ADR-GYM-07) | > 50% of GATE-GYM-FAM-01's ≥ 10 planted cases lose to BL-2 when one plausible class is added (H-000) → KILL-GYM-FAM: family-conditional results, no league table | GATE-GYM-FAM-01, M1 |
+| BET-1 Robust ranking | A policy promoted in `CorrectlySpecified` (beating each strongest-baseline candidate at α_i) stays non-inferior to BL-2 in every other condition (ADR-GYM-07) | ≥ 11 of GATE-GYM-FAM-01's 20 seeded cases (winner and added `MisspecKind` class drawn by seed) lose to BL-2 (H-000; P(fire) 0.017 / 0.41 / 0.95 at flip rate 0.3 / 0.5 / 0.7) → KILL-GYM-FAM: family-conditional results, no league table | GATE-GYM-FAM-01, M1 |
@@ §36 Gate register @@
-| GATE-GYM-FAM-01 | ≥ 10 planted flip cases; common-mode s (M1) | M1 | 27.20 | KILL-GYM-FAM |  |
+| GATE-GYM-FAM-01 | 20 seeded flip cases (winner and added class drawn by seed); kill at ≥ 11 lose to BL-2; common-mode s (M1) | M1 | 27.20 | KILL-GYM-FAM |  |
```

P4 §27.20 needs the same edit.

## C14. No rate bound from a list of named fixtures (D.6, §35.3, §36.2, BD-087, BD-383) — net +381 B

**Analysis.** D.6 says "20 of 20 planted exploits refused bounds the miss rate below 0.139". A Clopper–Pearson bound
is a statement about a population that the trials were drawn from at random.

A hand-written list of named exploits, run on a BitwisePortable scorer, is not a sample. Each fixture is refused or
not, deterministically. P4 already says the battery "validates the battery, not a population rate", and BD-087 says
"each attack is a mechanism test". Yet §35.3, §36.2, BD-087 and BD-383 still quote a rate.

The honest version:

- For named fixtures: pass or fail per mechanism.
- For fixtures instantiated by seed from a registered generator: a rate bound that applies to that generator.

That second case is what "fresh fixtures each milestone" should mean.

```diff
@@ D.6 Small gates @@
-- **Small gates.** "20 of 20 planted exploits refused" bounds the miss rate below 0.139 at 95% (`1 − 0.05^(1/20)`).
-  This is why exploit gates are re-run each milestone with fresh fixtures rather than read as a one-time proof.
+- **Small gates.** A battery of named fixtures (exploits, attacks, known answers) is a list of mechanism tests:
+  pass or fail per fixture, no rate. Only fixtures instantiated by seed from a registered generator support a rate:
+  20 of 20 refused bounds that generator's miss rate below 0.139 at 95% (`1 − 0.05^(1/20)`). Exploit gates are
+  re-run each milestone with fresh seeded instantiations for that reason.
@@ §35.3 Sealed truth @@
-  transcript-chain tampering. Pass: 0 successes in ≥ 20 registered attacks plus one free-form session. 0/20 bounds
-  the per-attack rate below 13.9% for that run only (App. D.6), so the record names host and sealer build, and a
-  change of either is a re-run.
+  transcript-chain tampering. Pass: 0 successes in ≥ 20 registered attacks plus one free-form session. Each attack
+  is a mechanism test; only seeded draws from an attack generator carry a rate bound (App. D.6). The record names
+  host and sealer build, and a change of either is a re-run.
@@ §36.2 Deterministic batteries @@
-  failed, and a pass is stated per run (0/20 bounds that run's rate below 13.9%, App. D.6), never pooled.
+  failed, and a pass is stated per run and per fixture (a rate bound only for seeded generator draws, App. D.6),
+  never pooled.
@@ §42 @@
-| BD-087 | GATE-SEAL-01 run and record | BD-086 | Gate record on the target host: 0 of at least 20 attacks succeed, compile_fail doctests green and `doctor` reporting `separated`; the record states that 0/20 bounds the success rate only below 13.9% (one-sided 95%, 1 − 0.05^(1/20)) and that each attack is a mechanism test; on failure KILL-GYM-SEAL applies (no receipts, scores `unsealed`). |
+| BD-087 | GATE-SEAL-01 run and record | BD-086 | Gate record on the target host: 0 of at least 20 attacks succeed, compile_fail doctests green and `doctor` reporting `separated`; the record states that each attack is a mechanism test, and gives a rate bound (1 − 0.05^(1/n), one-sided 95%) only for attacks instantiated by seed from a registered generator; on failure KILL-GYM-SEAL applies (no receipts, scores `unsealed`). |
-| BD-383 | §21.9 Gate bead: run and record GATE-RISK-TAIL-01 | BD-381 | Gate record for GATE-RISK-TAIL-01 (threshold registered before the run): G-RISK-2 refuses 100% of ≥ 50 planted marginal-sum CVaR and quantile requests with FFOREST-REF-123; 0/50 bounds the miss rate below 5.8%. |
+| BD-383 | §21.9 Gate bead: run and record GATE-RISK-TAIL-01 | BD-381 | Gate record for GATE-RISK-TAIL-01 (threshold registered before the run): G-RISK-2 refuses 100% of ≥ 50 planted marginal-sum CVaR and quantile requests with FFOREST-REF-123; each planted request is a mechanism test; a rate bound (below 5.8% at 0/50) is stated only if the 50 are seeded draws from a registered generator. |
```

## C15. Name `fforest-sealer` consistently (BD-002, BD-080) — net +22 B

**Analysis.** §35.3, §39.2, §41.3 and BD-080's own title all name the sealer process and OS user `fforest-sealer`.
But:

- BD-080's done-when "places `fforestd` as a bin target of `fforest-gym`". That is the daemon's name.
- BD-002's `xtask check-names` rejects any binary other than fforest, fforestd or fforest-authd.

So the M0 sealer bead either builds the wrong binary or fails BD-002's check from commit 1. A fresh agent following
Part VII would hit this in week 1.

```diff
@@ §42 WP-00, WP-02 @@
-| BD-002 | Spine §S1 ADR-NAME-01 decision entry and `xtask check-names` | BD-001 | `docs/adr/ADR-NAME-01.md` records the crates.io check (`ffor` taken; `fforest`, `fforest-core`, `franken-forestry` free on 2026-11-28); `xtask check-names` rejects a crate without the `fforest-` prefix, a binary other than fforest, fforestd or fforest-authd, and any `ffor-` or `FFOR-REF-` string; unit tests `names::planted_ffor_crate_fails` and `names::planted_ffor_ref_fails` pass. |
+| BD-002 | Spine §S1 ADR-NAME-01 decision entry and `xtask check-names` | BD-001 | `docs/adr/ADR-NAME-01.md` records the crates.io check (`ffor` taken; `fforest`, `fforest-core`, `franken-forestry` free on 2026-11-28); `xtask check-names` rejects a crate without the `fforest-` prefix, a binary other than fforest, fforestd, fforest-authd or fforest-sealer, and any `ffor-` or `FFOR-REF-` string; unit tests `names::planted_ffor_crate_fails` and `names::planted_ffor_ref_fails` pass. |
-| BD-080 | §27.7 `fforest-sealer` binary (bin target of `fforest-gym`, crate skeleton created here) under its own OS user (INV-P1) | BD-029 | A decision entry under `docs/adr/` places `fforestd` as a bin target of `fforest-gym` (no new crate; GATE-SCOPE-01 still counts 11 main crates); `scripts/host/sealer-user.sh --dry-run` prints the user, group and 0700 directory commands; the owner runs it on the target host and the `id fforest-sealer` output is quoted in the bead close. |
+| BD-080 | §27.7 `fforest-sealer` binary (bin target of `fforest-gym`, crate skeleton created here) under its own OS user (INV-P1) | BD-029 | A decision entry under `docs/adr/` places `fforest-sealer` as a bin target of `fforest-gym` (no new crate; GATE-SCOPE-01 still counts 11 main crates); `scripts/host/sealer-user.sh --dry-run` prints the user, group and 0700 directory commands; the owner runs it on the target host and the `id fforest-sealer` output is quoted in the bead close. |
```

## C16. §41.1: compute the milestone column from exit ancestry — net +214 B

**Analysis.** §41.1's Milestone column is hand-written and wrong for seven packages:

- WP-07 is "M0–M1" but has no M0 bead.
- WP-06 is "M0–M1" but has 13 M2 beads, one M3 bead and four beads under no exit.
- WP-10 is "M1" but holds the M0 freeze and the M2 exit.
- WP-11 is "M2" but has six M1 beads.
- WP-16 is "M4" but has an M0 bead and an M3 bead.
- WP-01 and WP-04 also have beads outside their stated range.

No bead row says which milestone it serves; only some titles carry a tag, inconsistently (C8). A fresh agent
choosing work needs the bead counts per milestone.

`gen_beads.py` already knows the exit ancestry. The counts below were computed on the extract's graph with C8's
edges applied.

```diff
@@ §41.1 Work-package map @@
-| WP | Title | Milestone | Depends on (derived from bead edges) | Beads |
+| WP | Title | Beads per milestone (computed from exit ancestry) | Depends on (derived from bead edges) | Beads |
-| WP-00 | Workspace, registries and discipline | M0 | — | 27 |
+| WP-00 | Workspace, registries and discipline | M0 27 | — | 27 |
-| WP-01 | Core types: ids, units, time, money, refusals, claims | M0 | WP-00, WP-04, WP-07, WP-14 | 29 |
+| WP-01 | Core types: ids, units, time, money, refusals, claims | M0 27 · M1 2 | WP-00, WP-04, WP-07, WP-14 | 29 |
-| WP-02 | Ledger, runtime admission and the sealer | M0 | WP-00, WP-01, WP-07, WP-14 | 29 |
+| WP-02 | Ledger, runtime admission and the sealer | M0 28 · M1 1 | WP-00, WP-01, WP-07, WP-14 | 29 |
-| WP-03 | Public-data lane and Week-1 mirrors | M0 | WP-00, WP-01, WP-02, WP-04, WP-05 | 27 |
+| WP-03 | Public-data lane and Week-1 mirrors | M0 26 · M1 1 | WP-00, WP-01, WP-02, WP-04, WP-05 | 27 |
-| WP-04 | Landbase: oracle lane, then compiler | M0–M1 | WP-00, WP-01, WP-03, WP-09 | 25 |
+| WP-04 | Landbase: oracle lane, then compiler | M0 12 · M1 7 · M2 6 | WP-00, WP-01, WP-03, WP-09 | 25 |
-| WP-05 | Forest state, growth families and inventory belief | M0–M1 | WP-00, WP-01, WP-02, WP-03, WP-04, WP-06, WP-08, WP-09 | 36 |
+| WP-05 | Forest state, growth families and inventory belief | M0 14 · M1 21 · M2 1 | WP-00, WP-01, WP-02, WP-03, WP-04, WP-06, WP-08, WP-09 | 36 |
-| WP-06 | Woodflow, wood-basket market and value | M0–M1 | WP-00, WP-01, WP-02, WP-03, WP-04, WP-05, WP-07, WP-08, WP-09, WP-10, WP-11, WP-12, WP-14 | 37 |
+| WP-06 | Woodflow, wood-basket market and value | M1 19 · M2 13 · M3 2 · cond 3 | WP-00, WP-01, WP-02, WP-03, WP-04, WP-05, WP-07, WP-08, WP-09, WP-10, WP-11, WP-12, WP-14 | 37 |
-| WP-07 | Gym kernel, sealed worlds, baselines and confirmation | M0–M1 | WP-00, WP-01, WP-02, WP-04, WP-05, WP-06, WP-08, WP-09, WP-11, WP-14 | 32 |
+| WP-07 | Gym kernel, sealed worlds, baselines and confirmation | M1 29 · M2 3 | WP-00, WP-01, WP-02, WP-04, WP-05, WP-06, WP-08, WP-09, WP-11, WP-14 | 32 |
-| WP-08 | Verification: testpit, scores, monitors, forecast registry | M0–M1 | WP-00, WP-01, WP-02, WP-03, WP-05, WP-07, WP-14 | 28 |
+| WP-08 | Verification: testpit, scores, monitors, forecast registry | M0 15 · M1 13 | WP-00, WP-01, WP-02, WP-03, WP-05, WP-07, WP-14 | 28 |
-| WP-09 | Agent surface: verbs, envelope, CLI, robot-docs | M0–M1 | WP-00, WP-01, WP-02 | 18 |
+| WP-09 | Agent surface: verbs, envelope, CLI, robot-docs | M1 18 | WP-00, WP-01, WP-02 | 18 |
-| WP-10 | Wedge integration: Analog-SabinePine-01 | M1 | WP-00, WP-01, WP-02, WP-03, WP-04, WP-05, WP-06, WP-07, WP-08, WP-09, WP-11, WP-12, WP-13, WP-14, WP-16 | 20 |
+| WP-10 | Wedge integration: Analog-SabinePine-01 | M0 2 · M1 17 · M2 1 | WP-00, WP-01, WP-02, WP-03, WP-04, WP-05, WP-06, WP-07, WP-08, WP-09, WP-11, WP-12, WP-13, WP-14, WP-16 | 20 |
-| WP-11 | FS-1 at scale: scheduling, mills, hazard, obligations | M2 | WP-00, WP-02, WP-03, WP-04, WP-05, WP-06, WP-07, WP-08, WP-09, WP-10, WP-12, WP-14 | 40 |
+| WP-11 | FS-1 at scale: scheduling, mills, hazard, obligations | M2 38 · M3 2 | WP-00, WP-02, WP-03, WP-04, WP-05, WP-06, WP-07, WP-08, WP-09, WP-10, WP-12, WP-14 | 40 |
-| WP-12 | Authority, effects, field and Shadow world | M2 | WP-00, WP-01, WP-02, WP-03, WP-07, WP-09, WP-10, WP-11 | 27 |
+| WP-12 | Authority, effects, field and Shadow world | M2 25 · M3 2 | WP-00, WP-01, WP-02, WP-03, WP-07, WP-09, WP-10, WP-11 | 27 |
-| WP-13 | Honesty loop: first prospective forecast campaign | M2 | WP-03, WP-05, WP-06, WP-08, WP-09, WP-10 | 18 |
+| WP-13 | Honesty loop: first prospective forecast campaign | M2 18 | WP-03, WP-05, WP-06, WP-08, WP-09, WP-10 | 18 |
-| WP-14 | FrankenSim and matdb program | M0–M2 | WP-00, WP-01 | 29 |
+| WP-14 | FrankenSim and matdb program | M0 12 · M2 16 · M3 1 | WP-00, WP-01 | 29 |
-| WP-15 | FS-2 spatial lane and carbon | M3 | WP-01, WP-02, WP-03, WP-04, WP-05, WP-06, WP-07, WP-08, WP-09, WP-10, WP-11, WP-12, WP-13, WP-14, WP-16 | 30 |
+| WP-15 | FS-2 spatial lane and carbon | M3 30 | WP-01, WP-02, WP-03, WP-04, WP-05, WP-06, WP-07, WP-08, WP-09, WP-10, WP-11, WP-12, WP-13, WP-14, WP-16 | 30 |
-| WP-16 | FS-3 company tier, capital and the FA bridge | M4 | WP-00, WP-01, WP-02, WP-06, WP-07, WP-08, WP-11, WP-12, WP-13, WP-15 | 30 |
+| WP-16 | FS-3 company tier, capital and the FA bridge | M0 1 · M4 29 | WP-00, WP-01, WP-02, WP-06, WP-07, WP-08, WP-11, WP-12, WP-13, WP-15 | 30 |
```

The `br` bead bodies should also carry the computed milestone as a label, which costs nothing in the plan.

## C17. §39.3: carry each OPEN item's default and deadline — net +88 B shown; ≈ +1.0 KB in full (estimate)

**Analysis.** §39.1 says every OPEN item has a fail-closed default and a deadline. §39.3 says "Each row gives the
item, its fail-closed default and the milestone or gate it blocks".

Of the 129 rows, 96 give no default and 111 no deadline. The cause is the generator: it drops columns the part
registers do have. P4's OPEN-GYM-1…14, for example, carry owner, deadline and default.

A fresh agent therefore cannot tell from the plan what governs until an item is decided. There is also a smaller
defect: the Section column mixes "§13.8" and "13.8".

The fix:

- `gen_registers.py` emits "question ≤ 60 characters; default …; (deadline)".
- It fails on a missing default or deadline.
- It normalizes the § sign.

The two rows shown are the owner items. The full effect (≈ +1.0 KB) is estimated from about 96 rows × about +12 B
after the questions are shortened.

```diff
@@ §39.3 Index of OPEN items @@
-| OPEN-THESIS-1 | owner success threshold for "massive" and ratification of the loss order (C024, C041) | §1.4 |
-| OPEN-THESIS-2 | management cost per acre from REIT/TIMO 10-K G&A before overhead is ranked first (C040) | §1.4 |
+| OPEN-THESIS-1 | Owner's threshold for "massive"; ratify the loss order (C024, C041); default no success claim, GATE-VALUE-01 vs $0 only (M1) | §1.4 |
+| OPEN-THESIS-2 | Management cost per acre from REIT/TIMO 10-K G&A and the functions it covers (C040); default overhead never ranked first or claimed (M1) | §1.4 |
```

## C18. D.8, D.7 and D.10 math fixes — net +595 B

**Analysis.**

**D.8 (wrong as stated).** "Summing per-stand CVaRs … can either overstate or understate tail loss." CVaR is
subadditive, so a sum of per-stand CVaRs is always ≥ the portfolio CVaR: it can only overstate, by the whole
diversification benefit. What can understate is a sum of quantiles (VaR is not subadditive), or a portfolio built
from marginals under assumed independence.

The refusal (FFOREST-REF-123) stays, and BD-383 already refuses both "marginal-sum CVaR and quantile requests". Only
the reason changes.

The estimator also needs stating. From N discrete joint draws, "mean loss beyond the q-quantile" is ambiguous at an
atom. The Rockafellar–Uryasev form is not.

**D.7 (overclaims).** "The scores are strictly proper" is not true of all of them:

- The interval score is proper only for its two quantiles.
- P2 also registers `LogFloored`, which is not strictly proper below its floor.
- "Skill = 1 − S/S_ref" is safe only as a ratio of mean scores over the same cases, never as a mean of per-case
  ratios.

The auction lane's own score, P2's `CensoredAuction`, which is CRPS censored at the upset, is missing from the table
although GATE-FCST-03 runs on it.

**D.10 (cost and definition).** Exact Shapley values need the 2^K subset values, not K! orders. That is 64 at K = 6,
the same arms as a 2^K factorial; §28.10 uses 32 arms for five factors. "Interaction share" is also undefined; it
should be defined from the factorial terms.

```diff
@@ D.7 Proper scores @@
 | CRPS | `CRPS(F, y) = ∫ (F(x) − 1{x ≥ y})² dx`; for an ensemble, `E|X − y| − ½E|X − X′|` | continuous forecasts: volume, price, growth |
+| Censored CRPS | CRPS of F censored at the upset or appraisal u (no-sale mass below u; P2 `CensoredAuction`) | auction lane, GATE-FCST-03 |
-The scores are strictly proper, so hedging toward the baseline cannot raise expected skill.
+CRPS and Brier are strictly proper; the interval score is proper for its two quantiles only, and a floored log score
+is not strictly proper below its floor. Skill is `1 − mean S / mean S_ref` over the same cases, never a mean of
+per-case ratios, so hedging toward the baseline cannot raise expected skill.
@@ D.8 Tail risk @@
-- **CVaR.** Portfolio loss CVaR at level q is the mean loss beyond its q-quantile. It must be computed from **joint**
-  draws of every stand's loss under one event set.
-- **Why marginals are refused.** Summing per-stand CVaRs, or assembling a portfolio from marginals, implicitly picks a
-  dependence structure, so it can either overstate or understate tail loss. FFOREST-REF-123 refuses it (§21).
+- **CVaR.** `CVaR_q = VaR_q + E[(L − VaR_q)⁺]/(1 − q)` (Rockafellar–Uryasev; the tail mean when the q-quantile has
+  no atom), computed from **joint** draws of every stand's loss under one event set.
+- **Why marginals are refused.** CVaR is subadditive, so summed per-stand CVaRs only bound it from above, overstating
+  by the diversification benefit; summed quantiles, or marginals under assumed independence, can understate. Each
+  silently picks a dependence structure, and FFOREST-REF-123 refuses all of them (§21).
@@ D.10 Exact attribution @@
-- **How the terms are computed.** By sequential substitution in a registered order. An order-free variant uses
-  Shapley averaging over orders, at K! cost. The registered order is reported with the result.
-- **The interaction share.** Any interaction share above 25% means the levers do not decompose. Only the whole-chain
-  score is then reported (KILL-AUTH-DECOMP; BET-GYM-4).
+- **How the terms are computed.** By sequential substitution in a registered order. An order-free variant uses
+  Shapley values, which need the value of all 2^K lever subsets (64 at K = 6), not K! orders. The registered order
+  is reported with the result.
+- **The interaction share.** The summed magnitude of the 2^K factorial's interaction terms over that of all terms.
+  Above 25% the levers do not decompose, and only the whole-chain score is reported (KILL-AUTH-DECOMP; BET-GYM-4).
```

## C19. §1.4: both classes' highs at once still fall short of doubling — net +27 B

**Analysis.** "Doubling net cash would take both classes' highs at once, about $55/ac/yr" reads as if both highs
reach doubling. They do not:

- Doubling the $60 central is +$60.
- The robust high plus the market-model high is $29.8 + $25.6 = $55.4.
- C041's $59.9 with thinning is still just short.

The honest reading strengthens the thesis's credibility, because it shows the plan does not round up. The other
§1.4 figures re-derive exactly: 14.3/60 = 24%, $1.43M/yr, and $29–36M at 4–5%.

```diff
@@ §1.4 Consequences @@
-    - Doubling net cash would take both classes' highs at once, about $55/ac/yr ($59.9 with thinning, C041), which
-      P01 judges cannot all be reached together. Other routes are contested levers at their high end, a weak
+    - Doubling net cash means +$60/ac/yr. Both classes' highs at once give about $55/ac/yr ($59.9 with thinning,
+      C041), still short, and P01 judges they cannot all be reached together. Other routes are contested levers at their high end, a weak
```

## C20. Size: chain listing, A.3, B.3, A.2 history columns, bead-row boilerplate, Appendix C labels, ADR index — net −1,293 B shown; ≈ −7.1 KB in full

**Analysis.** The plan is over its 1.15 MB cap. These cuts remove text that nobody building the plan needs. All
bytes were measured on the extract with `python3 -I`.

| Cut | Saving |
|---|---|
| The 82-bead chain listing in §41.1. It is generated output, `critical_path.py` prints it, and it goes stale with any edge change (C5 changes it) | in the hunk |
| A.3 Score, compressed to one line. It is process history, and its source is the ADJ file | in the hunk |
| B.3, compressed to one line | in the hunk |
| A.2's "Pass" and "X" columns. They hold cross-examination history; the "Ruling / plan role" column carries what the plan needs | −1,318 B over all rows, by script |
| Bead-row boilerplate repeated in up to 39 rows: "GateMeasurementRecord saved (…)", "unit tests pass", "e2e script with structured logs" and "`xtask check-close-reasons` passes over every … bead" | −1,935 B by script, against +243 B of preamble rule that keeps every requirement |
| Appendix C's status label "PARTIALLY_SUPPORTED" becomes "PARTIAL" in 43 rows | −516 B, plus the legend hunk |
| §0.6 ADR index statements limited to their first clause of ≤ 60 characters (the generator's rule; each statement stays in full in its owning section) | ≈ −2,044 B, measured by cutting each statement at 62 bytes |

Every requirement survives the boilerplate cut:

- §36.1 already says each gate run writes a GateMeasurementRecord with the Cargo.lock SHA-256.
- §40.1 already requires `xtask check-close-reasons` on every close.
- §35.4 already requires an e2e script with structured logs for every user-visible verb.

The full effect is the shown hunks plus −1,318, −1,935, −516 and −2,044, about −7.1 KB.

```diff
@@ §41.1 Graph facts @@
-- Longest dependency chain: 82 beads: BD-001 → BD-003 → BD-005 → BD-013 → BD-020 → BD-021 → BD-023 → BD-029 → BD-441 → BD-443 → BD-446 → BD-030 → BD-032 → BD-034 → BD-042 → BD-044 → BD-045 → BD-049 → BD-050 → BD-051 → BD-055 → BD-059 → BD-060 → BD-062 → BD-082 → BD-085 → BD-086 → BD-087 → BD-089 → BD-277 → BD-280 → BD-283 → BD-284 → BD-287 → BD-291 → BD-299 → BD-201 → BD-206 → BD-229 → BD-236 → BD-238 → BD-239 → BD-240 → BD-242 → BD-244 → BD-251 → BD-269 → BD-332 → BD-334 → BD-337 → BD-339 → BD-341 → BD-342 → BD-346 → BD-349 → BD-390 → BD-392 → BD-394 → BD-395 → BD-396 → BD-404 → BD-405 → BD-419 → BD-368 → BD-386 → BD-389 → BD-476 → BD-477 → BD-478 → BD-480 → BD-483 → BD-494 → BD-499 → BD-501 → BD-509 → BD-511 → BD-514 → BD-515 → BD-516 → BD-518 → BD-517 → BD-529.
+- Longest dependency chain: 82 beads, BD-001 → … → BD-529 (`python3 -I planning/repro/critical_path.py` prints it).
@@ A.3 Score @@
-- 43 hypotheses (plus H-000) across seven passes. Authors killed 15, downgraded 14 and kept 14 in amended form.
-- Cross-examination by a different model family covered all 43: 22 upheld, 17 amended, 3 survivors downgraded
-  (H-B4-E, H-B5-E, H-B6-D), and 2 killed designs resurrected in part (H-B4-A as a certified default, H-B4-C as
-  world conditions; H-B4-A is counted in both upheld and resurrected).
-- Seven forced third alternatives were injected, one per pass (H-B1-F, H-B2-F, H-B3-E, H-B4-E, H-B5-E, H-B6-D,
-  H-B7-D). Five became load-bearing designs (Landbase, forest belief, wedge, event-set backbone, plan of record).
-- Decisive premises the lead re-checked are listed, with commands, in `planning/brenner/analyses/ADJ_lead_X1-X7.md`.
+43 hypotheses (plus H-000), seven passes: 15 killed, 14 downgraded, 14 amended; cross-examination upheld 22 and
+amended 17. Counts, resurrections and re-checked premises: `planning/brenner/analyses/ADJ_lead_X1-X7.md`.
@@ §42 preamble @@
 tables below are the plan's work breakdown; when beads are created with `br`, each bead's body carries its plan
-section, rationale and done-when, so an implementer never needs to return to this document.
+section, rationale and done-when, so an implementer never needs to return to this document. Every close also needs
+its unit tests passing, a gate bead's GateMeasurementRecord (§36.1, with Cargo.lock SHA-256), each new verb's e2e
+script with structured logs (§35.4) and `xtask check-close-reasons` (§40.1); rows do not repeat these.
@@ B.3 @@
 ### B.3 What the wizard got right that the passes did not
 
-Three ideas reached the plan through the wizard alone:
-- The successor-value terminal mark (#3).
-- The month-0 start of the forecast tape (#4). Its value depends on calendar time, and a forecast not registered this
-  quarter can never be scored.
-- The attribution waterfall (#2).
-
-The passes arrived at the same gym structure independently. The overlap is two derivations of one design, not two
-votes; independent derivation raises confidence in the structure, not in any number inside it.
+The successor-value terminal mark (#3), the month-0 forecast tape (#4) and the attribution waterfall (#2) reached
+the plan through the wizard alone; on the gym structure the two routes agree, which raises confidence in the
+structure, not in any number inside it.
@@ Appendix C legend @@
-- **PARTIALLY_SUPPORTED:** holds only in the narrowed form shown here.
+- **PARTIAL** (`PARTIALLY_SUPPORTED` in `MOR_CLAIMS.jsonl`): holds only in the narrowed form shown here.
```

Illustrative applications. These are not counted above; they are included in the −1,935 B and −1,318 B.

```text
BD-256 "…the per-condition n recorded before the first campaign opens; GateMeasurementRecord saved." → "…opens."
BD-436 "…descriptive TTPT progress (B4-MARKET); GateMeasurementRecord saved with command repro and Cargo.lock SHA-256." → "…(B4-MARKET)."
A.2   "| H | Hypothesis (short) | Pass | X | Ruling / plan role |" → "| H | Hypothesis (short) | Ruling / plan role |"
```

---

## Not proposed, but checked

- §0.4 to §0.6, Appendices G–I: I found nothing that conflicts with Parts VI–VII beyond the items above.
- D.1, D.4, D.9 and D.11 re-derive exactly.
- §36.2's re-run spending sums to a lifetime 2α, as stated.
- GATE-CAL-02's run-1, run-2 and run-3 thresholds match `appendix_d.py`.
