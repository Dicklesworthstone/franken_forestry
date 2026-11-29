# Validation probe R1: self-containment and justification

Read-only probe, following the planning-workflow validation loop. Two checks:
- **Self-containment.** Could a fresh implementing agent build each bead and prove its `done_when` without asking a
  human? It may use only the assembled plan and the sections the bead cites.
- **Justification.** Does each sampled architectural decision (ADR) carry a paragraph of *why* and name the
  alternatives it rejected?

No plan, part or bead file was edited.

**Inputs.**
- The plan was assembled to scratch with `python3 -I planning/tools/assemble_plan.py --out <scratch>/plan.md`:
  10,786 lines and 1,175,272 bytes, problems=0. The assembler warned that this is over its 1,150,000-byte cap.
- `planning/beads/beads.tsv`, which assembly rewrites, came out byte-identical to a backup taken just before.
- Line numbers below (`plan:N`) refer to that assembly.
- **A concurrent change, not made by this probe.** P4's bead files (WP-07, WP-09, WP-12) changed at 22:58.
  `beads.tsv` was regenerated at 23:02, removing BD-322 and BD-323. P4.md itself changed at 22:57, after the
  assembly.
  - Of the probed beads, only BD-236's row changed. It gained two clauses: TTPT visibility after recorded
    availability, and per-seed reproducibility of DiscretionaryLeague worlds.
  - I re-checked BD-236, BD-310 and BD-401 against the current P4.md. Every finding below still holds.

**Mid-integration.** P3B, P5A, P5B and the lead files are still mid-integration (XREF_REPORT_R1b.md). Findings
routed to them may already be in hand.

## Summary

| Verdict | Beads | Count |
|---|---|---|
| **No**: a fresh agent must ask a human or choose a load-bearing design itself | BD-374, BD-105, BD-236, BD-475, BD-275, BD-221 | 6 |
| **Partly**: buildable only by inventing details another agent would choose differently | BD-516, BD-367, BD-048, BD-310, BD-401, BD-429 | 6 |
| **Yes, with gaps**: buildable and provable; small holes | BD-027, BD-065, BD-450 | 3 |

**Suspicions.** Before probing I named four beads I expected to be under-specified: BD-027, BD-105, BD-275 and
BD-475. Three were confirmed (BD-105, BD-275, BD-475). BD-027 turned out better specified than I expected.

**ADRs.** None of the 6 sampled ADRs has a full paragraph of *why*. Five give at least one sentence. The sixth,
ADR-DATA-02, gives none in its own bullet; its reasons sit in §33.2's verdict table. Four of the 6 name at least
one rejected alternative somewhere in the plan, and two name none (ADR-FIELD-02, ADR-RISK-07).

**Five patterns account for most gaps.** They are listed under "Systemic patterns" below:
1. load-bearing content cited only to external documents;
2. types named but never defined;
3. `done_when` clauses that assert activity rather than an outcome;
4. tested refusals with no code;
5. one concept defined twice in two parts.

## How the beads were chosen

The candidates were the 375 beads in `beads.tsv` outside WP-04, WP-05 and WP-10, and outside any bead citing
§13–§16. P3A owns those (I wrote P3A and its bead files), and BD-369, the WP-11a sub-exit, was skipped for the same
reason.

From those, one bead per work package (two from WP-11, the largest) was picked for obscurity: unusual subject
matter, cross-part inputs, or sources outside the plan. Four were picked because I expected them to be
under-specified.

| Bead | WP | Owner | Why picked |
|---|---|---|---|
| BD-027 | WP-00 | P5A §30 | obscure; no § in title; **suspected** |
| BD-048 | WP-01 | P2 §7 | obscure type family (UU terms) |
| BD-065 | WP-02 | P2 §12 | obscure ledger semantics |
| BD-105 | WP-03 | P5B §33 | data synthesis from five public sources; **suspected** |
| BD-221 | WP-06 | P3B §26 | named algorithm (preposterior nested MC) |
| BD-236 | WP-07 | P4 §27 | cross-part market inputs |
| BD-275 | WP-08 | P2 §10 | labelled HYPOTHESIS; **suspected** |
| BD-310 | WP-09 | P4 §29 | determinism under a byte budget |
| BD-367 | WP-11h | P3C §21 | typed absence plus a pre-registered case table |
| BD-374 | WP-11m | P3B §18 | consumes a WP-14 worker surface |
| BD-401 | WP-12 | P4 §28 | provenance semantics |
| BD-429 | WP-13 | P5B §33 | legal-rate and macro lanes |
| BD-450 | WP-14 | P5A §32 | handbook equations with known answers |
| BD-475 | WP-15 | P3C §21 | three deliverables in one bead; **suspected** |
| BD-516 | WP-16 | P3C §25 | nine checks named in one sentence each |

## Findings, ranked

Rank follows the cost of the gap to an implementing agent: blockers first, then invented details, then small holes.
The kinds of gap are the probe's categories: type, threshold, file format, algorithm choice, data source, verb,
owner decision, and refusal code.

| # | Bead | Verdict | What is missing (kind) | Should live in | Route to |
|---|---|---|---|---|---|
| 1 | BD-374 kiln stage | No | The default stage, the "empirical batch envelope", has no variables, form or data, only `B4:319–321` (algorithm choice, data source). No main-side refusal code for an undeclared sorption closure (refusal code). | §18.7 and §18.9 (an envelope type with inputs and source); §18.11 | P3B |
| 2 | BD-105 analog mill universe | No | §33.8 never describes the builder: no synthesis algorithm, no anonymization rule, no meaning for "conservation of TPO aggregate checks" (algorithm choice, threshold). No source for the 2025–26 closure list (data source), no output format (file format), no handoff to BD-199 (owner decision). | §33.8; §19.3 node schema | P5B, P3B, lead |
| 3 | BD-236 gym market conditions | No | Two incompatible types for one concept: §19.9 `PriceProcess { MeanReverting { rho }, RegimeShift { mu }, … }` and §27.4 `PriceKind { MeanReverting { half_life }, RegimeShift, … }` (type, owner decision). `LeagueSpec` and `NamedShock` are undefined (type). The η family has no range (threshold). | §27.4 and §27.6, with §19.9; lead rules which type is canonical | P4, P3B, lead |
| 4 | BD-475 salvage, transmission, insurance | No | The bead's channel list does not match the `Channel` enum (type). The Assumed kernel rows have no lag or effect values, and no source beyond `B6 §6.2` (data source, owner decision). `insurance_above_assumed_refused` has no code (refusal code). `CapacityPath` and the `--terms` input are undefined (type, file format). Degrade deadlines have no parameters (data source). | §21.5, §21.6, §21.7; §17 for the degrade clock | P3C, P3B |
| 5 | BD-275 `SequentialPit` | No | The algorithm is only "mining §10.4" (algorithm choice). `ResolutionOrder` is undefined (type). No alarm level for the two e-processes (threshold). The `done_when` asserts no outcome. | §10.6 | P2 |
| 6 | BD-221 VOI | No | No outer and inner draw counts, target SE or stopping rule (algorithm choice, threshold). `VoiEstimate` is undefined (type). No observation model behind `--test <obs-key>`, and no source for acquisition and delay cost (data source). Two VOI verbs (owner decision). | §26.4, §26.11 | P3B, lead |
| 7 | BD-516 QoE checks | Partly | Checks (2)–(8) have no inputs or formula (algorithm choice). No flag thresholds for G-QOE-1 (threshold). No company-period fixture for the e2e (data source). | §25.3; §26.9 | P3C, P3B |
| 8 | BD-367 survey absence and the 41-case table | Partly | `q_min` has no value (threshold). The 41-case table has no case schema and no rule for "unambiguous", and no one is named to curate or elicit it (file format, owner decision). | §7.5 (G-ABS); §21.9 | P2, P3C |
| 9 | BD-048 UU terms | Partly | No `UuTerm` enum (type). No "decision-facing" predicate (algorithm choice). No value for the catch-all h₀ floor (threshold). No reference-class registry file or row format (file format). | §7.4; Appendix H registry table | P2, lead |
| 10 | BD-310 briefs | Partly | No overflow rule or in-class order under the byte budget (algorithm choice). No packet schema (file format). No store for `--since` bases (data source). No code for the `--budget-tokens` refusal (refusal code). | §29.8 | P4 |
| 11 | BD-401 agent-output adoption | Partly | No "independent source" predicate (algorithm choice). No reconciliation tolerance (threshold). "Mixed load" is undefined. No named tests. | §28.12; §7.3 ADR-CLAIM-05 | P4, P2 |
| 12 | BD-429 macro and trade lane | Partly | No housing-starts series ID or horizons (data source). The AD/CVD and §232 "rate monitors" have no scoring rule (algorithm choice). The +4-month revision rule is still [U] in §33.9 and §10.4. Closing OPEN-DATA-3 also needs the GHGRP AA rule, outside this bead (owner decision). | §33.9, §33.11; §10.4 | P5B, P2 |
| 13 | BD-027 drift record | Yes, with gaps | `b1_substrate_probe.py` has no path in the plan, and nothing says whether xtask ports it or calls it (data source, owner decision). No re-pin versus no-op rule outside FA (threshold). | §30.6 P-6; §30.11 | P5A |
| 14 | BD-065 author principals | Yes, with gaps | No code for a record without a `Principal` (refusal code). "Structural segmentation" is undefined (algorithm choice). | §12.3, §12.5 | P2 |
| 15 | BD-450 law completeness | Yes, with gaps | The Sitka inputs are absent, so the known answers cannot be re-derived from the plan (data source). Eq. 4-9 has no known answer (threshold). Sitka's axis meets S-1's convention-row rule (owner decision). | §32.1, §32.5, §32.6 | P5A |

## Per-bead detail

### 1. BD-374: §18.7 kiln stage on the WP-14 surface (WP-11m) — No

**Present.**
- §18.7 (`plan:3560`) describes the worker physics and the surface axes.
- `KilnSurface` is a type (§18.9, `plan:3614`), and 176 is its gating refusal (§18.11, `plan:3643`).
- The order is sound: BD-374 → BD-469 → BD-466 → BD-465 (WS-KILN).

**Missing.**
- **The empirical batch envelope.** It is the bead's default, and the only kiln model if KILL-MILL-1 fires, yet
  the plan never defines it. §18.2 adopts it (`plan:3475`) and KILL-MILL-1 falls back to it (`plan:8384`), but
  neither gives its variables (final moisture, time to target, energy, downgrade), its form (table, bounds or
  regression) or its data. The only source is `B4:319–321`, an external document. This needs a definition and a data
  source in §18.7, and a type in §18.9.
- **The undeclared-closure refusal.** The `done_when` says "an undeclared run refuses". OPEN-MILL-2 says "run
  refused if undeclared" but gives no code. 176 covers ungated surfaces, and P5A's 535 is the worker's code. Main
  needs its own code, or a statement that 535 propagates.

**Incidental.** The GATE-MILL-02 register row says M2 (`plan:8278`). §18.13 says "M3+, after OPEN-MILL-1"
(`plan:3659`), and BD-377 says M3.

### 2. BD-105: §33.8 analog mill-universe builder (WP-03) — No

**Present.**
- §19.3 (`plan:3723`) lists node attributes: a capacity triple (E221), residue outlets (E229), the E230 maximum
  haul, and dated entry and closure `MarketEvent`s.
- §33's source tables list FRS/ECHO, GHGRP, EIA-63C, CBP and TPO as free proxies for the paid mill databases.

**Missing.**
- **The builder itself.** §33.8 lists mirrors only and never describes the builder:
  - how the 3–5 mills are synthesized from aggregates, and how capacities are drawn or perturbed;
  - what "conservation of TPO aggregate checks" asserts (for example, the analogs' sum equals the county or state
    TPO total within a tolerance);
  - the anonymization rule that makes zero real-company branding testable.
- **The closure list.** "2025–2026 closures applied" needs a source. Closure news is not a mirrored source; E274 is
  evidence, not an input.
- **The output.** It needs a format, or a statement that it writes §19.9 `MarketNode` rows.
- **The handoff.** BD-199 runs after BD-105 (BD-199 → BD-119 → BD-107 → BD-105). Yet BD-199's `done_when` seeds
  nodes "from mirrored TPO, EPA FRS/ECHO, EIA-63C and BC lists" again, and neither bead says BD-199 consumes
  `Analog-Mill-*`. The lead should say whether this is one artifact or two.

### 3. BD-236: §27.6 market conditions, price classes and identifiability probes (WP-07) — No

**Present.**
- `MarketCondition` and `PriceKind` are typed (§27.4, `plan:5549–5550`).
- KA-12 (the exact-martingale member) is defined in §27.12.
- The growth-versus-cruise probe comes from §14.8's GATE-GROW-RECON-01.
- BD-236 runs after BD-198 (through BD-229).

**Missing.**
- **One price-process type.** §19.9 (`plan:3830`) has
  `PriceProcess { MeanReverting { rho: Ratio }, NearRandomWalk, RegimeShift { mu: Ratio }, Seasonal }`, and BD-198
  builds it first. §27.4 has `PriceKind { MeanReverting { half_life: ForestTime }, NearRandomWalk, RegimeShift,
  Seasonal }`. The parameters differ (ρ against a half-life; a regime shift with and without μ). An agent arriving
  at BD-236 finds one type built and the cited section asking for another. The lead should rule which is canonical,
  and the other section should cite it.
- **`LeagueSpec` and `NamedShock`.** These are the payloads of `DiscretionaryLeague` and `Stress`, and they appear
  only in the enum.
- **The η family.** INV-MKT-4 requires η as a family, never a point. The plan gives only point values inside PX
  narratives (η = 0.1, 0.25, 1; `plan:5856`), never the family's range or shape.
- **The `done_when`.** "Unit tests per condition pass" asserts nothing per condition. A known answer per condition
  would make it provable (for example, the KA-12 timing gain inside NearRandomWalk).

### 4. BD-475: §21.5 salvage epochs, transmission kernels and insurance (WP-15) — No

**Present.**
- ADR-RISK-07, -08 and -10 (§21.3).
- `TransmissionKernel`, `InsuranceTerms` and `LossTriple` (§21.6, `plan:4263–4268`).
- The E216 channel narrative (`plan:4226–4231`).

**Missing.**
- **The channel set.** The `done_when` lists "damage, Access, Mill, Market, degrade clock, Contractor". The enum is
  `Channel /* Market|Contractor|Access|Mill|Ins */`: damage and the degrade clock are not variants, and `Ins` is
  not in the bead. One list has to win.
- **Kernel values.** Every kernel row needs lag and effect intervals. The plan gives none (glut duration, price
  depression, contractor loss), and the only source is `B6 §6.2`. These are Assumed values, so they need an owner
  decision or a cited elicitation, recorded where the rows live.
- **The `insurance_above_assumed_refused` code.** It appears in no §21.7 row.
- **`CapacityPath` and `--terms`.** `CapacityPath` is named, not defined. `fforest risk insurance scenario --terms
  T` has no input format: a file, a claim ID, or `InsuranceTerms` as TOML.
- **Degrade deadlines.** Stain, insect and char deadlines "go to the degrade clock (§17)", but no deadline values or
  sources appear.

### 5. BD-275: §10.6 `SequentialPit` monitor (WP-08) — No

**Present.**
- The `Monitor::SequentialPit { order, loc, disp }` variant (`plan:1227`).
- `BettingEProcess` is lifted (L-04).
- BD-293's `done_when` measures detection delay against CUSUM later.

**Missing.**
- **The algorithm.** The plan's only description is that `SequentialPit` "carries mining's spatial-front PIT (mining
  §10.4) over to auction close order and FIA plot release order" (`plan:1246`). It never says which statistics of
  the PIT values the location and dispersion processes bet on, or how bets are sized. That content lives outside the
  plan.
- **`ResolutionOrder` and the alarm level.** `ResolutionOrder` is undefined. Neither process has an alarm level
  (for example e ≥ 1/α, with α stated), and CUSUM's `h` has no value either.
- **The `done_when`.** "Unit tests run … over auction close order and FIA plot release order" can pass while
  detecting nothing. The HYPOTHESIS label covers speed, not correctness. A planted-shift known answer would make it
  provable: an alarm within k resolutions on a planted location shift, and a false-alarm rate ≤ α on null
  sequences.

### 6. BD-221: §26.4 VOI by preposterior nested Monte Carlo (WP-06) — No

**Present.**
- §26.4 (`plan:5206`) gives the method's name.
- VOI is net of acquisition and delay cost, Indeterminate within 2·SE, and zero when nothing could flip the choice.
- G-DEC-HINDSIGHT and 196 (§26.9).
- GATE-DEC-02 counts fixtures (6 no-flip, 6 Indeterminate).

**Missing.**
- **The estimator's parameters.** No outer (preposterior) and inner draw counts, and no target SE with a stopping
  rule. `--mc-se` could be either a target or a report. Draws also need stream keys under ADR-DET-02.
- **`VoiEstimate`.** Its fields are undefined, though `voi: Vec<VoiEstimate>` sits on `DecisionCard`.
- **The observation model.** `--test <obs-key>` needs a likelihood of each test outcome given the world state.
  `ObservationKey` is defined for market forecasts (§19.9), but cruise, re-cruise and lidar tests have none here.
  P3A §14.7's `inventory voi` row says "OPEN without an observation model".
- **Costs.** No source for acquisition and delay cost: a cost card or the `buy_evidence` alternative's cost.
- **Two VOI verbs.** `fforest decision voi` (§26.11) and `fforest inventory voi` (§14.7). The lead should say which
  computes VOI and which wraps it.

### 7. BD-516: §25.3 nine QoE checks as pack controls (WP-16) — Partly

**Present.** §25.3 (`plan:5004–5010`) enumerates the nine red flags. The G-QOE-1 mapping covers checks (1), (2),
(3), (4) and (9), and check (1) names its comparator (§16's sustainable-yield claim).

**Missing.**
- **Formulas.** Checks (2)–(8) are one-line red flags with no inputs and no formula:
  - (4): where "sustaining need" comes from;
  - (5): what counts as working-capital liquidation, and what defines a downturn;
  - (6): how "hides replacement cost" is measured;
  - (7): the ROIC definition, and what counts as the same assets;
  - (8): what counts as a peak spread.
- **Thresholds.** Each check returns a Claim, never a verdict word, which is right. But G-QOE-1 must flag items
  (§26.9), and flagging needs thresholds that neither §25.3 nor §26.9 states.
- **The fixture.** `e2e/acct_qoe.sh` has no company-period fixture to run on.

### 8. BD-367: typed survey absence, staleness guards and the KILL-RISK-PHYS table (WP-11h) — Partly

**Present.**
- `EffortRecord` is typed (§21.6, `plan:4261`). The `DecayLaw` default is A2 → A1 after one growing season (§7.6,
  OPEN-RISK-2 alias).
- 402, 403, 122 and 491 are all coded. KILL-RISK-PHYS gives its pass rule (≥ 34 of 41 in band, 0 unambiguous sign
  inversions).

**Re-derived.** P(X ≥ 34 | n = 41) is 0.952 at p = 0.9 and 0.046 at p = 0.7. For 12 cases at ≥ 9, it is 0.974 and
0.493. All match §21.9.

**Missing.**
- **`q_min`.** INV-RISK-4 and G-ABS (§7.5, `plan:736`) both use it, and neither gives a value or a rule for one.
- **The 41-case table.** Its contents are left to "literature or elicited intervals", with no schema (treatment
  pair, outcome, interval, source, unambiguity criterion) and no one named to curate or elicit. An agent can
  satisfy the `done_when` by registering fewer than 41 cases, which records the fallback. That is a fail-closed
  path, but a cheap one. The plan should say who supplies the cases, and by when.

### 9. BD-048: `UuTerm` forms and the reference-class registry (WP-01) — Partly

**Present.**
- ADR-CLAIM-04 lists four forms: reference-class ε, catch-all h₀ with a floor, `FlipMargin` with `NotStated`, and
  `NotDecisionRelevant{justification}`.
- The default forms by domain (§7.4, `plan:693`), INV-CLAIM-2, G-UU → 490, and OPEN-CLAIM-2's fail-closed default.

**Missing.**
- **The enum.** `Claim.uu: Option<UuTerm>` is the only appearance of `UuTerm` in §7.4. Its variants and fields are
  never written.
- **"Decision-facing".** No predicate: a flag on the claim, being consumed by a `DecisionCard`, or a measurand
  family. The unit test needs one.
- **The catch-all floor.** It has no value.
- **The registry.** No file or row format, though `fforest refclass list|show` and "REFCLASS row" exist.
  Appendix H's registry table should carry it.

### 10. BD-310: briefs with deterministic byte budgets (WP-09) — Partly

**Present.** The §29.8 priority order, ADR-SURF-05, INV-SURF-7, OPEN-SURF-2's default (canonical-JSON bytes) and
the `--since` semantics.

**Missing.**
- **Overflow and order.** What is cut when one priority class overflows the budget, and in what order items appear
  inside a class. Determinism over 20 runs needs both, and two agents would choose differently.
- **The packet schema.** Fields, citations, and any truncation marker.
- **The `--since` store.** Where earlier briefs are kept so a base digest resolves (CAS, ledger, or recomputation
  from the as-of time).
- **The tokens refusal.** It has no code; the `done_when` gives only exit 2.

### 11. BD-401: agent-output assertions and the adoption path (WP-12) — Partly

**Present.** §28.12 (`plan:6463–6470`) and ADR-CLAIM-05 give the path: Agent-origin Assertions leave quarantine by
human adoption or by deterministic reconciliation against an independent source.

**Missing.**
- **"Independent source".** No predicate: disjoint provenance roots, different publishers, or no shared CAS
  ancestor. "Two copies of one source" needs the same predicate.
- **Reconciliation tolerance.** No agreement tolerance for when reconciliation yields `Derived`.
- **"Mixed load".** It is undefined.
- **The `done_when`.** "Unit tests and an e2e script pass" names neither.

### 12. BD-429: exogenous macro and trade driver lane (WP-13) — Partly

**Present.**
- The WPU0811 lane in §10.4 (5, 11 and 23 monthly resolutions by months 6, 12 and 24; `plan:1156`) and in §33.9
  (n = 23, MDE δ ≈ 0.52).
- OPEN-DATA-3's fail-closed default (verified 2026-10-19 rates and a 10% §232 range; §33.11).

**Missing.**
- **Housing starts.** No series ID and no forecast horizons.
- **The rate monitors.** No rule for what the AD/CVD and §232 monitors score: a rate change event, or a forecast of
  a rate.
- **The revision rule.** The bead fixes "+4 mo", but §33.9's lane table and §10.4 both still mark it [U].
- **OPEN-DATA-3.** It also covers the GHGRP Subpart AA final rule, so this bead cannot close it alone.

### 13. BD-027: GATE-SUB-02 first quarterly drift record (WP-00) — Yes, with gaps

**Present.**
- P-6 (§30.6, `plan:7033`) and the GATE-SUB-02 row (§30.11): "a record with a decision exists for the quarter".
- BD-019 writes the record. M0 is months 0–3, so the first quarter ends with M0, in time for BD-029 (WP-00's exit).

**Missing.**
- **The probe script.** `b1_substrate_probe.py` has no path in the plan. It exists only at
  `planning/brenner/deliverables/scripts/`. Nothing says whether xtask ports it or shells out to it.
- **The re-pin rule.** No rule for re-pin versus no-op, except ADR-FA-05's rule for FA.
- **The `done_when`.** It omits P-6's re-derivation of the CardPin blob IDs.
- **The quarter.** Months since M0 start, or a calendar quarter, is unstated.

### 14. BD-065: author principals and structural segmentation (WP-02) — Yes, with gaps

**Present.** The `Principal` enum is fully typed (§12.4, `plan:1626`). BD-280 states the segment key: family,
estimand, lane, region, horizon and author.

**Missing.**
- **The missing-principal code.** No refusal code for a record without a `Principal`. With a typed field this
  arises at decode or admission, and §12.5 has no code for it.
- **"Structural" segmentation.** Undefined: segments by principal kind or by exact identity, which matters for
  `Agent{session}`, and with or without a storage layout.
- **The ADR's *why*.** ADR-LEDGER-05 (`plan:1601`) has none.

### 15. BD-450: law completeness and the Eq. 5-3 and Eq. 4-9 analogues (WP-14) — Yes, with gaps

**Present.**
- §32.1 (`plan:7409`) names the five claims `WoodMoistureLaw` reads, and why loblolly is incomplete.
- `LawCompleteness` (§32.10), INV-CARD-3 and 532.

**Re-derived.** The Sitka known answers reproduce exactly under Eq. 5-3:
P = P₁₂ (P₁₂/P_g)^((12 − M)/(M_p − 12)), with P₁₂ = 10,800 MPa, P_g = 8,500 MPa and M_p = 27%. That gives
10,800.000, 9,813.452 and 8,917.023 MPa at 12%, 18% and 24% MC. I back-solved P_g and M_p from the bead and have
not checked them against the pinned pack [U].

**Missing.**
- **The Sitka inputs.** The plan never states them, so the known answer cannot be re-derived from the plan.
- **Eq. 4-9.** It has no known answer, though the title names it.
- **Sitka's axis.** §32.6 S-1 refuses untagged axes "without a convention row", and Sitka's axis is `dimensional`
  (`plan:7487`). The plan should say whether Sitka needs a convention row or is exempt.

## Justification check: 6 ADRs at random

**Sampling.** Six ADRs were drawn with `random.Random(20261127).sample` from the 189 register rows that remain after
excluding P3A (author independence) and tombstone or alias rows. Population: `gen_registers.collect` over
`planning/plan_parts`, sorted by ID.

**Criteria.** The skill asks for "a paragraph of *why*". The probe also asked for named rejected alternatives,
counted wherever the plan records them (in the ADR, or in its section's or another part's "Verdicts on method"
table).

| ADR | Part | *Why* in the ADR | Rejected alternatives | Verdict |
|---|---|---|---|---|
| ADR-ACCT-10 `fa` call protocol | P3C §25.3 | Reasons inside the steps ("FA confines file reads", "FA checks presence and kind, not content"); no *why* for the protocol as a whole | One, inline: "never by a resend". §25.2's KILL row (link FA crates) belongs to ADR-ACCT-01 | Partial |
| ADR-SUB-06 FA by subprocess only | P5A §30.3 | One sentence: FA links asupersync 0.5.0 and was RED at its last verified tip (E078) | Linking FA crates is a KILL, but in P3C §25.2, not in §30.2 | Partial |
| ADR-FIELD-02 text is data | P3C §24.3 | One sentence: "a contractor PDF is the cheapest injection route" | None in the ADR or in §24.2 (for example, sanitize-and-trust or model-based filtering) | Fails on alternatives |
| ADR-FSIM-06 no direct FrankenSim consumption M0–M3 | P5A §32.3 | A fragment: "Component v0, a path-only build on another nightly, nothing above L2" | Yes: H-B1-B KILL (§30.2); §32.2 rejects a FrankenSim CLI subprocess and keeps the path airlock as a later pattern | Thin *why*; alternatives pass |
| ADR-RISK-07 transmission kernels are Assumed until scored | P3C §21.3 | One sentence: no calibrated free estimate; Southern stumpage cannot power a claim inside 24 months | None: §21.2 has no row for calibrated or fitted transmission | Fails on alternatives |
| ADR-DATA-02 TTPT + TX FIA as sole Southern anchor | P5B §33.3 | None in the bullet | Strong, in §33.2: LDAF DOWNGRADE (40% and 53% pine-cell suppression, a −28% prior-quarter revision), REIT 10-K KILL, paid-proxy PDF KILL, pooled PNW + South KILL | *Why* sits in the verdict table, not the ADR |

**Result.** 0 of 6 meet the skill's "paragraph of *why*". The plan's house style is a one-sentence `*Why:*`, which
5 of 6 meet. Rejected alternatives are named for 4 of 6, and for two of those only in a verdict table or another
part.

**Recommendation (owner decision).** Rather than rewrite all 224 registered ADRs into paragraphs, have each ADR cite the §N.2
verdict row(s) it rests on: "Rejects: §33.2 row 4". That makes the alternatives checkable, and the verdict rows
already carry most of the reasoning. ADRs with no verdict row (ADR-FIELD-02, ADR-RISK-07) would then need one added.
`check_xrefs.py` could enforce the link in a later round.

**Incidental.** ADR-LEDGER-05 (P2 §12.3, `plan:1601`), seen while probing BD-065, has no *why* at all.

## Systemic patterns

1. **Load-bearing content cited only outside the plan.**
   - `mining §10.4` (BD-275), `B4:319–321` (BD-374), `B6 §6.2` (BD-475) and `b1_substrate_probe.py` (BD-027).
   - The skill's bar is "never need to refer back to external docs".
   - A citation is fine as lineage. The algorithm, data or script location it stands for must also be in the plan.
2. **Types named but never defined.**
   - `UuTerm` (BD-048), `VoiEstimate` (BD-221), `LeagueSpec` and `NamedShock` (BD-236), `CapacityPath` (BD-475),
     `ResolutionOrder` (BD-275), and the brief packet (BD-310).
   - A grep for each found only the use site.
3. **`done_when` clauses that assert activity, not an outcome.**
   - "Unit tests run" (BD-275), "unit tests per condition pass" (BD-236), "unit tests and an e2e script pass"
     (BD-401), "unit and e2e snapshot-and-score script pass" (BD-429).
   - Each passes while proving nothing about the behaviour it names. A planted known answer per clause fixes it.
4. **Tested refusals with no code.**
   - A missing principal (BD-065), insurance above Assumed (BD-475), an undeclared kiln closure on the main side
     (BD-374), and token budgets (BD-310).
   - The spine §S10 registry needs a row for each, or the bead should name an existing code.
5. **One concept defined twice in two parts.**
   - `PriceProcess` (§19.9) and `PriceKind` (§27.4): BD-236.
   - Analog mill seeding in BD-105 (§33.8) and BD-199 (§19.3).
   - `decision voi` (§26.11) and `inventory voi` (§14.7): BD-221.
   - The lead should rule which is canonical in each case.

## Routing by part

| Part | Findings (rank) | Status |
|---|---|---|
| P2 | 5 (BD-275), 8 (`q_min`), 9 (BD-048), 11 (ADR-CLAIM-05), 12 (§10.4 [U]), 14 (BD-065); ADR-LEDGER-05 *why* | — |
| P3B | 1 (BD-374; GATE-MILL-02 milestone), 2 (§19.3 node schema), 3 (§19.9 type), 4 (§17 degrade clock), 6 (BD-221), 7 (§26.9 thresholds) | mid-integration |
| P3C | 4 (BD-475), 7 (BD-516), 8 (41-case table); ADR-FIELD-02, ADR-RISK-07 alternatives; ADR-ACCT-10 *why* | — |
| P4 | 3 (BD-236), 10 (BD-310), 11 (BD-401) | — |
| P5A | 13 (BD-027), 15 (BD-450); ADR-SUB-06 and ADR-FSIM-06 *why* | mid-integration |
| P5B | 2 (BD-105), 12 (BD-429); ADR-DATA-02 *why* | mid-integration |
| Lead | 2 (one artifact or two), 3 (canonical price type), 6 (which VOI verb), 9 (Appendix H registry row); the ADR-to-verdict-row convention | mid-integration |
| P3A | none probed (author excluded); `inventory voi` appears only as the other half of finding 6 | — |

## Method and reproducibility

- **Sections read.** Every section each bead cites. For each bead's types, codes and IDs, a plan-wide grep was run,
  and a gap was recorded only after it returned no definition.
- **Rechecks before writing.** I ran a refutation pass for each "undefined" claim: truncation rules, "decision-facing",
  "independent source", envelope types, `VoiEstimate`, η ranges, the brief store and "mixed load".
- **Dependency claims.** Each was checked against the transitive closure of `beads.tsv`.
- **Corrections from that pass.** Two first drafts said BD-199 does not depend on BD-105, and BD-236 not on BD-198.
  Both do (through BD-119 → BD-107 and through BD-229), and findings 2 and 3 were restated as handoff gaps.
- **Scratch helpers.** Each read a file and printed or wrote only into the scratchpad:
  - candidate listing;
  - a section printer;
  - an ADR sampler (seed 20261127);
  - a dependency-reach checker;
  - the binomial and Eq. 5-3 re-derivations.

  They are not in the repository.
