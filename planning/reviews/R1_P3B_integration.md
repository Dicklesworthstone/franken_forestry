## R1 integration of P3B (Part III-B, §17–§20 and §26)

Sources:
- `planning/reviews/R1_agy_P3B.md` (Gemini's review, R3-01…R3-22).
- `planning/reviews/R1_rulings.md`, last table (binding).
- Lead items: GATE-DEC-04 as an alias of GATE-ACCT-02 (P3C §25: 9 classes, n = 142 per arm); KA-1a/KA-1b exact
  cents; GATE-MILL-02 = M3 (E7); MOR item 25e in `INTEGRATION_NOTES.md` (TTPT/LDAF revisions, first-publication
  snapshots, TTPT bimonthly at 6 a year).
- `planning/reviews/R1_lead_integration.md`, items for cc_1 (beads) and P3B.

Everything was integrated in place in `planning/plan_parts/P3B.md`, and no file was deleted. Pre-edit copies of
P3B, the two bead files, `gen_beads.py`, `README.md` and `lead_patches.tsv` are in the writer's scratchpad. Checks:
- `python3 -I planning/beads/assemble_beads.py planning/beads`: 482 beads, exit 0.
- `python3 -I planning/beads/gen_beads.py planning/beads`: exit 0, with the new milestone-closure check (113 runs).
- `python3 -I planning/tools/assemble_plan.py --check`: problems=0. The size warning stands (plan over 1.15 MB).
- `check_xrefs.py` on the assembled plan: P3B 0 problems (was 18); `beads_WP-06` and `beads_WP-11m` 0.
- Every P3B line is ≤ 120 characters; the body carries no review history.

### Wholeheartedly

| Ruling | Change in P3B | Why I agree |
|---|---|---|
| R3-01 | One acyclic digest graph, PolicyArtifact → PlanCertificate → DecisionCard → PlanOfRecord (§26.3 "The digest graph"); GATE-DEC-03 mutates in that order | A digest cannot contain the digest of its own descendant; the old chain could not be computed |
| R3-05 | `TerminalValueRule` = TabulatedContinuation (default BL-4, §27.9), FiniteHorizonWithRollout, LevBareLand, AppraisalCrossCheck; confirmation accepts only the first; GATE-GYM-TV-01 replaces the phantom GATE-MARK-01/02 | A confirmation needs a continuation the gym has verified |
| R3-06 | `TailField` (VaR95, CVaR95, breach probability, bounds, estimator, or Indeterminate with its path); D-13 cited for dispatch (δ ≥ $1.50/t or pooling) | VaR95 is $0 for a 4% chance of a $1m loss while CVaR95 is $800k: VaR alone hides the tail |
| R3-07 | Every gate and kill header reads "Mn [month n]"; no "M6", "M9–M12" or "M24" remains | Spine §S3 |
| R3-08 | ExactQty, MeasurandId, MoneyBasis, RateClaim and `Interval<ForestTime>` replace PriceBasis, Qty, ForestSpan and TimeWindow | One unit, money and time vocabulary (P2 §8) |
| R3-09 | `EconomicCapRule { curve, steps }`; CostCurveCard `period`; `InternalTransferValuation` → §25.3 class 3; MillProcessCard `requirements` (§23) | A closure is not serializable, and internal logs are the QoE class P3C defines |
| R3-10 | Woodflow holds `ScaleTicketRef` from `fforest-core::ids`, not `fforest-field::ScaleTicket` | An M0–M1 module must not embed an M2 crate |
| R3-11 | All five refusal tables use Code, Guard, Name, Exit, `fix_cmd` / `fix_hint`; next_actions use registered verbs (`market stress`, `decision voi`, `effect prepare`) | R-06; an agent can act on every refusal |
| R3-12 | §19.4 tiers per App. E (TTPT and LDAF T3 facts-only, BCTS and BC manuals T2 OGL-BC, BLM, PPI and FIA T1, filings T3); KILL-FF-DATA → KILL-DATA-01; Resolute AD 13.13% | The licence guard enforces these tiers, so the text must match them |
| R3-13 | KA-1a $333.53/−$366.47, KA-1b (thinned, with carry) $436.85/−$263.15, thin +$103.32; exact rationals stored | A gate cannot match an exact rational against a rounded decimal |
| R3-18 | B = 1,000 world resamples (MC SE 0.013); cost stated as ≤ 5% of GATE-GYM-COST-01's 22.4 core-h | B = 200 calls a 0.82 selection fragile 20.2% of the time |
| R3-19 | Agent-view fields are Claims in FMT-ENV-1 `data` (INV-ENV-2); "model value under stated assumptions; not an appraisal" (OPEN-ENV-1) | One envelope rule for every surface |
| R3-20 | GATE-WOOD-04: opposing lock orders, 24 schedules enumerated exhaustively, 0 deadlocks; GATE-WOOD-05 checks P5B 251 and P4 301/302/303; multi-ledger commits in canonical CapacityLedgerId order; quote and reserve absent from the M0–M1 build (FFOREST-REF-322) | Atomicity is only shown if the deadlock case is in the schedule set |
| R3-21 | HHI evaluated at base prices and at each stress world's prices | Radius depends on price, so a base-price HHI understates stress concentration |
| R3-22 | §22.5 rights-bundle compatibility (P3C REF-124, ADR-CARB-06); parcels and income class on CapitalCandidate; ContractState and DegradeRule; KILL-WOOD-2 uses a delivered-only, mix-bridged 10-K check | Each seam had a type on one side only |
| Lead | GATE-DEC-04 is an alias of GATE-ACCT-02 with no pass rule of its own; P3B supplies 2,916 FS-3 fixtures over 9 classes | One gate, one record |
| Lead | GATE-MILL-02 (M3 [month 18], after OPEN-MILL-1); KILL-MILL-1/2 at M3 | E7 |
| MOR 25e | Outcomes resolve from hashed first-publication snapshots; a TTPT or LDAF revision is a new P5B 270 event (LDAF example $62.48 → $44.96, −28%); TTPT bimonthly, 6 a year | Scoring against revised numbers would let a forecast be graded on data it could not have seen |

### Somewhat

- **R3-02.** I accept e-processes only and TTPT as monitor-only. I re-derived the cadence: 6 issues a year give
  10–11 releases by month 24, and × 5 products (OPEN-MKT-1 default, §33.9) that makes 50–55 slots. The review
  defaults to m = 3 and marks m = 5 [U]. n_eff is 50–55 at ρ = 0 and 11.9–13.1 at ρ = 0.8 (C059's 12–55). The
  pass rule is operational (≥ 10 releases, ≥ 90% of slots resolve) and skill reads "not powered". The MAE pass
  rule is gone; B4's version passes a no-skill forecaster 45% of the time.
- **R3-03.** I retire 164 (→ P4 313/327, P2 214), 170 (→ P2 210 `domain.furnish`) and 196 (→ P2 108) as tombstones,
  and also 168 (→ P2 210 `domain.region`), which the review missed. 171 stays, as ruled.
  - The review would retire 165 and 173 into P2's 101. I keep them, because P2 §9.5 says an owner's specialised
    conservation code fires instead of 101, and their fixes differ.
  - 161 becomes exit 3 (prerequisite unmet); an expired offer refuses P2 214 (exit 6).
  - 166 now covers only an identified gap. A gap that no measurement separates refuses P2 104.
- **R3-04.** I accept the alias, but not the review's 9 × 4 deterministic cases plus 36 clean twins. P3C §25.7's
  R2-01 sizing governs: per class, 20 + 20 unambiguous fixtures and 142 + 142 perturbed ones, 2,916 in all, and each
  perturbed arm passes 0.9976 at the 0.98 spec. Deterministic cases pass with P = 1, so they cannot size the gate.
- **R3-14.** I accept, after re-deriving every OC.
  - The review publishes OCs for GATE-WOOD-03 (≤ 2/24 misses: 0.884 at 0.95) and GATE-MILL-02 (≤ 2/20: 0.925) that
    fail R2-01's own ≥ 0.95 at spec, yet keeps those thresholds. P3B now uses ≥ 21/24 (0.970 at 0.95, 0.042 at
    0.70) and ≥ 17/20 (0.984 at 0.95, 0.044 at 0.65). Both state the honest gap: 0.264 and 0.411 at 0.80.
  - GATE-DEC-01: the review's configuration-level OC (≤ 4/36 failing configurations: 0.968 / 0.034) is right.
    Adding "≤ 8/144 instance misses" makes the rule's OC depend on an unstated within-configuration model, though.
    If instances fail independently at 0.95, a configuration succeeds with 0.95⁴ = 0.815 and the rule passes only
    0.176. P3B states the spec at configuration level (a configuration fails if any instance misses) and drops the
    instance cap.
- **R3-15.** I accept `supersedes`, `world`, LineTolerances (price, volume, window) and RuleEditionIds. I decline
  `lease_ttl` on PlanLine. P4 §28.7 owns leases (R-20), and a lease belongs to the reservation, not the plan line, so
  a second copy could disagree. The ReliefPending send-time recheck is §28.7's too.
- **R3-16.** As ruled. The arc weight is netback − λ_d·q. DP vertices are discrete cut heights, so non-linear log
  rules score each log exactly. Each master solve files a duality-gap receipt; above tolerance it falls back to exact
  DP or reports a bound. Regret uses the same prices and duals, and λ_d = 0 until §16's unlock.
- **R3-17.** I accept k = 0 → NotRun and one pre-registered window, the first release after the effective date. The
  old ±2-release window passes a no-information family 96.9% of the time per event; the new OC is 0.5^k (0.031 at
  k = 5). I decline the review's `HindcastOnly` admission on archived 2010–2026 events. ADR-FCST-06 lets the
  honesty loop prune only on prospective evidence, so archived events may lower discovery weight but cannot decide
  admission.

### Not at all

None. Each partial disagreement is listed above.

### Where the reviewer is wrong

1. **Auction-lane count (review :1587).** 13 M m³ / (29,218 to 7,978 m³ per sale) = 445–1,630 BCTS sales a year
   uses the superseded 13 M m³ input. BCTS sold 4.62 M m³ in FY2024–25 (§33.9; C062). P5B §33.9 gives ≈ 190 BCTS
   sales (including no-bids) plus ≈ 100 WA DNR, ≈ 290 a year. `repro/fcst03_alpha_spending.py` gives 291 a year and
   436 by month 18.
2. **n_req.** The review's ≈ 325 anytime-valid figure is the α = 0.05 value (319–327). The lane's first charged test
   at α_1 = 0.025 needs 368–375, about month 15.2–15.5. P3B now states both (§19.13).
3. **R2-01 OCs for WOOD-03 and MILL-02, and the DEC-01 instance cap** (R3-14 above).
4. **168 left unretired** (R3-03), **HindcastOnly admission** against ADR-FCST-06 (R3-17), a **fixed-count DEC-04
   design** that a deterministic battery cannot size (R3-04), and **165/173 folded into 101** against P2 §9.5.

One error was mine. In R1 pass 2 I attached the 45.8% no-skill pass rate to "MAE ≤ 0.9 × carry". It belongs to
B4's rule, MAE below carry-forward with no margin. Re-run on X3's generator (20,000 trials) it comes out at 44.9%;
the 0.9 margin passes carry-plus-noise 0.0% and a noisy 3-release mean 4.1%. §19.13 is corrected.

### Re-derived numbers (exact binomial, App. D.6; scripts in the writer's scratchpad)

| Quantity | Value |
|---|---|
| KA-1a | $333.53 and 333.53 − 35/0.05 = −$366.47; thin +$103.32; KA-1b $436.85 / −$263.15 |
| GATE-WOOD-03 ≥ 21/24 | 0.9702 at 0.95, 0.7857 at 0.90, 0.2639 at 0.80, 0.0424 at 0.70; CP 3/24 = 29.2% |
| GATE-MILL-02 ≥ 17/20 | 0.9841 at 0.95, 0.4114 at 0.80, 0.0444 at 0.65; CP 3/20 = 34.4% |
| GATE-DEC-01 ≤ 4/36 | 0.9676 at 0.95, 0.7108 at 0.90, 0.1269 at 0.80, 0.0342 at 0.75; CP 4/36 = 23.7%; instance-level 0.95 → 0.176 |
| GATE-MKT-03 | 0.5⁵ = 0.031; old window 1 − 0.5⁵ = 0.969 per event |
| GATE-DEC-04 fixtures | 9 × (20 + 20 + 142 + 142) = 2,916 |
| GATE-VAL-02 | B = 1,000: SE 0.0126, false fragile 0.0472 at 0.82, caught 0.9329 at 0.78 (B = 200: 0.0283, 0.202, 0.721) |
| VAL-02 cost | 5% × 22.4 core-h = 1.12 core-h = 4,032 core-s, so t_prog ≤ 4.0 core-s per resample |
| TTPT | 10–11 releases × 5 = 50–55 slots; n_eff 11.9–13.1 at ρ = 0.8 |
| Auction lane | 291/yr; 436 by month 18; 582 by month 24; n_req 368–375 at α_1 = 0.025, 319–327 at α = 0.05 |
| Tail | 4% × $1m inside the 5% tail: CVaR95 = 0.04 × $1m / 0.05 = $800k; VaR95 = $0 |
| No-skill MAE | B4 rule 44.9%; 0.9 × carry margin 0.0% (carry + noise), 4.1% (noisy 3-release mean) |

### Lead-integration items routed to cc_1

All bead changes are rows appended to `lead_patches.tsv` (32 rows; `>>` only).

| Item | Done |
|---|---|
| BD-142…145, BD-360 | Off BD-349, onto BD-348; titles "(M2, month-9 grace)" and "(M2)"; BD-348 lists SCHED-CHECK-01, GEO-01..03 and LB-04 |
| BD-416 | "(M3, Sim)", off BD-348, under BD-499. BD-417 (KILL-AUTH-DECOMP, BET-AUTH-3) was under no exit bead; it joins BD-499 |
| BD-526 | "(M4)"; depends on BD-499; under BD-529; BD-499 drops it. Done-when re-counts BD-495's M3 count at n_req ≈ 370 |
| BD-348, BD-499 | Gate and kill lists follow §40.4/§40.5 and the generated M3 kill list: REVIEW-01 → M3; KILL-FCST-2 out of M3; KILL-AUTH-RATIFY/DECOMP in |
| BD-389, BD-495 | Records are `GateMeasurementRecord` ledger entries (LD-05). Same fix in BD-007 (`xtask gate record`) and BD-340 (my own step-1 text) |
| BD-495 / KILL-FCST-2 | KILL-FCST-2 is the end-of-M0 decision BD-290, which was under no M0 exit; BD-330 now depends on it. A GATE-FCST-03 fail arms KILL-FCST-1 (M4). `resolver report` (not a verb) → P2's `forecast lanes` |
| BD-263 | LD-04 spec: `fs1-value-robust`, logging/haul plus rotation, 82 pairs per condition, KILL-VALUE-1 entry |
| BD-342 | `fforest gym qualify --commit <policy-digest> --campaign <c>` |
| Closure check | `gen_beads.py` exits 4 unless each §40 exit gate has one run bead (`gate_beads.tsv`, 113 rows) that names it and sits under its milestone's exit bead and no earlier one. On the unpatched graph it fails with exactly the 14 routed defects; 4 planted map defects also fail |
| README line 41 | Definitions in `registries/gates.toml`, records in the ledger exported to `docs/delivery/`; a line on `gate_beads.tsv` |
| P3B | GATE-MKT-02 → M4 [month 24] (≈ 580 sales by month 24); register rows for DEC-01, MKT-01 and MKT-02 bracketed. The DEC-01 and MKT-01 headers already read "M2 [month 12], run months 9–12" and "M4 [month 24]" |

`planning/repro/critical_path.py` is unchanged after these edits: 32 / 48 / 59 / 63 / 71 work beads to M0–M4.

### Cross-part asks and lead items

1. **P3A:1278 and P4:141** still state the old chain PlanCertificate → DecisionCard → PolicyArtifact → PlanOfRecord.
   Both should read PolicyArtifact → PlanCertificate → DecisionCard → PlanOfRecord.
2. **P3C:918–920 and :1022** still map 5 lint flags × 4. Extend the mapping to the nine §25.3 classes.
3. **P2:** add ContractorId, ReservationId and ScaleTicketRef to `fforest-core::ids`. Naming 165 and 173 in §9.5's
   list of specialised conservation codes is optional. P2 §10.9 lists `forecast lanes/due/resolve/score/ledger` in
   prose, so `check_xrefs.py` flags them (P5B:326, BD-495); a Verb table would clear that.
4. **P4:** confirm that §28 `tail_ceiling` compares CVaR95.
5. **§41.2 cross-WP edges.** `gen_beads.py` warns on 6 edges that skip an exit or interface bead:
   - BD-115 → BD-001
   - BD-281 → BD-090 and BD-092
   - BD-293 → BD-260
   - BD-294 → BD-261
   - BD-340 → BD-252, from the one-SEAL-run ruling.

   Either list these targets in the README interface table or re-route them. Then the warning can become exit 4.
6. **GATE-LIFT-01's L-05 row.** P7 puts the row at M1, but BD-446 (the M0 LIFT-01 record) depends on BD-444, the L-05
   lift, so M0 waits on it. The map points M1 LIFT-01 at BD-446 for now. WP-14/P5A should either give BD-444 its own
   M1 record and drop the edge, or move the row to M0.
7. **P7 §40.1** "(DESIGN: checked on the bead graph before a close)" can now cite `gen_beads.py` exit 4.
8. **Done since my last list:** cc_3 removed BD-322/323, and P7 §40.5 lists GATE-MILL-02.
9. **Size.** The plan stays above the 1.15 MB soft cap; P3B is +8.3 KB of it.

### Ready-to-append rows for WP-16 (stale P3B text; tested on a copy: assemble exit 0, gen exit 0)

```tsv
BD-517	done_when	and P3B §26.12's 5 flags × 4 planted cases and 20 clean twins pass at 20/20 caught and 0/20 flagged.	and the fixtures are P3B §26.12's (all nine §25.3 classes, 20 + 20 + 142 + 142 per class; GATE-DEC-04 has no pass rule of its own).	R1 P3B integration R3-04: P3B supplies P3C's 2,916 fixtures over 9 classes
BD-522	done_when	--bootstrap 200`	--bootstrap 1000`	R1 P3B integration R3-18: B = 1,000 (P3B §20.10, INV-VAL-5)
BD-522	done_when	over ≥ 200 resamples	over 1,000 resampled ScenarioIndex worlds	R1 P3B integration R3-18: INV-VAL-5
BD-523	done_when	selection frequency over ≥ 200 resamples reported on FS-3 fixtures	selection frequency over B = 1,000 PhiloxKey-seeded ScenarioIndex world resamples (MC SE 0.013 at 0.8; 4.7% false fragile at 0.82, 93.3% caught at 0.78) reported on FS-3 fixtures	R1 P3B integration R3-18: GATE-VAL-02 OC (App. D.6)
BD-523	done_when	and every fragile selection labelled.	and every fragile selection labelled; B × t_prog measured against ≤ 5% of GATE-GYM-COST-01's 22.4 core-h (t_prog ≤ 4.0 core-s).	R1 P3B integration R3-18: cost of B = 1,000 stated against GATE-GYM-COST-01
BD-525	done_when	the TTPT index lane scored as a descriptive monitor;	the TTPT lane (5 products, 6 issues a year, 50–55 slots by month 24) scored as a descriptive monitor from hashed first-publication snapshots (revisions are P5B FFOREST-REF-270 events), with BernoulliMixtureCs coverage and a PairwiseRace e-process against carry; pass ≥ 10 releases and ≥ 90% of registered slots resolved;	R1 P3B integration R3-02: GATE-MKT-01 pass rule (P3B §19.13)
```

### Beads changed (my files, edited in place)

- `beads_WP-06.tsv`: 23 beads. These are BD-190, 191, 192, 194, 195, 196, 199, 200, 201, 202, 206, 212, 214, 215, 216,
  217, 218, 219, 220, 221, 222, 224 and 225.
  - Codes and tombstones; SaleContract, ContractState and PriceFormula types.
  - The λ_d DP with its duality-gap fallback.
  - MarketObservation snapshots; HHI under stress; Layer-2 exclusion; TTPT and LDAF revisions.
  - TerminalValueRule; the GATE-MKT-03 rule.
  - Reconciliation 166 vs 104; the delivered-only check; refusals 161/214/313/322.
  - GATE-WOOD-03/04/05 thresholds; TailField; the acyclic digest graph; PlanLine and PlanOfRecord fields; the
    GATE-DEC-01 design.
- `beads_WP-11m.tsv`: BD-370 (EconomicCapRule, requirements, 170 retired), BD-372 (CostCurveCard,
  InternalTransferValuation) and BD-377 (≥ 17/20 with its OC).

### Length

P3B goes from 1,364 lines and 110,071 bytes to 1,432 lines and 118,370 bytes (+5.0% lines, +7.5% bytes), within the
+8% budget. The text was replaced, not appended: the no-skill table and the duplicate §26.1 quote-tier row are gone,
and four local refusal codes (164, 168, 170, 196) are one-line tombstones.
