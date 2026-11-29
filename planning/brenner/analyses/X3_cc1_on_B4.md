# X3 · Cross-examination of B4, decisions, markets and value

| Field | Record |
|---|---|
| Assignment | cc_1 · Phase 5, wave 1 · RS-20261127-how-should-frankenforestry-be · ntm-inbox |
| Target | `analyses/B4_decisions_markets_value.md` (Codex, 613 lines, SHA-256 `0622361b…3990b1`). `B4:n` is a line in that file. |
| Read | Question of Record; MOR_CASE rows E034–E035, E115–E117, E136, E145–E148, E169, E175, E205–E229, E261, E263, E289; B1, B3, B5–B7 for seams; X1 and X2 heads. No B2 file is on disk, so B2 seams are **[U]**. |
| Execution | `python3 -I deliverables/scripts/B4_economics_probe.py` (0.32 s, exit 0) and `--scipy-oracle` (SciPy 1.18.1, exit 0); probe SHA-256 `24b85869…318766`. Every number B4 prints reproduced. X3 counter-probes `x3_probe.py` and `x3_horizon.py` (Appendix A, standard library, `python3 -I`). Published `fsci-opt-0.5.1.crate` fetched from crates.io into an isolated scratch directory and only grepped, never built (SHA-256 `45832c16…5b38f`, matching the crates.io checksum). No cargo run. |
| Sibling commits | frankenscipy `f2545c6b` (= B4's, v0.5.1+105) and tag `v0.5.1` `3056a0db`; franken_networkx `16d42659`; franken_mining read at B4's `ac1f7c06` via `git show` (HEAD has moved to `1019f552`); frankensim at `3da30373` (HEAD `f2cc89fb`); franken_accounting `b91345bc`. |
| Verdict | B4's arithmetic, type split and LEV algebra hold. Its **solver posture fails on B1's actual pin**, its **headline FS-1 results are built into the fixture's inputs**, **H-B4-E's falsifier was never fired**, the **market-forecast gate passes a no-skill forecaster ~45% of the time**, and **killing H-B4-C removes a market-response object that B3 and B6 both need**. |

## 0 Findings that change the plan

1. **The published `fsci-opt =0.5.1` that B1 pins has no MILP bound or gap.** Its `MilpResult` has `{x, fun, success, status, message, mip_node_count, nit}` and `MilpOptions` has `{max_nodes, lp_maxiter}`, and branch-and-bound uses a depth-first stack. The global bound, the gap, the gap tolerances and the outward-rounded `milp_lower_bound` that B4 cites were added in `66d59a2ee` on 2026-11-23, and no tag contains that commit. B4 read HEAD. B4-SOLVE's `(U−L)` cannot come from the dependency the plan links (§2 A5).
2. **B4-SOLVE cannot pass on fsci-opt at its stated scale.** Each refactor rebuilds an m×m dense basis, and every branch-and-bound node starts `linprog` from scratch with no basis carried over. With 1–8 conflict rows per adjacent pair, a 1,000-block instance has m ≈ 3.0k–16.6k. The basis alone then takes 0.07–2.05 GiB, against a 2 GiB cap, and each refactor costs 0.02–3.0 TFLOP. B4's Fermi sizes only the assignment rows (§2 A5).
3. **Both FS-1 "outcomes" behind the E verdict are built in.** The −$0.922m "option reversal" equals the PV of the fee annuity exactly, because the probe sets every owner margin negative. With only the pulp haul cost raised, the increment becomes +$1.384m. The 142,000-ton infeasibility exists only because `dispatch` lacks the defer and cut-to-waste arcs that B4's own design includes, and every harvesting plan strands the same tons (§2 A3).
4. **H-B4-E governs at most ~9% of FS-1 value.** Years 1–2 hold 9.0% of normal operating PV and years 1–5 hold 21.0%. Under B4's own type rule, the long-horizon regime decisions have no executable quote. E is a rule for the sale and dispatch horizon. The strategic tier needs its own rule (§2 A1).
5. **Market response cannot stay "optional".** B3 makes `MarketStructure` and `Adoption` world conditions mandatory for FS-1 (B3:22, 589, 640). B6 routes salvage-glut kernels and "true leakage" through "B4's wood-basket market" (B6:276, 416, 549). B4 killed H-B4-C on identification grounds, which argues against calibrating a market model but not against carrying a family of market models (§3).

## 1 Locator audit (21 claims, load-bearing first)

| ID | B4 claim and locator opened | Audit |
|---|---|---|
| L01 | SciPy oracle 3/3: triangle 150/100, clique 100/100, green-up 172.5/105 (B4:79–83) | **VERIFIED**: reproduced byte-identical lines with SciPy 1.18.1. |
| L02 | Stdlib probe: regret 70/7/15, statewise oracle (90,52), DP 29 vs greedy 23, demand shock 86.667/18.667 and 80.952/19.810 (B4:71–76, 120–130, 95–99) | **VERIFIED**: reproduced. |
| L03 | FS-1 year-1 cash table, PV table, break-even $730.48 and $773.35 per acre, NPV −$126.952m and −$122.665m (B4:508–536) | **VERIFIED** to the cent. |
| L04 | 1,070 final-cut events on 1,000 blocks, 70 with a second cut (B4:87–88) | **VERIFIED**. Probe asserts it at `:169`. Ages 26–27 (35 blocks each) are cut again in years 29–30. |
| L05 | Flip thresholds $2,279.34 and $2,451.70 per acre (B4:476–480) | **VERIFIED**. Re-derived `G29 = 1.05·G28 + 0.05·LEV + carry` and `G28' = G28 + 160·1.05^13`. |
| L06 | `fsci-opt/src/linprog.rs:1–43,195–216`: bounded primal revised simplex plus IPM, dense rows, no presolve, HiGHS not linked (B4:139) | **VERIFIED** at `f2545c6b`. The same header is present at tag `v0.5.1`. |
| L07 | `fsci-opt/src/lib.rs:1394–1450,1529–1580,1671–1686`: MILP "with branch-and-bound over LP, node/gap reporting" (B4:139) | **VERIFIED at `f2545c6b`. WRONG for the pinned dependency.** `fsci-opt-0.5.1.crate` (`.cargo_vcs_info.json` sha1 `3056a0db` = tag `v0.5.1`) has 0 matches for `mip_dual_bound\|mip_rel_gap\|milp_lower_bound`, and `MilpOptions` (`src/lib.rs:1284–1287`) has only `max_nodes` and `lp_maxiter`. The feature commit is `66d59a2ee`, and `git tag --contains` on it is empty. |
| L08 | `fsci-conformance/tests/diff_opt_milp.rs:396–451` uses SciPy as oracle (B4:139) | **VERIFIED** (`scipy_oracle_or_skip`; a missing oracle row is recorded as a failure). |
| L09 | FNX `fnx-algorithms/src/lib.rs:168–175` and `network_simplex_int.rs:786–813` (B4:140) | **VERIFIED** at HEAD. Published `fnx-algorithms 0.4.1` also exports `network_simplex_int` (`src/network_simplex_int.rs:704`). Costs and capacities are `i64`. |
| L10 | `fmine-optimize/CONTRACT.md:21,64,528,736–737`: heuristic whole-block starts, no stochastic mode (B4:91, 141) | **VERIFIED** at `ac1f7c06`. `:21–22` also states that toposort precedence is "same period or earlier". |
| L11 | `fmine-lp/src/pdlp.rs:297–306` and `CONTRACT.md:74–88,265–283` (B4:141) | **VERIFIED**. The dual bound is certified with outward rounding and implied bounds. Known gaps include "No QP, MILP or decomposition" and "the returned `x` is not feasible". |
| L12 | `fs-opt/CONTRACT.md:3–19` describes the typed optimization IR (B4:142) | **VERIFIED** at `3da30373` (L4, problems as data). |
| L13 | Registry count 10 L1, 17 L2 (B4:147, E136) | **VERIFIED**: counted `capability-maturity.json` at `3da30373` → `{'L2': 17, 'L1': 10}`. |
| L14 | Kiln kernel has Luikov conformance but no wood validation (B4:323, E169) | **VERIFIED**: 0 whole-word "wood" matches across fs-porous `.rs`/`.md` at `3da30373`. |
| L15 | `franken_accounting/crates/fa/src/consolidation.rs:206,271–275` (B4:401) | **VERIFIED**. The cited lines also say unrealized intercompany inventory profit "consolidation does not eliminate yet" and cross-book consolidation is "not available yet" (`fa-76hy`). B4's "handle intercompany inventory/markup explicitly" is therefore forestry's job, which is consistent with B4. |
| L16 | Mining plan §15.2 `:2240`, §17 `:3064`, §22 `:4800` (B4:405–414) | **VERIFIED** anchors at `ac1f7c06`. |
| L17 | E207 inputs, E209's 333-vs-357 acre gap, E210's missing cash schedule (B4:462–467) | **VERIFIED**. B4 replaces E207's "2% nominal timber and land appreciation" with 5% real and zero appreciation, and says so (B4:466). |
| L18 | Mill arithmetic for sawmill, OSB and pulp (B4:322–325; E219, E225, E227) | **VERIFIED** (OSB costs sum to $143.9m; 1.111m t; 2.7m t). |
| L19 | TTPT is volume-weighted cooperator stumpage with no delivered series established (B4:101–106) | **VERIFIED** through E263 and E289. I did not re-fetch the live page, so its current state is **UNVERIFIABLE** today. |
| L20 | External literature: pySRTS, USFS jpp005, treesearch 67827, UF/IFAS FR423, Henderson 2024, MDPI 15/12/2236 (B4:110–116, 131–133, 378–380, 572) | **UNVERIFIABLE** (not fetched). B4 marks these **[U]** itself, and no verdict rests on them. |
| L21 | Commits checked (B4:9) | **VERIFIED** to exist. Mining and FrankenSim HEADs have since moved, so every mining or FrankenSim line above was read at B4's commit. |

**Audit result.** 19 VERIFIED, 1 WRONG for the dependency that matters (L07), and 1 UNVERIFIABLE (L20, plus part of L19). I found no invented citation.

## 2 Attacks on SURVIVE verdicts and recommended design elements

### A1 · H-B4-E's scope (⊘ Level-Split, ⊞ Scale-Check), attack succeeds

E ranks "feasible contingent policies against time-stamped bids, fallback rights and reserved bottleneck capacity" (B4:15–16). B4 also rules that a `MarketObservation` cannot be converted into a firm bid at the type level (B4:209–210). I ran `x3_horizon.py` over B4's own functions. In FS-1 normal pay-as-cut, years 1–2 hold $6.603m of the $73.048m operating PV (9.0%), years 1–3 hold 13.2%, and years 1–5 hold 21.0%. Stumpage quotes are valid for months [U]. That leaves 79–91% of value with no executable quote: planting, genetics, fertilization, thinning and rotation, which are exactly the slow-truth decisions in the Question of Record. For that tier, E offers only `regime compare` and scenario corridors. **AMEND:** split E into two tiers.

- **Quote tier**, up to the validity of the quotes: E as written.
- **Strategic tier**: scenario regret across B3's registered price-process family, which must keep the random-walk class (B3:222, 543). Every output in this tier is labelled conditional, and none claims to be executable.

### A2 · Minimax regret depends on the slate (†), attack succeeds

From B4's jointly feasible slate {idle (0,0), reserve (70,45), all_weather (55,52)}, minimax regret picks `reserve`. Add one jointly feasible `decoy=(20,100)` and the choice becomes `all_weather`, with regrets idle 100, reserve 55, all_weather 48 and decoy 50 (P2). The decoy is never selected, yet it reverses the ranking of the two incumbents. In a gym, whoever writes the slate (the agent, or the baseline author) can steer the choice. B4:596–597 asks for "the same admissible comparison slate" but does not say who composes it or how. **AMEND:**

- Slate composition is a rule, frozen and digested before scoring (B3's baseline-slate digest).
- Every card reports leave-one-out stability.
- A choice that flips under leave-one-out is shown as such. Expected-value ranking needs a registered law; reserve beats all_weather only while p(disruption) < 15/22.

### A3 · FS-1 evidence is built into the inputs (⌂, †), attack succeeds

**(i) The option "reversal" is the fee annuity.** Probe line `:171` asserts `sustained_hybrid − sustained == −Σ PV(fee)`. The shock sets owner margins to pulp 22−24−1 = −3, chip-and-saw 41−24−18 = −1 and saw 49−24−28 = −3 (`B4_economics_probe.py:85–87`), so the option is never exercised. The sign rests on one unexplained stipulation: a pulp-mill closure raises the owner's haul cost on chip-and-saw and sawtimber from $20/t to $24/t. 30-year stress increments by stipulation (P1):

| Shock cost (pulp, chip-and-saw, saw) | Owner cap | 30-year stress increment |
|---|---|---:|
| (24, 24, 24), B4 | 50k | −$0.922m |
| (24, 22, 22) | 50k | −$0.154m |
| (24, 20, 20) | 50k | +$1.384m |
| (24, 20, 20) | 125k | +$3.732m |

What the result shows is that an option never in the money loses its premium.

**(ii) The infeasibility is a missing arc.** `dispatch()` has neither defer nor cut-to-waste, but B4's design has both: cut-to-waste arcs (B4:286–287) and lawful defer (B4:495–496). Deferring the 72k-t thin halves the shortfall. Also leaving final-harvest pulp tops as declared waste removes it entirely (P7), at a cash cost the fixture never computes. Plans from A, D and E all strand the same 142,000 t in that world, so the test discriminates none of them. Bead `bb-p3y` nonetheless cites it as kill evidence against A.

**(iii) E's own falsifier was never fired.** `bb-hja`'s falsifier ("eliminates good actions … or checked feasibility fails scenario replay") has not been run, and B4-RECOURSE is open. The SURVIVE rests on a four-option toy with chosen numbers (B4:120–125). **DOWNGRADE** E to a candidate whose falsifier is unfired, at low-to-medium confidence.

### A4 · D and E are one design, attack succeeds

D as amended reads: "Keep decomposition, solver bounds and operations check. Replace static nominal selection with scenario-conditioned recourse" (B4:182). E reads: "Use the decomposed optimizer from H-B4-D to generate candidates and bounds", plus a slate, regret and reservations (B4:15–18). The ledger now counts the same design once as a downgrade and once as a survivor, and `origin: third_alternative` overstates how new E is. **AMEND:** E is D's recourse amendment. Keep one live bead and mark the other as superseded.

### A5 · Solver posture against B1's pin (decisive), attack succeeds

- **Pin.** B1 pins the published fsci-* `=0.5.1` (B1:31, 393). As L07 shows, that crate's MILP returns status 1 with no bound once `max_nodes` is reached. B4:139's "node/gap reporting" and B4:594's "verified bound" are therefore false for what the plan links. X2 found the dense-only interface at HEAD (X2 E-03); this finding is about the published crate.
- **Scale.** `basis_matrix` allocates `vec![0.0; m*m]` on every refactor (`linprog.rs:769–781`, `REFACTOR_INTERVAL = 50` at `:48`), and every node calls `linprog` cold (`lib.rs:1872–1883`). Consider a 25×40 grid of 100-ac blocks (1,935 adjacent pairs) with 6 whole-horizon columns per block and 1, 4 or 8 conflict rows per pair. Then m = 3,025, 8,830 or 16,570; the dense basis is 0.07, 0.58 or 2.05 GiB; and each LU refactor costs 0.02, 0.46 or 3.03 TFLOP (P5). The flop counts are arithmetic. Wall time depends on a dense-LU throughput I did not measure **[U]**, but at 8 rows per pair the basis alone breaks the 2 GiB cap. B4's Fermi (B4:267–271) sizes the 1,000 assignment rows at 48 MB and misses this binding term.
- **Formulation.** B4's own probes put the pairwise relaxations 50% and 64% above the integer optimum. The ≤5% gap target (B4:452) names no pre-registered formulation (clique or path rows) and no measured root gap.
- **What survives.** fmine-lp's PDLP already certifies a dual bound over sparse LPs with outward rounding and proved infeasibility (`fmine-lp/CONTRACT.md:74–88`), but has no MILP (`:274`). A certified sparse-LP upper bound plus a forestry-checked incumbent is the existing carrier for "independent verified U" at scale.
- **AMEND** the fsci-opt role: small instances only. Under the pin, forestry computes the root-LP bound itself from `linprog` marginals with outward rounding (the fmine-lp pattern). Alternatively, B1 pins a later tag that contains `66d59a2ee` once one exists.
- **KILL** B4-SOLVE as an M6 gate on fsci-opt. Re-gate at M9–M12 on wedge-sized instances (≤250 blocks), with formulation and root gap pre-registered. Use HiGHS under the Oracle posture (E034) for comparison only.

### A6 · Gates (⊞), attacks succeed on MARKET, RECOURSE and timing

**B4-MARKET (B4:454)** passes when MAE is below last-release carry-forward on at least 30 of 36 slots, with no margin and no test. I simulated three product rows as latent random walks that share a release shock (loading 0.6), plus optional thin-sample observation noise (20,000 trials, seed 20261127, P3). Pass rates for forecasters with no skill:

| Forecaster | Pass rate |
|---|---:|
| Carry-forward + N(0, 0.05²) | 44.9% |
| Same, with observation noise | 45.9% |
| Carry-forward + N(0, 0.25²) | 26.6% |
| 3-release mean, with observation noise | 19.5% |

The gate cannot show "useful resolution". **AMEND:**

- Pre-register a skill margin, for example an MAE ratio of at most 0.9.
- Use a release-clustered permutation or Diebold–Mariano-type test.
- Add a retrospective rolling-origin backtest on archived TTPT issues (E289 lists back issues and a 2021–2025 report) as a fail-fast check that cannot promote anything.
- Share one pre-registration with B3's BET-G3 (B3:543), which tests the same series.

**Binomial strength (P4).** One-sided 95% Clopper–Pearson upper bounds on the failure rate at each pass threshold:

| Gate at pass threshold | 95% upper bound on failure rate |
|---|---:|
| B4-CHECK 0/60 | 4.9% |
| B4-SOLVE 1/12 | 33.9% |
| B4-RECOURSE 3/48 | 15.4% |
| B4-RECOURSE 3/12, if the 12 configurations are the independent unit | 52.7% |
| B4-DISPATCH 2/24 | 24.0% |
| B4-KILN 2/20 | 28.3% |

The label "the envelope does not discard material value" (B4:453) is not what 45/48 shows. State the bound, and treat the configuration as the cluster.

**B4-RECOURSE only samples tiny instances.** It compares against an exact integrated optimum, so it can only run where one is computable. The value a slate excludes grows with combinatorial size, so tiny instances under-sample the failure. Add a medium tier whose comparator is a certified LP upper bound U of the integrated model (A5), and count a miss when `U − envelope > 5%·(U − hold)`. This over-counts misses, so it errs safe, and it runs at scale.

**B4-CHECK oracle independence.** An enumeration that reads the same encoded green-up rule shares any error in interpreting it. Add one hand-authored expected disposition per rule family, taken from the rule text.

**Timing conflicts with B5.** B5 locks `ffor-schedule` (Model I/II with adjacency and green-up) and `ffor-mill` until months 6–12 (B5:182), and admits the 100k-ac scale only in M6–M24 (B5:20). B4-CHECK's adjacency and regeneration rows (M3) and B4-SOLVE and B4-RECOURSE (M6, 1,000 blocks) come before the crates that would implement them.

### A7 · FS-1 fixture assumptions that change readings, AMEND

- **Prices are fixed at near-binding residual capacity.** Year-1 volumes use 88.8% (pulp), 92.1% (chip-and-saw) and 89.5% (saw) of the residual slots, and 93.8% of the 450k-t buyer cap (P6). B4's own Layer-1 rule is price-taking only "where exposure is small" (B4:348). B3 puts FS-1 at 5.3–6.3% of basin demand using final harvest only (357k t, B3:229). With B4's thinning tons the share is 6.2–7.4%. Either loosen the caps or make prices respond.
- **The age-15 thin adds 20 t/ac without reducing final yield** (`B4_economics_probe.py:126`). B4 labels growth effects uncalibrated (B4:467–470), but free volume still biases the $2,451.70 no-thin flip toward thinning. Debit final yield by an assumed fraction.
- **The fee has no evidence behind it.** $60k/yr for 125k t/yr of capacity is $0.48/t, and every option sign depends on it relative to the $337.5k/yr normal uplift.
- **The purchase decision dominates.** NPV is −$126.95m at $2,000/ac against a +$4.29m option increment (3.4% of the gap). The source report's own IRR is 3.8% nominal (E210), below B4's declared 5% real rate. Treat FS-1 as a test of the plumbing, not as evidence about delivery options.

### A8 · Six-module boundary, AMEND

`mill` (sawmill, OSB, pulp and kiln cards) is outside the M0–M6 wedge (B5:178, 182). B4 itself says mill margin enters FS-1 only through gate bids and capacity unless the owner holds a processing stake (B4:505–506). Defer `mill` until a consumer that owns mills appears (FS-3), and keep gate-bid and capacity cards in `market`/`woodflow`. B4-KILN is already deferred and is consistent with this.

### A9 · Attacks that failed

These hold: the LEV and continuation algebra with its exact rational DCF identity (reproduced, re-derived); the `OutletOffer`/`MarketObservation` split (TTPT is stumpage-only, E289); the bucking DP counterexample; integer minor units in `CashflowLine`; the mill worksheets; the moisture identity; FNX as a homogeneous-dispatch candidate; the FA boundary (L15); and the truck Fermi (3 trips, 375 t/day, 15,000 t in 40 days), though it is never tied to FS-1's 125k t/yr option.

## 3 KILL verdicts: resurrection check

- **H-B4-A, KILL: UPHOLD as a universal scheduler, RESURRECT as a certified default.** The triangle and green-up fixtures suffice as kill evidence. Strike the 142k-t shortfall from `bb-p3y`, since it does not discriminate between plans. There is an exact certificate the plan should use. The joint problem is the independent problem plus shared rows. So if the independently ranked plan passes the shared-row checker, it is jointly optimal for fixed prices, because relaxing constraints can only raise the optimum. At wedge scale (10–25k ac, about 40–110k t/yr derived from E207 inputs), shared rows will often be slack. Run A first, and escalate to D/E only when the checker fails. The certificate is void once prices respond (C′).
- **H-B4-B, KILL: UPHOLD.** Mining precedence is "same period or earlier" (`fmine-optimize/CONTRACT.md:21–22`). Regeneration needs a lag of at least the minimum rotation age, and green-up is a packing row. Neither comes from renaming blocks.
- **H-B4-C, KILL: RESURRECT in part, as C′.** The KILL stands for calibrated or identified clearing. B4's own S₁/S₂ pair shows that a single observation supports a family of models, not that market response can be dispensed with. Three consumers need it:
  - B3: `MarketStructure` and `Adoption` are mandatory at FS-1 (B3:22, 589, 640), and `ffor-env` calls "B4 market" traits (B3:328).
  - B6: disturbance → market transmission (B6:416, 549).
  - B6: leakage versus the protocol's 0.2 constant (B6:276, 383).

  **C′** is a set of Layer-2 residual supply and demand families spanning at least B4's two slopes, used as sealed world conditions with no elasticity claim. It is required at M6 for B3. Its public falsifier is TTPT event windows around documented basin shocks (Gulf hurricanes; the 2025–26 closures in E274), passing if the family's conditional price-change intervals cover realized changes. Back-issue coverage for those dates is **[U]**.
- **H-B4-D, DOWNGRADE: AMEND** by merging into E (A4). Its test result cites the built-in option numbers (A3).

## 4 Integration seams

| Seam | Finding | What the plan should do |
|---|---|---|
| fsci pin: B1:31, 393 vs B4:139, 594 | Published 0.5.1 has no MILP bound or gap, a dense m×m basis and cold nodes (L07, A5). | B1 and B4 decide jointly: keep `=0.5.1` with a forestry-owned root-LP bound, or move to a future tag containing `66d59a2ee`. Re-gate B4-SOLVE. |
| FNX: B4:140 vs B1 main closure (B1:31, 393) | B4 relies on `fnx-algorithms`, which B1's closure table does not admit. | Add `fnx-algorithms =0.4.1` (it exports `network_simplex_int`, with asupersync optional and off, B1:241), or drop it from B4. |
| Crate prefix | B1 uses `fforest-` (B1:31); B3 writes `ffor-env` (B3:328); B5 uses `ffor-` as a placeholder (B5:181). B4 names modules only (B4:189–191). | No conflict originates in B4. |
| Landbase (B1:33, 495–503) vs B4 | `Adjacency{shared_edge_mm, corner_contact}` covers green-up, and `NetworkEdge{length, grade, season}` covers owned haul and wet access. Missing: mill or market nodes and off-property routes for B4's wood-basket network (B4:342–345); per-unit slope or yarding class (B4:295; FS-2 cable); pre-horizon opening dates (B4:242). X2 reports the last two. | The Landbase gains `MarketNode`, `RouteClaim{unit→market, distance, class mix, season, provenance}`, a per-unit terrain class and `opened_at`. |
| B3 `PolicyArtifact` (B3:325, 377), B4 `PlanCertificate` (B4:423–428), B7 plan-of-record (B7:97–100) | Three names for one lifecycle. | One chain: a PolicyArtifact digest, then a PlanCertificate as B4's receipt over that digest (feasibility, bounds, gaps, coverage), then B7 ratifying both digests plus tolerances. B4's contingent policies (reservations, fallback exercise) must be expressible in B3's loop-free IR, and B4-RECOURSE should run on PolicyArtifacts. |
| B7 `var95` (B7:336, 376) vs B4's "no probabilities without a registered law" (B4:161–163) | Dispatch is B7's one mandate-eligible class (B7:214). Indeterminate VaR sits above every ceiling, so no mandate could ever issue. | B4 defines the dispatch VaR estimator as the empirical quantile over registered B4-DISPATCH episodes, and refuses otherwise. |
| B3 misspecification, B6 backbone, B2 | B6 puts `ScenarioIndex.market: PricePathId` and transmission kernels as `Assumed` claims (B6:410, 416). B3 holds price-process classes. B4-MARKET and BET-G3 test the same TTPT data. | B4 `market` accepts B6 paths and kernels and B3 classes as inputs, plus one TTPT pre-registration. The B2 `StandBeliefRef`/`RegimeColumn` seam is **[U]** (no B2 file). |
| B5 wedge vs B4 M3/M6 gates | The schedule and mill crates are locked until months 6–12. The wedge is 10–25k ac. B4-DISPATCH needs operator data that B5 does not plan for (zero free delivered series, B5:102; synthetic analog mills, B5:176). | Split B4-CHECK: contract, custody and cash rows at M3 in `ffor-market`; adjacency and regeneration rows with `ffor-schedule`. Run B4-SOLVE and B4-RECOURSE at M9–M12 on wedge-sized instances. Mark B4-DISPATCH blocked on a named data source (B7:288 shadow tenant). |

## 5 Disposition table

| ID | Target verdict | X3 disposition | Decisive evidence | What the plan should do |
|---|---|---|---|---|
| H-B4-A `bb-p3y` | KILL (high) | UPHOLD kill, plus RESURRECT as a certified default | Triangle and green-up fixtures. The 142k-t shortfall does not discriminate (P7). Separability certificate (§3). | Run independent ranking first. If the shared-row checker passes, the plan is optimal. Escalate otherwise. |
| H-B4-B `bb-jw3` | KILL (high) | UPHOLD | `fmine-optimize/CONTRACT.md:21–22`: same-period precedence, one removal. | Keep the certificate pattern only. |
| H-B4-C `bb-buy` | KILL (medium) | RESURRECT in part (C′) | B3:22, 589, 640; B6:276, 416, 549; B4's own unidentified pair | Layer-2 response families as world conditions by M6, with no calibration claim and a TTPT event-window falsifier. |
| H-B4-D `bb-tv4` | DOWNGRADE (high) | AMEND: merge into E | B4:182 vs B4:15–18. The option figures in its test result are built in (P1). | One bead live, the other superseded. |
| H-B4-E `bb-hja` | SURVIVE amended (medium) | DOWNGRADE to an unfired candidate, plus AMEND | 9.0% of PV within 2 years; decoy flip (P2); falsifier unrun | Two tiers (quote and strategic). Frozen slate rule with leave-one-out stability. Run B4-RECOURSE before any SURVIVE. |
| DE fsci-opt first backend (B4:139, 594) | Recommended | AMEND | L07; `linprog.rs:769–781`; `lib.rs:1872–1883` | Small instances only. Forestry-owned root bound under the pin. |
| DE B4-SOLVE (B4:452) | Gate at M6 | KILL as specified | m ≈ 3k–17k dense basis up to 2.05 GiB; no bound at the pin; 50–64% pairwise gaps | Re-gate at M9–M12 on ≤250 blocks, with formulation and root gap pre-registered and HiGHS as an oracle. |
| DE B4-RECOURSE (B4:453) | Gate at M6 | AMEND | 3/48 → 15.4% (52.7% clustered); tiny instances only | Add a certified-U medium tier, cluster by configuration, re-time to M9–M12. |
| DE B4-MARKET (B4:454) | Gate at M12/24 | AMEND | No-skill pass rate 44.9–45.9% (P3) | Skill margin, clustered test, retrospective pre-check, joint pre-registration with BET-G3. |
| DE B4-CHECK (B4:451) | Gate at M3 | AMEND | B5:182 lock; shared-interpretation risk | Split by crate. One hand-authored disposition per rule family. |
| DE B4-DISPATCH (B4:455) | Gate at M12+ | UPHOLD, marked blocked | B5:102, 176 (no data source) | Name the data source. Feed B7's VaR estimator. |
| DE B4-KILN (B4:456) | Gate at M12+ | UPHOLD | E169; B5:178 | Unchanged. |
| DE six modules (B4:189–200) | Recommended | AMEND | B5:178, 182; B4:505–506 | Defer `mill`. Gate cards stay in `market`/`woodflow`. |
| DE market layers (B4:347–359) | Layer 2 optional | AMEND | As for C′ | Layer 2 families required by M6 as world conditions. |
| DE FS-1 fixture (B4:460–545) | Worked case | AMEND | P1, P6, P7; probe `:126` | Add defer and waste arcs; report the option sign against stipulated costs; make price respond near capacity; debit final yield for the thin. |
| DE PlanCertificate / DecisionCard (B4:406–410, 423–428) | Recommended | AMEND | B3:377; B7:97–100, 336 | Single digest chain. Emit `var95` or an explicit Indeterminate with its estimator path. |
| DE LEV and continuation (B4:371–380) | Recommended | UPHOLD | L03, L05 | Unchanged. |
| DE FNX dispatch (B4:140) | Candidate | UPHOLD, plus a B1 closure entry | L09 | Pin `fnx-algorithms =0.4.1` in B1's table. |
| DE FA boundary (B4:394–401) | Recommended | UPHOLD | L15 (`fa-76hy`) | Unchanged. |
| DE §6.2 Fermi (B4:267–271) | Recommended | AMEND | P5 | Size the m×m basis and node re-solves, not only A. |

## 6 Decisive premises the adjudicator must check (8)

1. `git -C ~/projects/frankenscipy show v0.5.1:crates/fsci-opt/src/lib.rs | grep -c mip_dual_bound` returns `0`, and `git -C ~/projects/frankenscipy tag --contains 66d59a2ee` is empty. Optionally, confirm the crates.io crate's `.cargo_vcs_info.json` sha1 is `3056a0db`.
2. B1:31 and :393 pin fsci-* `=0.5.1`, not a git revision.
3. `sed -n 769,781p ~/projects/frankenscipy/crates/fsci-opt/src/linprog.rs` shows an m×m dense basis per refactor, and `sed -n 1866,1884p …/lib.rs` shows a cold `linprog` per branch-and-bound node.
4. `B4_economics_probe.py:85–87,171`: the 30-year option loss equals −PV(fee) because every shock margin is ≤ 0. Change the shock cost to `(24,20,20)` and the sign flips to +$1.384m.
5. B3:589 ("`MarketStructure` and `Adoption` conditions are mandatory") and B6:549 ("delivers the salvage glut … to B4's wood-basket model") against B4:181 (C KILL) and B4:350 (Layer 2 "optionally").
6. B5:182 puts `ffor-schedule` and `ffor-mill` in months 6–12, against B4:451–453 gating adjacency, regeneration and 1,000-block solves at M3 and M6.
7. B4-MARKET's pass rule (B4:454) has no margin or test. Re-run P3 in Appendix A: about 45% pass for carry-forward plus tiny noise.
8. B7:336 makes VaR Indeterminate count as above every ceiling, against B4:161–163, which permits no probabilities without a registered joint law. Dispatch (B7:214) has no estimator.

## 7 Bead updates

The table below lists the lines appended to each bead's description, in the format `cross_exam: X3 <disposition> <one line>`:

| Bead | Appended line |
|---|---|
| `bb-p3y` | `cross_exam: X3 UPHOLD+RESURRECT kill stands on adjacency; 142k shortfall non-discriminating; resurrect as default when shared-row checker passes (exact certificate)` |
| `bb-jw3` | `cross_exam: X3 UPHOLD mining precedence is same-period-or-earlier with one removal; regeneration lag and green-up packing are new laws` |
| `bb-buy` | `cross_exam: X3 RESURRECT(partial) C′ = uncalibrated Layer-2 response families as world conditions; B3 MarketStructure and B6 leakage/salvage kernels need them by M6` |
| `bb-tv4` | `cross_exam: X3 AMEND merge into E (same design); option figures in test_result are fixture-forced (loss = fee annuity)` |
| `bb-hja` | `cross_exam: X3 DOWNGRADE falsifier unfired; covers ≤9% of FS-1 PV (quote horizon); minimax regret flips with a decoy; needs strategic tier + frozen slate rule` |

## Appendix A · X3 counter-probes (standard library; `python3 -I x3_probe.py`)

```python
from fractions import Fraction as Q
import math, random
RATE = Q(5, 100); ROT, THIN_AGE, YEARS, ACRES = 28, 15, 30, 100_000
STUMP_N, FINAL, THIN, FEE = (8, 18, 28), (20, 25, 55), 20, 60_000
STANDS = [(i % ROT, 100) for i in range(ACRES // 100)]
def pv(v, t): return v / (1 + RATE) ** t
def owner_uplift(vol, bids, cost, stump, cap):      # same greedy rule as B4 dispatch()
    m = [b - c - s for b, c, s in zip(bids, cost, stump)]; gain = 0
    for i in sorted(range(3), key=lambda i: (-m[i], i)):
        if m[i] > 0: send = min(cap, vol[i]); cap -= send; gain += send * m[i]
    return gain
def option_increment(shock_years, shock_cost, shock_cap):  # terminal identical in both policies
    total, coh = Q(0), list(STANDS)
    for y in range(1, YEARS + 1):
        mat = sum(a for g, a in coh if g + 1 == ROT); th = sum(a for g, a in coh if g + 1 == THIN_AGE)
        vol = (mat * FINAL[0] + th * THIN, mat * FINAL[1], mat * FINAL[2])
        g = (owner_uplift(vol, (22, 41, 49), shock_cost, (1, 18, 28), shock_cap) if y <= shock_years
             else owner_uplift(vol, (28, 41, 49), (18, 20, 20), STUMP_N, 125_000))
        total += pv(g - FEE, y); coh = [((g2 + 1) % ROT, a) for g2, a in coh]
    return total
# P1
for cost, cap in (((24,24,24),50_000), ((24,22,22),50_000), ((24,20,20),50_000), ((24,20,20),125_000)):
    print("P1", cost, cap, float(option_increment(30, cost, cap)))
print("P1 fee annuity", float(-sum(pv(FEE, t) for t in range(1, 31))))
# P2
def regret_choice(o):
    best = [max(v[i] for v in o.values()) for i in range(2)]
    r = {k: max(b - x for b, x in zip(best, v)) for k, v in o.items()}; return min(r, key=r.get), r
s = {"idle": (0, 0), "reserve": (70, 45), "all_weather": (55, 52)}
print("P2", regret_choice(s), regret_choice(dict(s, decoy=(20, 100))))
# P3: 3 rows, common release shock, 12 scored releases, pass iff forecaster MAE < carry-forward MAE
rng = random.Random(20261127)
for eps, obs in ((0.05, 0.0), (0.25, 0.0), (0.05, 0.5), (None, 0.5), (None, 0.0)):
    passes = 0
    for _ in range(20000):
        lat = [[0.0] * 3]
        for _r in range(14):
            c = rng.gauss(0, 1); lat.append([lat[-1][j] + 0.6 * c + 0.8 * rng.gauss(0, 1) for j in range(3)])
        seen = [[x + obs * rng.gauss(0, 1) for x in row] for row in lat]; ecf = efc = 0.0
        for r in range(3, 15):
            for j in range(3):
                cf = seen[r - 1][j]
                fc = sum(seen[r - k][j] for k in (1, 2, 3)) / 3 if eps is None else cf + eps * rng.gauss(0, 1)
                ecf += abs(seen[r][j] - cf); efc += abs(seen[r][j] - fc)
        passes += efc < ecf
    print("P3", eps, obs, passes / 20000)
# P4: one-sided 95% Clopper-Pearson upper bound
def cp_upper(k, n, a=0.05):
    lo, hi = k / n, 1.0
    for _ in range(80):
        mid = (lo + hi) / 2; cdf = sum(math.comb(n, i) * mid**i * (1 - mid)**(n - i) for i in range(k + 1))
        lo, hi = (mid, hi) if cdf > a else (lo, mid)
    return hi
for k, n in ((0, 60), (1, 12), (3, 48), (3, 12), (2, 24), (2, 20)): print("P4", k, n, round(cp_upper(k, n), 3))
# P5: dense basis at 1,000 blocks x 6 columns, 25x40 grid
pairs = 25 * 39 + 24 * 40
for c in (1, 4, 8):
    m = 1000 + pairs * c + 90; print("P5", c, m, m * m * 8 / 2**30, 2 * m**3 / 3 / 1e12)
# P6 utilisation: (142000/160000, 87500/95000, 192500/215000, 422000/450000)
# P7 shortfall with defer thin (70,000 t left) and with final pulp tops as declared waste (0 t)
```

`x3_horizon.py` imports B4's probe by path, replays the normal pay-as-cut loop through its `dispatch` and `forest_value`, and prints the PV share of years 1..h against the total with terminal: 4.6% (1), 9.0% (2), 13.2% (3), 21.0% (5).
