# Round 2 integration — P3B — cod_1

Integrated all 20 review items by matching the proposed edits against the Round 2 extract and the P3B body. This
covered §§17–20 and §26, the Part Registers, Integration Notes 33–34, the six P3B validation findings, and the P3B
sites in duplication clusters D-01, D-02, D-15, D-19, D-33 and D-36. The section and refusal IDs stayed stable.

**Plan size** 118,370 → 115,192 UTF-8 bytes, **−3,178 B**. The byte count excludes this report and the new arithmetic
script. Maximum width is 118 columns. All 39 ADRs state the decision, its reason and why the alternatives were
rejected. Each of the 19 P3B OPEN register rows includes its owner, due milestone and default.

## Review dispositions

### Agreed wholeheartedly

- **P3B-04** §18 and §19.3 consume the same §33.8 FMT-MILLU-1 nodes and events. §33.8 owns allocation, closure
  screening, conservation and anonymization.
- **P3B-07** Replaced all five verdict tables with owner pointers and put the reasoning and rejected alternatives in
  all 39 ADRs.
- **P3B-09** Split operating DCF and continuation PV, gave the calendar window a single explicit load basis, reused
  audited headroom from §1.4 and kept Real closed in-program. The rounded alternative load count no longer appears
  as a separate capacity estimate.
- **P3B-11** Added shared offer, slot, capacity, decay, process-stage and curve shapes, plus the market observation
  key. Existing authority, money, coverage, forecast and scenario types are references to their owners.
- **P3B-18** Collapsed duplicate lane and gate arithmetic, known-answer amounts, quote admission and digest-order
  prose. Preserved GATE-MKT-02 at M4 and the months 9–12 window for GATE-DEC-01. GATE-DEC-04 is the existing alias
  and has no independent pass rule.

### Agreed somewhat

- **P3B-01** Added finite backward timing valuation and the joint-scenario capital objective with weighted CVaR and
  exact feasibility checks. The one-step fixture has its own level-price transitions. Timing uplift is a HYPOTHESIS
  measured in §27 against KA-12. The tax handoff uses §25's cash and rule editions, and 510 applies without an
  entity graph. An unrestricted CVaR threshold variable also handles gains and negative losses.
- **P3B-02** Added typed objectives, paired condition margins, fragility, incremental headroom or a labelled
  relaxation dual, and ERGO-14. Weighted AFFO plus full NAV can value the same cash twice, so the REIT objective
  uses dated distributions plus terminal NAV. The TIMO ranks dated NPV and reports IRR when defined. Crown limits
  come from legal AAC. The nine §26.9 thresholds follow §25.3 exactly, including its period and rule edition.
- **P3B-03** Added the dry-basis empirical envelope with Eq. 4-5 and a reproducible 42.35 h synthetic fixture.
  Unreachable targets and missing inputs return Indeterminate, and unsupported cases use 210. Missing worker closure
  propagates 535. The draft kinetics are assumptions. The worker surface needs held-out charges before admission.
- **P3B-05** §19.9 now owns the four price-process shapes and the assumed impact family. The martingale is in price
  levels. Setting log persistence to one without a mean correction would add positive expected drift. OU innovation
  scales to the actual step, and η is stress-tested rather than fitted from aggregate data.
- **P3B-06** The card front end supplies the measurement, frozen alternatives and dated cost claims to §14.7
  `VoiEstimate`. Draw counts, precision and stopping have one owner. Structural invariance can establish zero gross
  information value. Observing no flips in a finite simulation cannot.
- **P3B-08** §17.6 supplies the two seasonal deadline vectors and explicit salvage pricing transitions. The defaults
  cover surviving stain, insect and char lots in Sim. Destroyed fibre books at impact. Unsupported field rules
  remain Indeterminate under OPEN-WOOD-5.
- **P3B-10** Used B4's actual cut-DAG fixture, whose immediate-value greedy path earns $23 and optimum earns $29.
  Defined the bound calculation and integer dispatch graph. The 2.0 µs/stem target stays under GATE-GROW-COST-01a
  because elapsed performance is distinct from exact fixture correctness.
- **P3B-12** Defined partial-equilibrium and network clearing, tie handling and the dated sign comparison. A single
  observed sign contradiction is diagnostic in noisy event windows. §10's registered prospective test controls
  pruning. Missing and flat slots remain visible in the denominator.
- **P3B-13** All five refusal tables use caller-eligible remedies or role-named `requires_input` hints. 192 and 194
  carry `stale_refs`. Kept fixes with complete callable arguments and used hints where choosing terms, granting
  scope or supplying evidence is a separate role's work.
- **P3B-14** Added card/plan discovery and packet verbs, §29 async flags for kiln and VOI, and ordered NDJSON
  bucking. Kept the current command roots and deferred ERGO-08 aliases and renames to the lead's verb map.
  `--measurement` selects the owner engine's typed measurement input.
- **P3B-15** Cached candidate/scenario inputs before bootstrap reweighting. Each solve still evaluates bundle
  interactions and returns Pending if a solve leaves a gap. The 10 ms target is a measurement target. The 20 exact
  reference cases use enumeration and require canonical ties.
- **P3B-16** Added explicit transitions, signed extension caps and default settlement. Escrow stays a liability
  until the signed remedy is adjudicated, and cut lots cannot return to standing inventory.
- **P3B-17** Fee conversion extinguishes the applicable timber continuation. Compatible partial rights preserve the
  remaining streams, with compatibility owned by §22.6. Rollback-tax applicability and cash come from §25.
  Applicable missing costs refuse 191.
- **P3B-19** Included within the byte budget. The switching Bellman recursion advances time on a switch, charges
  cash once and treats closure as absorbing. Same-time Run↔Idle value references would create circular dependencies.
- **P3B-20** Included within the byte budget. `PlanTrigger` binds a claim, line and bounded action, with a typed
  reservation-band reference for prices. Unsupported or unpinned predicates refuse 197. A matched trigger prepares
  conformance checks. Authority remains with §28.

### Disagreed with in full

No whole review item was rejected. The qualifications above identify the proposed subclauses replaced or declined.

## Independent arithmetic

Reproduced with `python3 -I planning/repro/p3b_r2_arith.py` and checked the original FS-1 cash paths with the B4
economics probe. Assumed scenario inputs and gate design targets retain those labels. No operating benchmark was
executed by this integration. [Arithmetic script](../repro/p3b_r2_arith.py)

- **Loads, fee and fibre.** 422,000/25 × 90/365 = 4,162.19 loads. The 4,464 count implies 23.3098 t/load. Five
  trucks × floor(540/150) trips × 25 t = 375 t/day and 15,000 t in 40 trafficable days. A 10% fee on $2.425m is
  $242,500, leaving $35,000 of the $277,500 illustration. Sawmill input is 200m BF ÷ 180 BF/t = 1.111m green t. An
  extra 10 BF/t at $500/MBF gives $5.556m before bottlenecks. OSB 650,000 × 1.17 = 760,500 t and 650,000 × $252 −
  $143.9m = $19.9m. Pulp 600,000 × 4.5 = 2.7m t and 600,000 × $190 = $114m.
- **FS-1 PV, headroom and comps basis.** B4 produces $56,098,290.13 pay-as-cut and $60,385,232.57 hybrid operating
  DCF, plus $16,949,772.20 of discounted continuation per arm. Totals round to $73.048m/$77.335m, or $730.48/$773.35
  per acre over 100,000 ac. Reclassifying thinning leaves low/central/high headroom $2.300/$8.562/$29.816 per ac/yr.
  Central = $1.20 rotation + $15 × .35 overhead + .04 × $22 × 6 × .40 haul. $8.562/$60 = 14.27%. From same-mix
  prices, ($21.50−$18.37)/$18.37 = 17.04%, so the old 15% premium was corrected.
- **Timing and CVaR.** One-step cut at $18/t is 100×18−263.15 = $1,536.85/ac. Reversion yields E[p′] = $20.45 and
  wait = −35+(104×20.45−263.15)/1.05 = $1,739.90. Martingale wait at $18 is $1,497.24. At $25, cut/wait =
  $2,236.85/$1,947.90 under reversion. Solving equality for the linear test yields $20.889/t. The positive
  illustrated increment is $203.05/ac at the selected state. For a 4% chance of $1m and otherwise zero loss, CVaR95
  = (.04/.05)×$1m = $800k and VaR95 = $0.
- **Kiln and decay.** Eq. 4-5 gives 11.958481% at 21.1 °C/RH .65 and 7.115842% at 82.2 °C/RH .55.
  18·ln[(90−7.115842)/(15−7.115842)] = 42.346594 h. Warm and cool pre-downgrade value factors are 1−.015×(30−14) =
  .76 and 1−.005×(90−45) = .775. The deadlines and rate are stress assumptions.
- **Price and dispatch choices.** Annual persistence at 2/4/10-year half-lives is .707107/.840896/.933033. At 3–10%
  basket share the η=.25 member yields η×share=.0075–.025, spanning the C018 .015–.02 toy flip. The post-shock
  clearing prices are $18.6667 and $19.8095, a $1.1429/t difference. The bucking paths are $29/$26/$23. For the
  decoy, regret changes from (70,7,15) to (100,55,48,50). The incumbents' EV comparison flips at disruption
  probability 15/22.
- **Forecast and VOI.** LDAF suppressions are 6/15 = 40% and 8/15 = 53.33%, and 44.96/62.48−1 = −28.04% on the cited
  revision. Five independent fair signs all match with probability 1/32. That calculation does not justify pruning
  on arbitrary event windows. For KA-6, 300/√(2π) = $119.6827/ac. Payoff SD = √(300²/2−119.6827²) = $175.1458/ac,
  and the review's 512-draw illustration gives SE $7.7404/ac. §14.7 owns the actual budget.
- **Gate operating characteristics.** Exact binomial CDF and one-sided CP inversion give WOOD-01 0/36 upper .079847,
  WOOD-03 at 21/24 pass .970218/.263862/.042398 at p=.95/.80/.70, with CP upper .292273. MILL-02 at 17/20 passes
  .984098/.044376 at p=.95/.65, with CP upper .343664. DEC-01 at ≤4 failures/36 passes .967637/.126898/.034157 at
  success .95/.80/.75, with CP upper .236476. VAL-02 at B=1,000 has SE .012649 at .8, and P(flag) .047248 at .82 or
  .932904 at .78. 10 ms × 1,000 = 10 core-s. The review's 5% of the old 22.4 core-h budget was 4.032 s/resample. The
  plan uses the registered budget.
- **QoE corpus.** 20+20+142+142 = 324 per class and 9×324 = 2,916. Apply the §25.3 default thresholds as policy
  settings. §25.7 owns the pass rule and the one record.

## Handoffs

- **P2** owns observation time, holds the cohort and calibration logic, and owns remedy fields. Check shared IDs
  `ContractorId`, `ReservationId` and `ScaleTicketRef` in `fforest-core::ids`. GATE-MKT-01/02 use §10's evidence.
- **P3A** owns `VoiEstimate` and the measurement registry. Confirm a card's bound likelihood and acquisition/delay
  inputs are carried through the §14.7 request. GATE-GROW-COST-01a owns the bucking timing target.
- **P3C** consumes §17.6 salvage deadlines and owns §25.3 thresholds and the §25.7 shared record. Validate deployed
  HBU rollback-tax inputs via §25 before comparing applicable after-tax paths. P3B uses the nine delivered classes.
- **P4** imports §19.9 `PriceProcess` and `ImpactElasticityFamily`. P4 owns stress and league payloads, the async/batch
  contract and release effects. §27 measures the timing HYPOTHESIS. Confirm §28's CVaR95 and digest edge order
  `PolicyArtifact → PlanCertificate → DecisionCard → PlanOfRecord`.
- **P5A/P5B** keep the worker's 535 and FMT-MILLU-1 builder checks 271/266 in their owning registries. P3B consumes
  both contracts and introduces no rival builder or worker error.
- **Lead** apply `R2_VERB_MAP.tsv` mechanically, register the new discovery/packet verbs and async/batch traits, and
  retain the M4 auction recheck, M3 kiln gate and single accounting gate record. The full-plan size cap is a shared
  constraint. P3B returned 3,178 B to it.

## Bead refresh routes

- **BD-105/199** Pin the §33.8 fixture and assert rejection 271 for conservation or 266 for a residual name. BD-199
  consumes the same FMT-MILLU-1 digest and does no reseeding.
- **BD-198/200/206/236** Pin the four §19.9 processes, the price-level martingale control, the two-equilibrium KAT,
  and observed `Indeterminate` within the registered sign band. GATE-MKT-03 alone does not prune a family.
- **BD-221** Invoke the §14.7 engine through the card's `--measurement` key. Assert KA-6 and the structural no-flip
  and unresolved-sign fixtures. **BD-263** follows the GATE-DEC-01 configuration design and months 9–12.
- **BD-374/377** Assert 42.35 h on the pinned synthetic kiln charge, 535 for undeclared closure, and M3 held-out
  admission for the worker surface. **BD-475** consumes the §17.6 seasonal salvage defaults.
- **BD-516/517/522/523/525** Use nine pinned QoE classes and 2,916 company-period fixtures through GATE-ACCT-02,
  with 198 at the recurring-metric boundary. Apply the existing WP-16 lead-patch handoff. **BD-526** stays at M4.
- **Integration Note 34 graph pass** Route BD-115→001, BD-281→090/092, BD-293→260, BD-294→261 and BD-340→252
  through the named-interface review. L-05 stays M1, BD-446 drops BD-444 and BD-444 records its own lift-gate run.
  Gate records belong in the ledger. No bead source rows were edited here.

## Verification

- `python3 -I planning/tools/gen_registers.py planning/plan_parts --out /dev/null` reported `problems=0`.
- `assemble_plan.py --check` returned `problems=0` in the earlier shared snapshot. The final shared-tree run
  currently reports two errors in the lead's new ARMS entry. `KILL-OPEX-1` and `GATE-OPEX-01` are awaiting their
  owning register rows. The assembled text is 1,162,915 bytes against the 1,150,000-byte soft cap.
- The baseline and final P3B cross-reference counts were **0 → 0**. The assembled copy is
  `$BUILD_SSD/tmp/r2p3b/plan.md`. `check_xrefs.py --plan` reported 25 plan-wide findings, all outside P3B.
- The initial assembler invocation refreshed the generated `planning/beads/beads.tsv` as an implicit tool side
  effect. I had no pre-run hash for that refresh. Subsequent assembly checks redirected generation to memory and
  verified the result byte-for-byte against the on-disk projection, with its modification time unchanged during
  those checks. No files were deleted.
