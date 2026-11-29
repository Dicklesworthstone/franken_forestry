# Round 4 integration for P3B (§17–§20, §26)

ADRs checked 39/39; beads checked 76/76. All ADRs retain their decision, Why and reasoned rejections.
The bead sweep reconciled 65 live section citations and 11 additional scope rows against the 505-row table.
The review identified gaps in 43 of those rows. Plan fixes and lead bead work are recorded below.

## Files and byte budget

| File | Before (bytes) | After (bytes) | Net |
|---|---:|---:|---:|
| `planning/plan_parts/P3B.md` | 136,910 | 136,282 | **−628** |
| `planning/reviews/R2_VERB_MAP.tsv` | 12,650 | 13,022 | +372 |
| `planning/repro/r4_p3b_checks.py` | 0 | 17,939 | +17,939 |
| `planning/reviews/R4_CROSS_PART_from_P3B.md` | 0 | 4,330 | +4,330 |

P3B is within the net-zero part budget. Both edited inputs were copied to `$BUILD_SSD/tmp/r4p3bi/pre/`
before editing. The five map rows extend existing leaves. Register changes are in P3B's PART-REGISTERS.

## Review dispositions

| Item | Disposition | Integration |
|---|---|---|
| C01 | Applied with changes | End-year carry and crossed bounds with a backward affine tail envelope. |
| C02 | Applied with changes | §20 owns annual cash, the mark, exact basis matching and both pricing builders. |
| C03 | Applied with changes | Fixed λ, missed-issue audit and separate refusal/clipping sensitivities. |
| C04 | Applied with changes | Typed constraints and ids. Prune with verified bounds that cover asset sales. |
| C05 | Applied | Freight and haul DTOs, zero-margin radius and three M1 route statuses. |
| C06 | Applied with changes | Auction bid/tie rules, quota checks, digest-backed parties and CostPlus refusals. |
| C07 | Applied | Fixed road re-solve scope, sustaining cost and §16.5's G-SEP-1 conditions. |
| C08 | Applied with changes | Weighted SSD, caller-built VOI input and a period/basis-checked bridge digest. |
| C09 | Applied with changes | Receipt unit, exact crossings, USD cents, zero traded flow and `YearFraction`. |
| C10 | Applied with changes | Consumer case for 181, §19.14 owns trade and §33.4 owns T4. |
| C11 | Applied | Define mill support DTOs and pin the separate both-period and t=0-only flip outcomes. |
| C12 | Applied with changes | Finite quota sweeps, checked primal, buck flags and §23 hooks. |
| C13 | Applied with changes | Trim woodflow summaries. Keep buckets, atomicity, digest and admission. |
| C14 | Applied with changes | Trim mill summaries. Keep stage triples, costs, risk and PP&E. |
| C15 | Applied with changes | Trim market summaries. Keep qualifications, squeeze and hedge timing. |
| C16 | Applied with changes | Trim valuation duplication. Keep FS-1, comp inputs and public proxies. |
| C17 | Applied with changes | Trim card summaries. Keep tolerance tests and recourse scope. |
| C18 | Applied with changes | Cite the independently written stdlib repro alongside earlier fixture scripts. |

C01 constructs the upper tail line backward using an OU tangent bound and the martingale's exact conditional
mean. C04 prunes budgets only with a separate bound for joint relief. It tests hard mandate terms on complete
bundles and uses the objective's unit for value bounds. C06 keeps road appraisal at M2 and identifies the
M4 wrapper by its typed road id. C08 checks the union of cumulative-weight breaks before certifying SSD.

The reviewer proposed persisting prices of **18.667 and 19.810**. Those are three-decimal approximations.
The exact values are 56/3 and 416/21. P2's FA-backed USD scale gives **18.67 and 19.81** under HalfEven.
The original quantity scale yields **86.667 and 80.952**. The rejected mixed-bin rule falsely selected Hold
on an age-29 bin containing the cutoff 21.4156. The replacement tests opposite bounds.

## Incoming routes

| Source | Item | Disposition |
|---|---|---|
| `R4_CROSS_PART_from_lead.md` | 1, §19.11 LDAF refusal | Applied via `ldaf_calibration_refused`. |
| `R4_CROSS_PART_from_lead.md` | 2, §19.13 market gates | Applied fixed λ, NotRun/Pending and eligibility. |
| `R4_CROSS_PART_from_lead.md` | 3, §20 FS-1 and carry | Applied. §20.3 owns cash, continuation and basis. |
| `R4_CROSS_PART_from_lead.md` | 4, GATE-DEC-01 | Applied the proposed register wording. |
| `R4_CROSS_PART_from_P3C.md` | §17.5 road upkeep | Applied card-basis maintenance with the §23 schedule. |
| `R4_CROSS_PART_from_P3C.md` | §26.8 bridge digest | Applied same-period/basis M4 digest and refusal 512. |
| `R4_CROSS_PART_from_P2.md` | §19.13 forecast reconciliation | Applied the M3 study and P2 sensitivity route. |

The P2 route arrived after intake. Its seeded series give 540 clipped, 546 refused and 570 refused with the quarter
shock. The startup P4 handoff had no P3B item. Outgoing exact text is in
`planning/reviews/R4_CROSS_PART_from_P3B.md` for the lead, P3A, P3C, P4, P5A and P5B. The P5B alias landed
concurrently. The P4 owner route supplies the §29.4 registry wording for the three VOI flags and two buck forms.

## Independent results

- **Market gates.** At K=1 the fourth and fifth consecutive mismatches give 13.03 and 24.76. At K=5 the
  seventh and eighth give 89.39 and 169.84. Five independent fair signs match by chance with probability 1/32.
  The P2 counts reconcile by distinct out-of-span policy and quarter dependence. They remain conditional.
- **FS-1.** Post-action year-30 continuation is $73,255,938.71, PV $16,949,772.20. PAC and hybrid operating
  PVs are $56,098,290.13 and $60,385,232.57. The exact totals display as **$73.048m** and **$77.335m**.
  PAC equals the opening age-state value. Both DCFs give identical real and nominal rationals at the
  5% real, 2% inflation, 7.1% nominal fixture rates.
- **Timing.** The carry seam is exactly 5/3 dollars per acre. Corrected waits are $1,741.57 and $1,498.90
  at $18/t for reversion and martingale, and $1,949.57 at $25/t for reversion. The break is $20.91/t. The
  reversion gain is $204.72/ac with or without carry. In the 64-bin fixture, 38 interior states are unresolved,
  including age-29 bins 29–37 with the root in bin 33.
- **Other known answers.** The script reproduces the road PV cases, cost-plus increment, truck capacity,
  bucking and quota bounds, mill option flips, network clearing and bypass, acquisition-plus-sale
  optimum U=8, the $1m discrete increment, weighted SSD and the recourse gate operating characteristics.

## Checks

| Check | Result |
|---|---|
| `gen_registers.py planning/plan_parts --out /dev/null` | Exit 0, problems=0. |
| `assemble_plan.py --check` and scratch assembly | Exit 0, problems=0. Prose 988,502 bytes. |
| `check_xrefs.py --plan …/verified.md` | P3B 0. Global 3 (exit 8). |
| `check_types.py --plan …/verified.md` | P3B 5 → 0. Global 8 (exit 4), with 6 in beads. |
| `python3 -I planning/repro/r4_p3b_checks.py` | Exit 0, checks=46, drift=0. |
| `python3 -I planning/repro/appendix_d.py` | Exit 0, drift=0. App. D and §2 source were outside this edit. |
| Changed P3B lines and verb map | 473 changed/new lines, max width 118 and no split code spans. Five appended rows. |

Scratch receipts are under `$BUILD_SSD/tmp/r4p3bi/`. The assembly tool still warns on the retired
11,000-line cap. Global type findings were 98 at R4 start and 70 at task start. The final global cross-reference
findings were P5A's RFC §3.2.2.3 pointer, P4's uncited G-COI-ALLOC and P5B's uncited FFOREST-REF-260. An earlier
live check also caught P5B's temporarily unregistered 272. The final assembly resolves it.

## Bead items for the lead

- **BD-190.** Check allocated §26 codes 192–199, including the 196 tombstone to P2's 108, and reuse of 308/512.
- **BD-200, BD-206.** BD-200 checks exact crossing pairs and stored USD cents, `NotCalibrated`, 179 and 104.
  Move exclusion testing to BD-206. Test K=1 fourth/fifth, K=5 seventh/eighth, factor 1 for Indeterminate,
  NotRun at zero informative slots, Pending if unresolved, and KILL-MKT-1 only when every family is excluded.
- **BD-201.** Test the named consumer case under the promoted LDAF fixture. Expect 181/3 and no fit mutation.
- **BD-202, BD-203, BD-205, BD-209.** Use end-of-year `CarryTerm::Included` or `Excluded`. Assert exact PAC
  age-state identity and matched real/nominal PV for PAC and hybrid. BD-209 uses the revised waits and break
  above, crossed certification with both tails, 38 unresolved states and age-29 bins 29–37.
- **BD-208.** Assert zero traded flow in the all-bids-below-asks fixture. The bypass carries residual supply.
  NB-1 applies to MinCostWelfare. FF-NX-00 also permits gated woodflow dispatch.
- **BD-211, BD-212.** Assert §16.4 dated quota rows, the bidder grid and no eligible buyer/no sale, 169 on
  baseline or missing cap and 308 outside Sim. Move M4 covenants to BD-522. Keep BD-212's M2
  `RoadCandidateId` and fixed non-unlocked §16 schedule in the 30-year comparison.
- **BD-220, BD-221, BD-223.** Add SSD with w=(3/4,1/4), a=(0,8), b=(1,5). Verify each of the three selector/
  size forms feeds the same VOI engine (card, cards or ownership plus optional sizes). BD-223 checks
  byte-stable ≤4,096 B and matching authorized list/show/status anchors.
- **BD-372.** Label −859/176 as the both-period low-state flip and −49/11 as the t=0-only flip.
- **BD-519, BD-522.** Cite §20.8 for types, record the distinct candidate ids, mandate constraint arms and
  `DiscreteIncremental`. Verify 1.1 U per $1m, the sale-funded acquisition, and breach details for an infeasible
  bundle. §20.9 remains the guard reference. The existing BD-522 path to BD-518 already supplies 198.
- **BD-524.** Update −$203.05/ac to −$204.72/ac. Verify the requested bridge digest, period/basis and 512.
- **BD-525, BD-526.** BD-525 records missed publication and scores only eligible first releases. BD-526 reuses
  the M3 study id, spends no second α and reports actual raw resolutions against registered refusal-policy n_req.
- **Already-wired probe edges.** BD-193 has BD-195 and BD-196, BD-212 has BD-221, and BD-522 has BD-518.
  Keep them. The BD-200 → gate coupling is removed from its outcome text above, with the BD-206 gate as owner.
