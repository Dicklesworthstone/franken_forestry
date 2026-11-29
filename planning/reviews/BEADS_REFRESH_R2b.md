# FrankenForestry bead refresh R2b

2026-11-28 · bead refresh pass 2 (lead subagent with three forks) · planning source refresh

This pass applied INTEGRATION_NOTES items 39–42 and the bead routes in R2_P3A_integration.md, R2_P4_integration.md
and R2_lead_integration.md. It also covered the "Second pass" list in BEADS_REFRESH_R2a.md, the 19 over-800
done_whens, and the bead-lag findings of VALIDATION_PROBE_R2.md.

The mechanism is pass 1's, and both files are append-only:

- **Field patches.** 105 rows went into `lead_patches.tsv`: 61 done_when, 16 title, 19 depends and 9 depends+, over
  74 existing beads. A whole rewrite carries the full current text as `old`; a small edit carries an exact
  substring.
- **New beads.** Five rows went into the owning writer files, at free ids inside each WP's range.

`gate_beads.tsv` is unchanged. A row there for a gate that §40 does not list makes `gen_beads.py` exit 4.

Coverage: beads checked 77 of 493. This is the routed set plus the beads it touched, not a full sweep. No ADRs were
in scope.

## New beads

| Bead | WP | Outcome |
|---|---|---|
| BD-179 | WP-05 | M0, by month 2: three FIADB fact checks on the BD-114 Week-1 snapshots, each recorded as a decision entry. Each clears its [U]/[verify] mark or keeps the plan's fail-closed default. **(1)** The `COND.SDIMAX_RMRS` fill rate for planted loblolly in TX, LA, MS and AL; where it is unfilled, the fallback is the 99th-percentile SDI, Σ tpa·(d/10)^1.605. **(2)** `PLOT.ECOSUBCD` for OPEN-LB-6; until it is confirmed, FIA plots refuse 700. **(3)** The NSVB edition pin (ADR-GROW-10); a cross-edition join refuses 258. Sits under BD-330. |
| BD-228 | WP-06 | M2 run of GATE-GROW-VOI-01 (§14.8) on BD-221's §14.7 engine at n = 4,096. **(1)** ≥ 97/100 Gaussian menus fall within 2.576·SE of the exact EVSI of the same W-point prior: P(pass) 0.982 / 0.258 / 0.008 at coverage 0.99 / 0.95 / 0.90. **(2)** An exact measurement gives EVPI, and a measurement that cannot flip a* gives `DoNotBuy` at EVSI = 0. **(3)** A missing error model refuses 714. Sits under BD-348 only. |
| BD-247 | WP-07 | M1 run of GATE-GYM-POSCTL-01 (§27.20, BET-2). A planted 14.747 $/ac candidate runs 20 campaigns at n = 473 on its own ledger. PASS needs ≥ 13/20: P(pass) 0.968 at power 0.80 and 0.132 at 0.50. A FAIL records KILL-GYM-7's trigger. A real candidate that is not promoted while the control passes is a BET-6 finding. Sits under BD-269, so it is under BD-349 and not under BD-330. |
| BD-248 | WP-07 | M2 `fs1-value-nipf` against BL-NIPF (§27.8, OPEN-GYM-15 ASSUMED card). It has its own α ledger, so `fs1-value-robust`'s index (BD-263) never moves. An under-powered request refuses 613. Rendering the result as robust headroom without a GATE-VALUE-01 PASS refuses 492 (G-CEIL-1). Receipts read "value against a typical family owner". Sits under BD-348 only. |
| BD-418 | WP-12 | M3 run of GATE-OPEX-01 (§2, BET-8) on ≥ 12 weeks of FS-1 Shadow operation from M2, with one-sided 90% t-bounds on the mean log cost ratio (df 11). Planted series at log-SD 0.3: ratio 0.35 gives an upper bound of 0.394 (PASS); ratio 1.3 gives a lower bound of 1.155 (KILL-OPEX-1). One authority breach fails at any ratio, and PASS also needs GATE-REVIEW-01 (BD-416). Without a PASS, the §40.7 operating-cost row stays "no". Sits under BD-499 only. |

## Existing beads

**Lead routes (C4, C5, C8, C14, C15) and exit beads**

| Bead | Changes |
|---|---|
| BD-002 | `xtask check-names` now allows the `fforest-sealer` binary (spine §S1; C15). |
| BD-080 | The decision entry places `fforest-sealer` as the `fforest-gym` bin target, not `fforestd`. This matches the title and the README ruling. |
| BD-030 | Depends on BD-021 and BD-440, in place of BD-029 and BD-446 (C5). |
| BD-039, BD-041, BD-073 | Each depends on the one lift it calls, in place of BD-446: BD-441 (`det::exp`), BD-442 (philox) and BD-442 (replicate keys) respectively (C5). |
| BD-060, BD-061 | Depend on BD-030 (BD-060 also on BD-061). This drops the WP-00 exit, the WP-01 exit and GATE-LIFT-01 (C5). |
| BD-270, BD-277, BD-280, BD-282 | Depend on the claim codec, cells, principals and witness format (BD-044, BD-062, BD-065, BD-068), not on the WP-02 exit. That exit includes GATE-SEAL-01 and the owner's host setup (C5). |
| BD-291 | Depends only on BD-079, BD-270 and BD-289. BD-287's corpus stays with BD-299 (C5). |
| BD-330 | Gains BD-446, so GATE-LIFT-01's M0 record still gates M0, and its done_when names it. It also gains BD-179. |
| BD-087 | GATE-SEAL-01's named attacks are mechanism tests with no rate (App. D.6, §35.3). The record names the host and sealer build, and a change of either is a re-run. The 13.9% bound is dropped. |
| BD-383 | GATE-RISK-TAIL-01's ≥ 50 requests are drawn by seed from a registered generator, so 0/50 bounds that generator's miss rate below 5.8% (App. D.6). Adds a joint-draw negative control (INV-VAL-4). |
| BD-217 | The title now reads "conditional on a GATE-WOOD-05 pass (BD-216)" (§40.1, C8). |
| BD-348 | Gains BD-228 and BD-248. The done_when adds GROW-VOI-01 (BD-228), the POSCTL-01 re-run and the labelled `fs1-value-nipf` receipt. |
| BD-349 | The done_when files GATE-GYM-POSCTL-01 (BD-247, which reaches BD-349 through BD-269). |
| BD-499 | Gains BD-418. The done_when files GATE-OPEX-01 and records KILL-OPEX-1 (C4; ARMS arms it at M3). |

**P3A routes (item 39)**

| Bead | Changes |
|---|---|
| BD-139, BD-350–BD-354 | Titles retagged from (M1) to (M2), and to "M2, by month 9" for BD-139, to match their first exit, BD-348 (C8). |
| BD-142 | Uses the §13.4 per-`CoverageAtom` 1 cm² tolerance: largest remainder, with each cell summing to 9,000,000 cm². Adds 130 on a planted tile, and the month-9 grace or KILL-GEO-1. |
| BD-143, BD-144 | Checked. Both already carry M2 and the month-9 grace, so no change. |
| BD-145 | The 20 opening fixtures name their kinds and assert both kinds and components (§13.8). |
| BD-157 | PASS terms are t_table ≤ 4.68 s on the 975-cell grid and ≤ 32 B per record. KILL-GROW-COST is logged against the 300 ns M1 trigger: 27.1 against the 27.12 core-h cap, and 74.6 core-h at 1 µs (§14.8). |
| BD-166 | Adds `hargreaves_ra_fixture` from §14.8's FAO-56 formulas: Ra = 16.6 ± 0.1 mm/d at 31°N on day 196, and PET = 4.996 mm/d at Ra = 15, tmax 30 °C and tmin 18 °C. |
| BD-168 | Uses the joint χ²_k(0.9545) region, PASS ≥ 90/100 (P 0.994 / 0.099 / 0.006). The per-coefficient count is reported only. |
| BD-182 | Maps LEGAL-01's families to codes 140 (order or age), 141, 144, 142 and 143, all exit 3 (§15.6, §15.8). |
| BD-185 | T* = 28 on §15.1's G(T) table, with margins $1.66 and $2.86/ac. The 120/3 table moves the thinned T* to 27 by $0.07. |
| BD-221 | Owns the §14.7 `VoiEstimate` engine behind `decision voi --card --measurement [--stands]` and `forest inventory voi`. Keeps KA-6, 714, 715 and 108, hands the gate run to BD-228, and drops from 802 to 790 characters. |
| BD-360 | All 60 planted violations refuse FFOREST-REF-148, with §16.8's instance families. |
| BD-361 | BET-SCHED-1 is tagged (M2) and checked by `schedule check` (148 on failure): bet ≥ 80%, falsifier < 50%. |

**P4 routes (item 41, C2/C9/C10, and R1's open list)**

| Bead | Changes |
|---|---|
| BD-236 | `ScenarioIndex` joint draws, `OwnImpact` from the §19.9 η family, `LeagueSpec`, and the KILL-GYM-5 fixture (20 seeded league worlds, each run twice with equal trace digests). |
| BD-237 | `Admitted`/`Finalized` transcript with signed heads, keyed retry and code 625 (§27.7); ≤ 800. |
| BD-239 | The terminal mark is the feasible ownership successor, with an enclosure for coupled cases. Fixture: a +$5/ac bound with $4/ac per arm becomes −$3/ac and does not promote. Each liability is assigned once (KA-10); ≤ 800. |
| BD-240 | One ledger per task, shared by its authors (INV-GYM-14). Cites §27.10's screening list to fit in 800. |
| BD-242 | `model-conditional` is printed beside the decision rather than blocking promotion. Cites §27.11's lists; ≤ 800. |
| BD-250 | KILL-GYM-1 and KILL-GYM-2 thresholds, the toy 0.744 and both fallbacks are evaluated in the KA-01 record. |
| BD-252 | Adds the crash and retry attacks at every admission and finalization boundary. Cites §27.20's battery; ≤ 800. |
| BD-256 | The J = 8 union-bound register: n = 473/583/737/857, with world-arms and core-h per i; 613 when power is unreachable. |
| BD-262 | n = 473, cap 27.12 core-h, and V_cont tables adding 2.46 core-h (M = 1,892). Adds the GATE-GYM-POSCTL-01 re-run on FS-1 and names it in the title. Drops the per-request "≤ 2× formula physics" rule, which §27.14 no longer states. |
| BD-269 | Gains BD-247. The exit text lists POSCTL-01 with its KILL-GYM-7 disposition. |
| BD-303 | Cites §11.4 as the home of the FMT-ENV-1 type; the §29.6 example validates against it (GATE-ENV-01); ≤ 800. |
| BD-304 | `fix_cmd` is a typed `CommandRef`, or null with `requires_input`. Usage recovery under 110 is tested by the `--jsno` → `--json` fixture. |
| BD-310 | Brief class order, flip-margin-then-id sort, the overflow rule, and CAS-based `--since` with re-authorization. A token budget without a tokenizer refuses 110. |
| BD-338 | The strongest baseline's mean regret to NC-1, with its paired 95% interval, must be ≤ 3.69 $/ac PV, or no receipt says "beats the strong slate" (C9). |
| BD-396, BD-397, BD-404 | `prepare --dry-run`/`--reserve` and `effect revoke`. The dispatch-claim states, the `intent_digest` conflict (314) and the finality-proof closure (328). The §28.15 list verbs. The stale ADJ X5-7 clause is dropped. |
| BD-400 | The Label lattice cites §28.11, not App. F.3 (D-03); ≤ 800. |
| BD-401 | Adds the NL-2 cap for claims with a Value or Selection edge to the assertion (§28.12, §7.5). |
| BD-234, BD-259, BD-313 | Checked; already current: 624 and its limits; SURR contingent on KILL-GROW-LIFT; 12/12/12/12 probes. |

**Over-800 done_whens (all 19 now ≤ 800)**

| Bead | Changes |
|---|---|
| BD-192 | 1,156 → 774. The toy known answer ($29 against greedy $23) and the 1% certified-gap fallback cite §17.4, not B4:127–128. |
| BD-201 | 852 → 784. TTPT cadence follows §10.4 and OPEN-MKT-1. Names §19.4's LDAF revision fixture: $62.48 → $44.96/MBF, logged under 270. |
| BD-202 | 894 → 770. The confirmation continuation follows §27.9: a table for separable stands and a feasible rollout for coupled ones. The old text said "TabulatedContinuation only", which is stale. |
| BD-220 | 1,009 → 779. Names §26.4's VaR95 $0 / CVaR95 $800k fixture and §26.10's codes as outcomes. |
| BD-380, BD-382 | 1,243 → 774 and 835 → 762, citing §21.4–§21.7 and §23.4–§23.5. |
| BD-480 | 879 → 779. The title moves from §22.5 (rights bundles) to §22.4 and §22.6. |
| BD-504, BD-508, BD-511, BD-516 | 1,006 → 781, 1,157 → 772 (cases cited to §34.3 (1)–(13)), 815 → 794 (§25.7 KA-ACCT-1/2) and 808 → 774. |
| BD-221, BD-237, BD-239, BD-240, BD-242, BD-252, BD-303, BD-400 | Covered in the route tables above. |

**Probe bead-lag (VALIDATION_PROBE_R2)**

| Bead | Changes |
|---|---|
| BD-274 | Wraps `BettingEProcess`, `PairwiseRace` and `MondrianConformal`, and builds every §10.6 `Monitor` variant over `BlockPair`. R2 removed `BernoulliMixtureCs`, `GaussianMixtureCs` and `e_benjamini_hochberg` from §10.6. Adds a bet and wealth fixture against `planning/repro/cal_gates.py` and one update per block. The null runs are BD-275's. |
| BD-273 | An adjacent lag found while fixing BD-274: §10.6's `ScoringRule` is `LogDiagnostic` and `AuctionOutcome`, not the floored log and `CensoredAuction`. Adds the 0.0280 against 0.0230 nats floor fixture and the four auction KAT cases. |
| BD-431 | Drops the removed `resolver score` and `resolver report`. States §33.7's `list` and `snapshot` outcomes: the mirror role only, 304 for an agent, no power fields, and G-PUBAUTH 320. |
| BD-432 | INTEGRATION 42 ruling: WP-13 settlement runs through WP-08's `fforest-verify::scores` and `::monitors`, with no second scorer and no `fforest-ingest` link (§30.5). Adds `AuctionOutcome` with `LossSpan`, 231, 256, one update per closed block and a byte-identical replay. |
| BD-420 | Rows are §33.4's `ResolverSourceSpec` with its eight fields, one per §33.9 lane (MTBS included). P2 §10.9 owns power and eligibility, so those fields are gone from the row. |
| BD-449, BD-006 | Add §32.11's FFOREST-REF-539. BD-006's §30–§34 list becomes 515–527, 530–539, 560–563 and 570–571, P5A's live register. |
| BD-522 | The plan has no "Goodhart alarm". The planted over-harvest is G-QOE-1 class 1 (harvest > 1.10 × §16 sustainable yield, §25.3), with 198 on a recurring score (§26.6), and the bead gains BD-516. "Shadow prices" is dropped from the e2e output (deferred, below). |

BD-090 and BD-281 already used `ResolverSourceSpec`, so they needed no change.

## Gates ready to move into Exit-gates blocks

Each gate below now has a run bead under the right milestone exit bead and under no earlier one. Lead: move each
gate into its block and append its row(s) to `gate_beads.tsv` in the same change, and drop the separate "Positive
control" line, "Also due at M2" line and "Shadow operating cost" paragraph. If you move a gate without its row, or
add a row without moving the gate, `gen_beads.py` exits 4.

| Gate | Block | `gate_beads.tsv` row (tab-separated) |
|---|---|---|
| GATE-GYM-POSCTL-01 | §40.3 Gym row | `M1	GATE-GYM-POSCTL-01	BD-247	` |
| GATE-GYM-POSCTL-01 (re-run on FS-1) | §40.4 Gym row | `M2	GATE-GYM-POSCTL-01	BD-262	re-run on FS-1 in the same bead as GATE-GYM-COST-01` |
| GATE-GROW-VOI-01 | §40.4 Growth and schedule row | `M2	GATE-GROW-VOI-01	BD-228	` |
| GATE-OPEX-01 | §40.5 bullet list | `M3	GATE-OPEX-01	BD-418	` |

All four were simulated together on a copy of the final live tree, with those P7 edits and the four rows. The result
was `gen_beads.py` exit 0, with 117 exit-gate runs matched. The bead titles carry the (M1), (M2) and (M3) tags that
gen_beads checks. Placement was checked by ancestry:

- BD-247 is under M1 and not under M0.
- BD-228, BD-248 and BD-262 are under M2 and not under M1.
- BD-418 is under M3 and not under M2.

## Deferred to round 3 (part and section; nothing invented in beads)

| Part | Section | Missing (bead) |
|---|---|---|
| P2 | §10.6, §10.8 | BD-274's gaps, all lifted from the probe:<br>• `BlockPair`'s down arm at null mean 1 − m;<br>• `BettingEProcess`'s μ̂ and σ̂² floor, stated only in `cal_gates.py`;<br>• `LossSpan`'s fields;<br>• `Aoa`'s di formula and threshold;<br>• `Staleness` max_age, and `Days`;<br>• a default `Race` alarm;<br>• a code for `Conformal` on non-exchangeable strata.<br>`PairwiseRace` and `MondrianConformal` are cited only to fs-eproc lines. |
| P2 | §10.3, §10.6 | ADR-FCST-04's conservative missing-slot value, the weight of slots in unequal clusters, and the settlement receipt's fields (BD-432). |
| P2 | §10.6 | `ForecastRecord.vintage`'s comment still names P5B's `ForecastStreamSpec`; §33.4 calls it `ResolverSourceSpec` (BD-420). |
| P2 | §10.6, §10.8, §12.4 | BD-276, unchanged:<br>• the `InvestigationCase` types and states;<br>• the h₀ debit and its 0.05 floor;<br>• the agent-close code;<br>• `SegmentKey`'s raw/corrected field;<br>• the Rearmed epoch rule.<br>It is still cited to `mining §10.5`. |
| P2 | §8.4; §11.4–§11.5 | A domain-generic `ValidityBox` (BD-449, BD-464). The `Epistemic` sub-types, the empty-`data` `decision_grade` case and the noclaim allowlist registry (BD-052, unchanged). |
| P3A | §15.8 | GATE-REG-LEGAL-01 quotes 4.9% for 60 hand-authored specs. App. D.6 says named fixtures carry no rate (BD-182 follows the part). |
| P3B | §17.11 | No code for one stem feeding two patterns in one draw (BD-192 cites 160 through INV-WOOD-5). |
| P3B | §20.8, §20.10 (with P4 §27.9) | No code for a continuation that is neither a registered table nor a feasible rollout (BD-202). |
| P3B | §20.4, §20.8, §20.10, §26.6, §26.8 | BD-522's gaps:<br>• how `kpi_prices`/shadow prices are computed on a binary program;<br>• the financing inputs and the CVaR loss L_s;<br>• `liquidity_floor` against `Covenant::MinCash`;<br>• an infeasible-program code;<br>• the `MandateObjective` fields and seven undefined types. |
| P3B | §17.5–§17.12; §19.3, §19.7, §19.9, §19.13; §18.9 | BD-212, BD-200 and BD-105's market-side types: the probe's road, reconciliation, clearing and exclusion gaps. These beads are unchanged. |
| P3C | §21.9 and sibling gate tables | GATE-RISK-TAIL-01 states a 0/50 rate without a seeded generator. BD-383 now requires one. The same pattern appears in GATE-CARB-03 and GATE-OBL-02 (0/50) and in GATE-RISK-ABS-01 and GATE-FA-03 (0/200). Their beads (BD-484, BD-387, BD-385, BD-507) still quote those rates as the part does. |
| P3C | §25.3, §25.4, §25.7 | BD-504's gaps:<br>• `SlotState` has no `Sent`;<br>• `Imported` holds one `DocOid`;<br>• the outbox signer is unspecified;<br>• the FMT-FAKEY-1 grammar is incomplete;<br>• `MoneyLeg`, `SlotKey`, `SlotFamily`, `PeriodId`, `DocOid`, `EntryRef` and `AttestRef` are undefined, and `Digest` is used for `Digest32`;<br>• OPEN-ACCT-4 has no test contract.<br>BD-512's §25.3–§25.5 elimination gaps are unchanged. |
| P4 | §27.20 | "(0/20 bounds a rate only below 13.9%)" contradicts App. D.6 and §35.3 (BD-087). The M1 POSCTL worlds and their cost are not stated; only ≈ 271 core-h at FS-1 is (BD-247). |
| P4 | §27.8, §27.20 | No sizing rule or known answer for `fs1-value-nipf` (BD-248). |
| P5A | §32.5, §32.10, §32.11 | BD-449's gaps:<br>• the inline `material-tsv-v1` grammar, now cited to `matdb_pack.rs:123`;<br>• the `CardClaim` value, basis and uncertainty types;<br>• GTR-190's `specific_gravity_green_basis` mapping;<br>• 538's spatial keys.<br>§32.8's SURF-1 framing is unchanged (BD-464). §30.5's FMT-MILLU-1 crossing is unchanged (BD-105). |
| P5B | §33.1, §33.4, §33.7, §33.8 | BD-105's layering and step-4 gaps, and BD-052's `DataLaneProvenance` struct. Both beads are unchanged. |

## Lead follow-ups

- **README interface list (the 13 warnings).** The C5 edges target BD-021, BD-044, BD-062, BD-065, BD-068, BD-079 and
  BD-440–BD-442. None of these is yet a named interface bead in `planning/beads/README.md`. This pass may edit only
  the bead TSVs, so `gen_beads.py` prints 13 §41.2 warnings, listed in Checks. Its exit stays 0. They clear once the
  lead adds those nine rows to the README's interface table, as R2_lead_integration item 1 asks.
- **Critical path (§41.2's generated line).** M0 falls from 33 to 28 work beads (day 99 → 84), M1 from 49 to 47,
  M2 from 60 to 58, M3 from 64 to 62 and M4 from 72 to 70. BD-030 closes about day 30 (was 36). The review expected 26
  work beads and day 78, on a graph without pass 1's BD-028 → BD-010 edge. The remaining WP-00 → BD-030 path runs
  through BD-440's dependency on BD-029, the WP-00 exit. Pointing BD-440–BD-442 at BD-021 would cut further, but no
  report routed that, so it was not done.
- **Verb map.** Existing verb spellings were left as they were. New text cites verbs as the current parts spell them
  (for example `data resolver list`). All 27 remaining xref problems are old spellings in bead rows (Checks).
- **gen_beads rule (C8).** A failure on "a bead under no exit unless its title says 'conditional on'" is a change
  to `gen_beads.py` and was not made. No bead is under no exit today.
- **Optional.** BD-218 and BD-219 still read "(after GATE-WOOD-05)". They sit under BD-499, so the §40.1 title rule
  does not bind them.

## Checks

| Check | Result |
|---|---|
| `python3 -I planning/beads/assemble_beads.py planning/beads` | Exit 0; 493 beads. |
| `python3 -I planning/beads/gen_beads.py planning/beads --p7 planning/plan_parts/P7_lead.md` | Exit 0: 493 beads, 1,441 edges, 0 cycles and 0 unknown dependencies, with 113 mapped exit-gate runs. Stderr has 13 §41.2 warnings, all C5 edges onto the interface beads awaiting the README update: BD-030 → BD-021 and BD-440; BD-039 → BD-441; BD-041 → BD-442; BD-073 → BD-442; BD-270 → BD-044 and BD-062; BD-277 → BD-044, BD-062 and BD-065; BD-280 → BD-065; BD-282 → BD-068; BD-291 → BD-079. |
| `python3 -I planning/tools/assemble_plan.py --check` | `problems=0`, and no done_when over 800 (19 before). Prose 919,655 B; §42 260,114 B (253,122 before). |
| `assemble_plan.py --out $BUILD_SSD/tmp/beads2/plan.md` then `check_xrefs.py --plan` on it | Exit 8, `xref problems=27` (refs 0, ids 0, uncited 0, verbs 27). All 27 are pre-verb-map spellings in 21 bead rows. A no-proposal baseline at the same moment gave the identical 27: the parts took `R2_VERB_MAP.tsv` at 11:42, and the beads await it. On a replica with these changes, `apply_verb_map.py --beads-only --write` followed by reassembly gives `xref problems=0`, and every done_when stays ≤ 800. |
| Append-only audit | The byte prefixes of `lead_patches.tsv` and `beads_WP-05/06/07/12.tsv` match their pre-apply copies, and `gate_beads.tsv` is unchanged. New ids BD-179, 228, 247, 248 and 418 were free in their ranges. No file was deleted and no Cargo command was run. |
