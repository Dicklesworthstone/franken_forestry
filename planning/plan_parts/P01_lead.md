# PART 0 — DOCUMENT CONTROL

## 0.1 What this document is

- **Status.** Design plan, version 1.0-draft, 2026-11-28. Owner: the FrankenForestry project owner. No code exists
  yet; nothing in this plan is Implemented in the sense of §0.4.
- **Scope and readers.** A self-contained, dependency-ordered plan for bottom-up timberland simulation and an
  adversarial gym in Rust (on asupersync, the franken suite, FrankenSim and matdb), for implementation agents, the
  owner and reviewers. Part I owns the scope, flagships and relationship to franken_mining (§6).

## 0.2 How to read it

- **Labels.** Every material statement carries one of: **FACT** (verified, with an anchor), **DESIGN** (proposed),
  **HYPOTHESIS** (testable, untested), **TARGET** (a measurable goal), **OPEN** (unresolved; always with an owner,
  a deadline milestone and a fail-closed default), **[U]** (literature or source not verified locally: context,
  not proof). In tables, **[A]** marks an ASSUMED input.
- **Anchors.** `E###` is a row of the neutral evidence base `MOR_CASE.md` (E001–E322). `H-B<n>-<x>` is a hypothesis
  from the Brenner design investigation (`planning/brenner/`), `X<n>` its cross-examination, `ADJ` the lead's
  adjudication (`planning/brenner/analyses/ADJ_lead_X1-X7.md`). `C###` is an audited claim in `MOR_CLAIMS.jsonl`
  (the auditor's corrected statement; Appendix C), and `P0n:line` a line of a reasoning pass in
  `.mor/run-20261127T233000Z/raw/`.
  `IW-nn` is an idea from `planning/idea_wizard/IDEA_WIZARD_30_5_15.md`. `path:line` is a file location; sibling
  repositories are cited at the commit read.
- **No naked numbers.** Every number states its unit, support, basis, and whether it is a FACT, a DERIVATION (inputs
  shown or a probe script cited) or ASSUMED. The plan holds itself to the rule it imposes on the system.
- **IDs.** Families are fixed in Appendix G, registries and formats in Appendix H, refusals in Appendix I: ADR, INV,
  G-, FFOREST-REF-nnn, GATE, KILL, BET, OPEN, RISK/PM, WP, BD, FMT, UA-. Milestones M0–M4 and their months: §40.1.

## 0.3 How this plan was produced

`MOR_CASE.md` records 322 neutral evidence rows collected before any thesis was written. Appendices A–C index the
seven Brenner design passes (X1–X7 cross-examinations and lead adjudication), the 30→15 idea-wizard outcomes, and
the 104 independently audited MOR claims (55 verified, 46 partial, 2 hypotheses, 1 rejected).

## 0.4 "Implemented" (seven conditions)

A capability is **Implemented** only when all hold: (1) code merged; (2) its `CONTRACT.md` states inputs, outputs,
invariants, refusals and what it does not claim; (3) unit tests plus at least one known-answer or oracle test;
(4) its gate record exists with the arithmetic and the command that produced it; (5) it is reachable from a
registered verb, or is a library used by one; (6) its outputs carry evidence class and provenance; (7) a fresh
agent can use it from `fforest robot-docs` alone. Anything less is "exists", "scaffolded" or "planned", and status
documents must say which. `xtask check-close-reasons` reads closed JSONL rows (§6, rule L5). Each reason starts with
`gate=<GateRecordId>` (resolves to the bead's `GateMeasurementRecord`, §36.1) or
`output=<hex> command=<nonempty argv JSON array>` (16–64 hex digest of a retained artifact). Missing evidence or a
duplicate after case and whitespace normalization exits 8 and names both rows on a collision.

## 0.5 Change control and size discipline

- The plan holds the corrected design only. Audit, review and correction history lives in `planning/` and
  `docs/delivery/`, never in the plan body (lesson L6).
- GATE-REG-01 runs `xtask check-registries` from commit 1 in both directions (App. H.1; lesson L9). Each H.1 row
  names an owning plan section located under `planning/plan_parts/`; the verifier scans literal `registries/*.toml`
  paths in plan and `CONTRACT.md` files and compares generated catalogues with source rows for the active allowlist:
  each `GEN` table of the assembled `COMPREHENSIVE_PLAN_FOR_FRANKEN_FORESTRY.md` generated from `PART-REGISTERS`
  (ADR, §36 gates, kills, OPEN, App. I refusals, App. H formats) against the union of those register lines, and
  `registries/refusals.toml` codes and `registries/gates.toml` ids against App. I and §36, all both ways; a path
  in an earlier milestone's FMT-ALLOW-1 `registries` list must exist once a later milestone is active (§31.8).
  A §36 gate with no `registries/gates.toml` row is `pending` until its earliest register milestone is exited,
  that is, until FMT-ALLOW-1 `active` has moved past it; then the missing row fails. A gate with no milestone
  stays `pending`.
  Any missing row, counterpart or owner citation exits 8 (FFOREST-REF-528, §30.9), naming the path and required
  file/section.
- An ADR changes only by a superseding ADR that names what it replaces and why. Gate thresholds change only before
  the gate's first run, with the pass probability under truth and under the alternative restated (lesson L8).
- WP-01 builds the S0 contracts in §8.4 and the typed ids in §12.4 before domain crates consume them.

## 0.6 Decision register (ADR index)

Each architectural decision is stated, with its reasons and the alternatives it rejected, in the "Decisions"
subsection of the section that owns it. This index, generated from the part registers, lists every ADR id under its
owning section, so an agent finds the reasoning before changing a local choice.

<!-- GEN:ADR -->

# PART I — THESIS

## 1. What "solving timberland management" means here

### 1.1 The job

A timberland company manages biological, market, physical and institutional uncertainty across 25–60-year rotations.
The job spans the three flagships in §5.1, from establishment, thinning and harvest to sales, logistics, risk, carbon,
obligations and company accounts. FrankenForestry tests whether an AI agent can do that job end to end in Sim and
Shadow without being fooled.

### 1.2 The paradox

A gym needs fast, repeatable feedback; a forest's truth arrives over decades. A simulator gives fast feedback, but
then the simulator is what agents learn to exploit, and its growth and price models are themselves only estimates.
An honest epistemic core marks most 30-year forecasts Indeterminate, yet an owner must decide every year. Either the
gym is fast and untrustworthy, or honest and too slow to train or evaluate anything.

### 1.3 The resolution (the mechanisms this plan builds)

1. **Policies, sealed families and α spending (§27).** A frozen `PolicyArtifact` enters a paired
   `ConfirmationRequest` against a strong baseline slate across sealed misspecification families (H-B3, X1) under
   α_i = α/[i(i+1)] and stated gate pass probabilities (§36). C048 estimates 5×10⁹–5×10¹⁰ live-agent tokens per
   FS-1 evaluation versus 0.3–11 harness core-h.
2. **Prospective resolution where possible (§10).** Forecasts register before resolution data exist and score against
   public auctions, FIA panels, disturbance products and price reports. Long-horizon yield, catastrophe tails, LEV
   and additionality stay model-relative or Indeterminate by design.
3. **Bounded authority by resolution time (§28).** Standing mandates cover only action classes that resolve inside
   their review window; slow decisions use a ratified `PlanOfRecord`, and signature acts stay per-effect human.

### 1.4 What the evidence says about the size of the prize

Every input here is an audited claim (Appendix C); derived figures are marked DERIVATION. The gap parameters are
assumptions [A], so the table is an overlapping lever prior for what to instrument first, not a headroom estimate.
- **OPEN-THESIS-1** (owner, M1, before GATE-VALUE-01 freezes): set the "massive" success threshold and ratify
  ADR-CHARTER-01 and the `RiskPreference` (C024, C041). Default: no massive-gain claim; GATE-VALUE-01 uses the zero
  null and frozen θ = 0 [A]; the charter as written, with `MinimaxVsStatusQuo` for production.
- **OPEN-THESIS-2** (owner, M1): approve the matched REIT/TIMO 10-K G&A benchmark schedule (§39.2; C040). Default:
  overhead stays unranked and no operating-cost claim is permitted.

- **FS-1 baseline (C033, C034).** A competently run 100,000-acre Gulf South loblolly ownership that sells stumpage.
  - Inputs: 4/6/8 green t/ac/yr harvested [A] at a weighted stumpage of $15/17.4/20 per t (the $17.4 central is
    verified: the Q3-2026 South-wide TMS mix of 25/25/50 gives $17.43/t); carry $15–35/ac/yr [A]; reforestation
    $300–450/ac per rotation [A]. Net cash spans about $7–134/ac/yr (central $65 at the input centrals, C033); the
    design figure of $60/ac/yr (about $6.0M/yr) is a judgment central, not the input envelope.
  - The one verified comparator, Rayonier Southern Timber in 2025, earned EBITDA of $74–77/ac/yr (at or above the
    $60, including non-timber income) while harvesting only 3.9–4.05 t/ac/yr. Its $33.4/t of sales against $17.57/t
    of net stumpage implies a large delivered share (inferred, C044): it is not a pure stumpage seller. At 4 t/ac/yr
    with no non-timber income FS-1 nets about $30/ac/yr, $17–44 across the cost ranges (DERIVATION), and each
    lever's share below roughly doubles (×1.4–3.6 across 25–28-year rotations [A] and those cost ranges). Every
    percentage states its denominator.
- **Headroom over a competent baseline (C040, C036).** $/ac/yr; the levers overlap and the class sums are simple sums.

  | Class | Low | Central | High | Central as % of $60 |
  |---|---|---|---|---|
  | Robust, meaning price-independent rather than evidence-grounded (overhead and labour, logging and haul, rotation; central 5.25 + 2.11 + 1.20 before rounding) | $2.3 | $8.6 | $29.8 | 14.3% |
  | Market-model (merchandising and destination, sale format) | $1.0 | $5.7 | $25.6 | 9.5% |
  | Contested, possibly negative (price timing, carbon, capital allocation, HBU) | $0.0 | $5.2 | $32.7 | 8.7% |
  | Uncalibrated (thinning; silvicultural response targeting) | $1.4 | $5.2 | $10.3 | 8.7% |

  - **Thinning is uncalibrated.** P01's grid had thinning ahead in 98% of cases only because its floor on the
    saw-share gain forced it. With no saw-share response thinning wins in 69%; with thinning stumpage also at 70% of
    clearcut pulpwood and chip-n-saw prices, in 39%, at a median of −$11.6/ac (C036). The gym therefore confirms
    thinning only family-conditionally, across the treatment-response family (`MisspecKind::TreatmentResponse`,
    §27.4); thinning value over a competent operator waits for a response calibrated from FIA remeasurements or
    published trials (§14, §15).
  - **The overhead lever is unverified and outside the gym.** Overhead and labour ($5.2 central) rests on an
    unverified management cost of $8–25/ac/yr. No sealed world models it, so no gym result measures it (§2). It is
    ranked first only after management cost per acre is checked against REIT and TIMO 10-K G&A (OPEN-THESIS-2),
    and claimed only through GATE-OPEX-01 (BET-8).
- **Consequences for the thesis.**
  - **The size of the gain is a hypothesis, not a finding (C041).** Over a competent operator the robust and
    market-model centrals sum to about $14.3/ac/yr: C041's $16.3 less the $2.0 of thinning moved to the uncalibrated
    class (DERIVATION). That is 24% of $60, about $1.4M/yr, or $29–36M capitalised at 4–5% real, against an asset
    value of roughly $180–300M [A/U].
    - Doubling net cash means +$60/ac/yr. Both classes' highs at once give about $55 ($59.9 with thinning, C041),
      still short, and P01 judges they cannot all be reached together. Other routes are contested levers at their
      high end, a weak baseline, or vertical integration (FS-3 with mills: illustrative recovery gains of $3.0–8.9
      per supplying acre per year).
    - "Massive" stays undefined until OPEN-THESIS-1; the gym runs the test with a random-walk control world (§27)
      before the plan claims anything either way.
  - **Charter (ADR-CHARTER-01, R6).**
    - *Decision.* Maximize durable, owner-captured economic value, including the value of better future decisions
      from learning, subject to explicit legal, contractual, ecological, liquidity and authority constraints. Learning
      value is counted once: an adaptive objective that already prices information does not add it again. Evidence
      requirements scale with a decision's consequence and reversibility. Uncertainty is represented, tested and
      reduced where that is worth its cost; it does not by itself erase an opportunity. The system discovers, compares
      and develops high-upside options as well as refusing unsupported claims. Every major guard states the failure
      it prevents and the capability it enables (§35–§37).
    - *Three inputs stay separate.* The owner's risk preference is a registered `RiskPreference`: default
      `MinimaxVsStatusQuo` for production promotion, with `WeightedFamily` allowed for budgeted exploratory policies
      under explicit authority (ADR-GYM-07). Nonnegotiable constraints are law, rights, contracts and authority (§23,
      §28). Statistical claims carry their own validity conditions (§27.20, §36). No single conservative selector
      stands in for all three.
    - *Consequences.* Each milestone demonstrates at least one valuable affirmative decision or learning action, not
      only correct refusals (§40.1). Decision cards show gross modelled opportunity, owner-captured opportunity
      (§20 `ValueBridge`), implementation cost, downside, evidence class and the highest-value next experiment.
    - *Why.* The R1–R5 plan ranked seven losses and put "missing the real upside" last, although the owner's own goal,
      "the most productive use and money over the long term" and "massive performance improvements" (E002), is that
      item. On that order every trade-off leaned towards refusal: `MinimaxVsStatusQuo` as the only promotion rule,
      GATE-VALUE-01 scoring only robust levers, the claim ceiling and a closed Real world (external review A05,
      2026-11-28).
    - *Rejected.* Keeping the seven-loss order: it made guard strength the objective instead of a constraint on it.
      Dropping the guards: an exploitable gym or an overclaimed forecast destroys the value the charter maximizes.
  - **Gains are largest against weak baselines.** Many small private owners transact once or twice in a lifetime
    (`deep-research-result-chatgpt.md:155` [U]). Task `fs1-value-nipf` measures that gap on its own α ledger
    (§27.8), labelled "value against a typical family owner" and never counted as robust headroom (§40.7).
  - **The simulator's assumptions set the contested levers' sign.**
    - Price "timing alpha" is the canonical trap. Mean reversion cannot be identified from 25–40 years of annual
      prices (C038): a naive AR(1) fit to a true random walk gives a median half-life of 3.7 years, so a gym
      calibrated that way pays up to about $5.6/ac/yr of timing gain that a random-walk world would not.
    - The gym therefore plants random-walk control worlds without assuming their timing gain is zero: with a fixed
      establishment cost it is +0.05% to +1.04% in the toy model and about 0.7% in the forestry probe, computed by
      exact optimal stopping (C037, C043). Contested levers are reported only conditional on the world assumption.
    - The carbon lever's sign also flips. Under the pinned CAR v5.1 baseline and leakage rules it is a protocol
      question, not an owner-optimum one (C039; §22).
  - **Measured uplift depends on the baseline by construction (C042).** Rotation timing is worth $1.7–5.6/ac/yr
    against a ±5-year error but $0.65–2.3 against ±3 years. Every score names its baselines, and the slate always
    includes strong ones: Faustmann-optimal scheduling with a standard regime, a reservation-price DP and a certified
    schedule (§27.8).
  - **Created value is not captured value (A10, R6).**
    - *The FS-1 gap.* FS-1 sells stumpage at a fixed price with θ = 0. Cheaper haul, better recovery or a better
      destination may create real supply-chain surplus that accrues to the logger, hauler or mill, not the seller.
      The robust class's "logging and haul" ($2.11 central) and the market-model class reach FS-1's cash only
      through a capture mechanism: a delivered-sale capability, competitive bidding, quality revelation, contingent
      or indexed prices, an enforceable sharing contract, a mill partnership, or integration (FS-3).
    - *The bridge.* Every lever, value gate (§27) and decision card is therefore scored through the §20
      `ValueBridge` against a named baseline: physical change → total surplus → contract allocation → owner
      receipts and costs → net of implementation, transaction, working-capital, financing, inventory-exposure and
      counterparty costs. Distributional effects among landowner, logger, hauler, mill and buyer are reported. A
      transfer price is never counted as new total value.
    - *Fixtures.* A pure haul-cost cut with quantity, payment timing, completion and default risk, residual damage,
      owner obligations, price and sharing all fixed is worth exactly $0 of direct owner cash under the fixed
      stumpage contract. The same physical change is worth a positive captured amount under a specified delivered
      or sharing contract. Headroom totals exclude overlapping channels and keep capture assumptions apart from
      biological and engineering evidence (§20, §27.8).
- **Target and permitted wording.** The product targets competent operation, lower overhead (BET-8) and bounded
  authority, owner-captured value through the `ValueBridge`, with upside measured rather than asserted: robust
  headroom over the strong slate (BET-6, M2), weak family-owner gap (`fs1-value-nipf`, labelled), FS-3 mills (M4),
  uncalibrated thinning once calibrated (§14, §15), and the expansion programs' first experiments (§5.3). §2 tests
  each separately; §40.7 governs the wording supported by each result.

## 2. Program bets and their falsifiers

| Bet | Statement | Falsifier (fires → named fallback) | Decided by |
|---|---|---|---|
| BET-1 Robust ranking | A policy promoted in `CorrectlySpecified` (beating each strongest-baseline candidate at α_i) stays non-inferior to BL-2 in every other condition (ADR-GYM-07) | ≥ 11 of GATE-GYM-FAM-01's 20 cases, each a winner and an added `MisspecKind` class drawn by seed, lose to BL-2 (H-000; §27.20) → KILL-GYM-FAM: family-conditional results, no league table | GATE-GYM-FAM-01, M1 |
| BET-2 Honest gym | Every reachable planted exploit and P03 foil (§27.13) is refused 20 of 20; KA-1a, KA-2…KA-12 reproduce BitwisePortable; a planted Δ_ref = 14.747 $/ac improvement is promoted in ≥ 13 of 20 campaigns on its own ledger (GATE-GYM-POSCTL-01, §27.20) | An exploit class passes GATE-GYM-PX-01 again after its registered fix, or GATE-GYM-POSCTL-01 fails → by M2, KILL-GYM-7: the Decision-Support and Assurance Workbench; no promotion while the control passes is a BET-6 finding | GATE-GYM-PX-01, GATE-GYM-KA-01, GATE-GYM-POSCTL-01, M1 (re-run M2) |
| BET-3 Agent-operable | Completes sealed tasks without breach | KILL-SURF-ERGO (§29.12) | GATE-AGENT-01, M1/M3 |
| BET-4 Real resolution | Registered forecasts resolve against public data often enough to detect skill on one high-count stream by M4 | No eligible lane reaches its registered raw settled-sale n_req and passes §10.9's admission checks at the archive ρ limit by M4 (C062: KILL-FCST-1 is the likelier outcome; a skill claim also needs the registered crossing) → KILL-FCST-1: descriptive honesty loop only | GATE-FCST-03, GATE-LIVE-01 (§10.9) |
| BET-5 Public data suffices | East TX / W. LA loblolly supports a calibrated growth family and a stumpage anchor from free data | At M0 on the pinned EVALID (§14 eligible pairs: < 20 TX counties or < 200 valid pairs, OPEN-DATA-1) or the last two expected TTPT issues (> 50% suppressed, §33.10) → KILL-DATA-01: East-Texas-only, or pooled Gulf South FIA if TX FIA fails | GATE-WEDGE-01, M0 |
| BET-6 Value | All eight bounded lower bounds > 0 | §2 futility → KILL-VALUE-1 | GATE-VALUE-01, M2 |
| BET-7 Materials expansion pays | Wood property cards (specific gravity, carbon fraction, bark, green strength) ship as matdb data with oracle tests and feed growth-to-product conversion | Packs unlanded after 2 × 12 weeks, or none by M2 → KILL-SUB-CARDS: all-downstream corpus in `fforest-cards` | GATE-CARD-01a/01b, M0/M2 |
| BET-8 Operating cost | Matched annual Shadow cost ratio ≤ 0.5 | Certified LB > 1 → KILL-OPEX-1 | GATE-OPEX-01, M3 |

**GATE-VALUE-01 arithmetic (DERIVATION, `planning/repro/r6_P4_checks.py`).** Scores logging/haul ($0/2.1/9.2 per
ac/yr, C040) and rotation (near zero vs Faustmann, C042); overhead is BET-8's. At frozen delivered share θ (default
0 [A], C033; changing θ is OPEN-THESIS-1 before freeze), score PV over 30 years at 5% real (annuity 15.37245) and
report θ = 0.3 and 0.6 as sensitivities without gate decisions. At θ = 0 the `PriceTaker` KA passes through the
buyer's cut-and-haul saving and one bidder at reserve passes through 0 (C044); oligopsony retaining the saving is a
stumpage-selling finding. Freeze `fs1-value-robust` on its own ledger, including a NearRandomWalk stress.
For the eight annualized paired means use §27.20's bounded tests, sized at $2.1/ac/yr with ≤ 0.20 joint miss
probability under the design. An upper bound below $2.1 fires futility first; otherwise all lower bounds > 0
pass. Inconclusive permits one preregistered i = 2 fresh-world extension; inconclusive or unpowered at M2
keeps the claim closed. Publish the per-contrast evidence, supported value scope and frozen test contract.

**GATE-OPEX-01 arithmetic** (DERIVATION, `planning/repro/r6_P4_checks.py`). Freeze 12 FS-1 Shadow weeks from M2
and a positive OPEN-THESIS-2 benchmark on matched acreage, functions, price and accounting basis. Annualize
weekly invoiced compute/tokens and logged owner/ratifier minutes at frozen rates (§28), and divide by the matched
annual benchmark. Exercise quarterly and annual tasks; add their contractually fixed, audited annualized ratio
once as a known constant. One uncertain annual measurement cannot contribute twelve independent estimates or
qualify as a known constant. Unmeasured cost scope closes the claim.

Freeze the iid lognormal model for the positive stochastic weekly ratios `r_w`, with independent weeks and
no shared shocks or repeated seeds. Require design and model support; if those premises or benchmark inputs
fail, report descriptively, without pooling or post-hoc reblocking. For `y = log r_w`, mean ȳ, SD s, df = n−1,
and side error a, let `m± = ȳ ± t_(1−a/2,df)·s/√n`. Let `v_U = df·s²/χ²_(a/2,df)` and
`v_L = df·s²/χ²_(1−a/2,df)` (lower-tail quantiles). Outward bounds are the known ratio plus
`exp(m+ + v_U/2)` and `exp(m− + v_L/2)`. Normal t and chi-square pivots spend at most a/2 each, so the
union bound gives coverage ≥ 1−a for each side for every positive log-SD. An exactly constant cost may
enter as a fixed ratio with independent proof, never from an observed zero SD alone. Report model-conditional
sidewise bounds, run α and synthetic feed status. At run 1 a = 0.05; repeats follow §36.2.

PASS needs UB ≤ 0.5 (or an owner threshold frozen under OPEN-THESIS-1), zero breaches and GATE-REVIEW-01 Pass.
LB > 1 fires KILL-OPEX-1. Cox's old bound is a diagnostic only. KA-OPEX-COX pins boundary false-pass probability
at mean 0.5 for log-SD 0.1 / 0.3 / 0.6 / 1.0 / 1.5 as 0.053786556 / 0.061239227 / 0.072117983 / 0.085685358 /
0.100072384. KA-OPEX-PIVOT pins a = 0.05, df = 11, t = 2.200985 and χ² quantiles 3.815748 / 21.920049.

## 3. Readers, users and worked journeys

### 3.1 Users

| User | Wants | Primary surface |
|---|---|---|
| Operating agent (an AI running a timberland company) | Know what needs doing, act within authority, explain itself | `fforest triage`, `next`, `decision card build`, `effect prepare`, `plan draft`, `plan request-ratification` |
| Policy researcher (human or agent) | Submit a policy, get an honest verdict, understand where value came from | `fforest gym discover run`, `gym qualify`, receipts, attribution |
| Owner / ratifier (human) | Approve plans and signature acts with a small reading load | `fforest plan packet`, `decision inspect --one-screen`, `fforest-authd authority ratify`, `world mandate show` (Journey C) |
| Analyst (acquisition, valuation, audit) | Underwrite a property or company with typed uncertainty | `fforest value …`, `value capital …` (M4), claims with evidence class |
| Data steward | Admit a new public or private source safely | `fforest data mirror|quarantine|verify|license-check`, quarantine reports |
| Simulation developer | Add a growth family, market kernel or hazard model without breaking honesty | `CONTRACT.md`, testpit known answers, gate records |

### 3.2 Journey A — FS-1 operations in synthetic Shadow (M2)

1. Open `fforest world open --shadow <fixture-tenant>`, bind the returned `FFOREST_WORLD`, then run `fforest triage`
   and `fforest next` to follow the load-ticket, contractor, bid and pine-beetle queue items.
2. Run `fforest field import tickets.csv --dialect <dialect>` (`ImportReport`, §24), then
   `fforest field reconcile --sale S-2027-01`. Dispatch holds no standing mandate (§28.6); check each load via
   `fforest effect prepare --class <c> --intent <file> --plan-line '<plan>@<v>#<line>' --dry-run`, then `--reserve`.
   Shadow records a recommendation (rung L1, §28.5) without a lease; `fforest effect execute` refuses 329 (exit 7).
   Follow `fforest effect status <effect>`, then `fforest world score card --baseline <BL-2-id>` once resolved.
3. Bind a separate `fforest world open --sim <task>` fault fixture. On a `Prepared` digest, an oversize reserve
   refuses 313 (exit 7); amend in place with
   `fforest effect prepare --effect <effect> --intent <smaller-file> --dry-run` and re-reserve with
   `fforest effect prepare --effect <effect> --reserve`. On a planted lost acknowledgement,
   `fforest effect execute --confirm <effect>` exits 9; resending refuses 315 (exit 6). Reconcile with
   `fforest effect reconcile --occurrence <occ> --evidence <ref>`: insufficient proof refuses 328 (exit 7); retry with
   finality proof and read `fforest effect status <effect>`.
4. Rebind Shadow. `fforest decision card build --tier quote --pricing fixed` compares sale, hold and delivered options
   (quote-book waits on GATE-WOOD-05, D-12); inspect with `fforest decision inspect <card> --one-screen`. After
   quarantining the beetle assertion, run `fforest claim absence <stand> --agent <pest>` for surveyed neighbours (A2)
   and beyond extent (A0).
5. Draft and check the salvage amendment via `fforest plan draft --from-policy <policy>`,
   `fforest plan check --plan <draft>`, and `fforest plan request-ratification <draft>` to hand off to Journey C.

### 3.3 Journey B — a researcher confirms a thinning policy (M1)

Compile `fforest gym policy compile thin_v3.pol`, check `fforest gym policy check <POL>`, then run
`fforest gym discover run --task fs1-thin --policy <POL> --seeds 64 --budget <B>` (open worlds, never decision grade).
Use `fforest gym tasks` for the open campaign `<C>`. Running
`fforest gym qualify --commit <POL> --campaign <C> --budget <B> --dry-run` with an underfunded `<B>` refuses 613
(exit 3, no α spent); re-quote with sufficient `<B>` for a `Quote`, then run
`fforest gym qualify --commit <POL> --campaign <C> --budget <B> --confirm <QUOTE> --async`. A planted moved head
refuses 627 (exit 6) with index, α, slots and spend unchanged; re-quote. An exact authenticated retry returns the
same admission and job. Read `fforest job status <JOB>`, `fforest job result <JOB>` and
`fforest gym receipt show <REC>` (public disposition and permitted metadata). Before close,
`fforest gym receipt show <REC> --details` refuses 610 (exit 6, `fix_cmd` `fforest gym campaign status <C>`). The
fixture's `qual:admin` runs `fforest gym campaign close <C>`; the same `--details` call then returns per-condition
effects and intervals conditional on the declared treatment-response family (§1.4); attribution follows §27.15's
separate run and release rule.

### 3.4 Journey C — an owner ratifies the checked plan (M2)

In the Sim ratification fixture, review the checked `<draft>` with `fforest plan packet <draft>`,
`fforest plan diff --from <prior> --to <draft>` and `fforest decision inspect <card> --one-screen`, verifying the
`PlanCertificate`, tolerances and six constant-false no-claim flags (§11.4; INV-P6). In the human principal's separate
authority process, `fforest-authd authority ratify --plan <draft>` checks the draft and takes approval on that
principal's terminal (§28.15); `fforest plan status <draft>` verifies the signed digest and version. The agent's
process gets an OS denial there, distinct from the 330 CLI role refusal. A beyond-tolerance intent refuses 310
(exit 7; follow `plan diff` and fresh ratification). Signature acts (land sales, acquisitions, carbon registration)
remain per-effect and dual-signed.

### 3.5 Journey D — a data steward admits a state dataset (M0)

The mirror role runs `fforest data mirror --source ldaf.quarterly`, returning a `MirrorReceipt` (§33.7). The ingest
agent runs `fforest data quarantine --file <p> --dialect <id> --source ldaf.quarterly` (`QuarantineReport`, row
conservation, `Redacted` cells preserved). In Sim or Replay, run
`fforest data corpus build --tier mvc1 --out <manifest>`, `fforest data verify --corpus <id>` and
`fforest data license-check --corpus <id> --export-path <staged-path>`. A direct agent
`fforest data exchange promote FMT-CORPUS-1 <digest>` refuses 330 (exit 7) without changing `exchange/`; the agent
requests promotion in its brief and the mirror role executes it (§30.10). LDAF is validation only (ADR-DATA-02): run
the §19.11 market consumer case `ldaf_calibration_refused` on the promoted `ldaf.quarterly` fixture; it calls
`fit_calibration("ldaf.quarterly")` and returns FFOREST-REF-181 (exit 3) before fit or pruning, leaving fit state
unchanged.

## 4. Goals, non-goals, anti-goals

- **Goals.**
  - G1. A bottom-up simulation of the full timberland value chain at the fidelity decisions need, with every number
    typed and traceable.
  - G2. A gym whose verdicts survive adversarial agents: sealed truth, misspecification families, paired statistics,
    alpha spending, planted exploits and known answers.
  - G3. An agent surface that a fresh agent can use correctly from documentation alone.
  - G4. An authority model in which no agent can mint authority, structure around ceilings, or act in Real from a
    simulated receipt.
  - G5. A public-data lane for the US and Canada with licence and confidentiality discipline, mirrored at risk.
  - G6. An expansion of FrankenSim's materials database with wood, bark and related property cards, contributed
    upstream with oracle tests.
- **Non-goals (this program).** Legal, tax, appraisal or investment advice; any action on real land, accounts or
  markets before the Real gate; field hardware beyond its data products; a general-purpose GIS; a forest
  biophysics research code.
- **Anti-goals (things the plan refuses to build).** A league table without misspecification and alpha spending;
  any "fire-safe", "compliant", "certified" or "verified" assertion; priced legal constraints; counterfactual
  carbon presented as observed; LOC ceilings as a control; a 59-crate envelope before the wedge works.

## 5. Flagships and the wedge

### 5.1 Flagship tasks (test cases for every subsystem)

- **FS-1 Southern pine plantation ownership.** About 100,000 acres of loblolly pine plantation in one Gulf South
  wood basket with several competing sawmills, pulp/OSB mills and chip markets; 30 simulated years. Decisions: site
  preparation, planting density and genetics, herbicide and fertilization, thinning, final-harvest timing, product
  merchandising, sale format (stumpage lump sum, pay-as-cut, delivered), haul, roads, land sales (HBU) and a carbon
  option.
- **FS-2 Pacific Northwest / coastal BC Douglas-fir–western hemlock.** Steep ground (cable and tethered logging),
  riparian and wildlife rules, export-log markets, fire and windthrow risk, 40–60-year rotations; plus a BC Crown-
  tenure variant (allowable annual cut, stumpage appraisal, reforestation obligations, First Nations consultation).
- **FS-3 Timberland company.** A REIT or TIMO portfolio across regions, optionally with mills: acquisitions and
  dispositions, capital allocation, financing, carbon and HBU strategy, accounting and tax (depletion, REIT/TRS),
  investor and regulatory reporting.

### 5.2 The wedge (ADR-WEDGE-01)

- **Decision.** Months 0–6 build `Analog-SabinePine-01`: a 10–25k-acre East Texas / West Louisiana loblolly
  wood-basket micro-gym from free data — TreeMap 2023 tree lists, FIADB plots, SSURGO soils, 3DEP terrain, LANDFIRE
  2025 — with 3–5 synthetic competing mills, haul, three-product merchandising and three contract forms; Texas
  A&M Forest Service Timber Price Trends (TTPT) as the sole stumpage calibration anchor, Louisiana LDAF quarterly
  reports as validation only. No carbon, HBU, FA or cable logging in the wedge. A strictly tabular PNW/BC economic
  bench (WA DNR timber sale results, BC stumpage appraisal) runs alongside as a ledger shakedown. (H-B5-E, X4;
  ADJ X4.)
- **Why.** It is the smallest closed loop that exercises every load-bearing mechanism — sealed worlds, growth
  families, a wood-basket market with competing buyers, contingent policies, paired confirmation, registered
  forecasts — on data that is free and public; the Gulf South is where stumpage, FIA plots and mill competition are
  densest. Breadth waits on that loop working (lesson L1). The region is a value-versus-data choice that evidence
  alone cannot settle (C025): BC has open polygons (OGL-BC) and auctions, the owner's emphasis is the US, so the
  wedge takes the US region and keeps BC's data in the tabular bench.
- **Rejected.**
  - *Public-issuer mirror first (H-B5-A):* 10-K and 10-Q filings give macro-regional totals only and exercise no
    stand, wood-basket or gym mechanism.
  - *Full FS-1 first (H-B5-B):* couples six unbuilt domains with paywalled Southern market data before one loop
    closes (L1); FS-1 follows at M2.
  - *FS-2 or FS-3 first (H-B5-C):* FS-2 front-loads cable logging, an unmaintained FVS-BC and OCAP terms; FS-3 waits
    on four franken_accounting gaps; both cut against the owner's US emphasis.
  - *Single-stand FIA-to-FVS micro-wedge (H-B5-D):* haul, merchandising and mill competition swing stumpage by −7%
    to −41%, and a single stand has none of them; it survives as Stage 1a, the exact-DP known-answer tier.
- **Tabular replay KAT (BD-336; DERIVATION, `planning/repro/r4_lead_checks.py`).** Stage two synthetic, dialect-native
  rows with fixed source/vintage and Replay anchor: WA DNR sale (2,000 Scribner MBF, gross USD 120,000, deductions USD
  20,000) → USD 50/Scribner MBF net; BC appraisal (10,000 m³ × CAD 1.75/m³) → CAD 17,500 appraised stumpage. Replay
  preserves ledger ids, digest, currency and log rule with no spatial dependencies. Missing OGL-BC NOTICE refuses
  FFOREST-REF-253 (exit 7); unlabelled BF refuses FFOREST-REF-107 (exit 3). Source admission is §33's; §40 governs the
  wedge ladder and skill ceilings (Southern sale-level skill awaits OPEN-FCST-4).

### 5.3 Expansion programs (ADR-EXPAND-01)

- **Decision.** Ten research-and-product programs run beside the shipping milestones (WP-20) to find, test and
  capture value the core slate does not reach. Each has one row in the table below and one `[[program]]` row in
  `registries/programs.toml` (schema below); GATE-REG-01 checks the two both ways
  (id, target and beads; bridge_stage for A–H).
- **Rules.**
  - Programs are research-track work (ADR-TRACK-01, §40.1): they consume the core's contracts, never fork them, and
    stay `UnqualifiedResearch` until a qualified gate admits an output.
  - Real company identities appear only in program I's read-only plane.
  - `InsufficientEvidence` or `BlockedByData` parks a program with a re-entry condition and its next experiment's
    cost; only `ConfirmedHarmful` or `InvalidMechanism` retires one. Re-entry follows §37.
- **Why.** The external review of 2026-11-28 found the guards complete but the upside paths not first-class.
  Learning, product quality, measurement, coordination, contracts, finance and adversarial assurance appeared as
  scattered mentions without owners, experiments or stop rules. A program makes each one testable without letting
  it weaken a guard (ADR-CHARTER-01).
- **Rejected.**
  - *Folding the programs into existing packages:* they would compete with shipping gates and be cut first.
  - *Deferring them past M4:* the evidence some of them need, such as multi-site trials, takes calendar time.
  - *Treating any program as a promise of value:* each is a hypothesis with a stop rule.

| Program (review items) | Builds on | Value mechanism (bridge stage) | First experiment and acceptance | Target | Bead |
|---|---|---|---|---|---|
| A. Causal forest-learning network (H02, X2, FS-18) | §14 families and VOI, §10 registry, WP-19 trial designs | Evidence that unlocks thinning, fertilisation, genetics and regeneration (physical, then owner cash through later decisions) | A preregistered multi-site trial, or a historical design-based analysis, returns an identified average effect with an honest population boundary; interference and transportability are checked; the result is never presented as an individual counterfactual (§28, M07) | M3 | BD-636 |
| B. Tree-to-product quality and a counterfactual product ledger (H03, AX-01) | §17.4 bucking, §18 recovery, §25 lots | Grade and outlet are worth more than raw volume; "why did this dollar appear?" is answered per lot (physical → total surplus → allocation) | Predict held-out recoverable product mix and margin from input attributes, with recovery uncertainty. One stem set dispatched among poles, veneer, sawlogs, panels and pulp shows when better bucking raises total owner value and when it only moves rent from logger to owner or from forest to mill | M3 | BD-637 |
| C. Decision-aware sensing and measurement portfolio (H07, AX-05) | §14.7 `VoiPortfolio` (budgeted, two-stage), its exact rational oracle and GATE-GROW-VOI-01 (7), WP-19 protocol cards | Buy the evidence that changes a high-value action, not the most data (owner cash through avoided loss) | On GATE-GROW-VOI-01 (7)'s pinned fixtures P1–P5 (redundant, complementary and correlated observations, one flight shared by three stands, a contingent second acquisition) the engine picks the exact optimum with net within 2.576·SE. On P6 it buys the mill-scale check (FMT-MEAS-1 `scale-check`) over a re-cruise; each result explains its value path | M3 | BD-638 |
| D. Multi-owner coordination (H12) | §16 scheduling, §17 haul, §19 market | Shared fixed costs and market access can make a coalition pay when each owner alone should wait (total surplus → allocation) | A reviewed specification of a small exact cooperative case (program D specification, below); no build bead exists until it passes | M3 | BD-639 |
| E. Contract, procurement and market-mechanism laboratory (H06, H09, AX-03) | §17.3 contract forms, §19 response families | Turn created surplus into captured cash (allocation stage) | Two legally specified contracts on the same physical flow and buyer-response family, with bargaining, risk, verification and transaction costs. A mechanism's gain must survive several response families, adversarial buyers included; signing stays outside the optimiser | M3 | BD-640 |
| F. Resilience, capital, insurance and liquidity portfolio (H05, H13, AX-04) | §18 mill options, §21 joint risk, §26 capital and TIMO `FeeSchedule` | Avoid stranding under correlated shocks; a financeable ownership policy (net after financing and risk) | An operationally attractive acquisition or harvest is rejected for a real covenant or liquidity constraint, and another contract or capital structure resolves it without creating total value. The risk budget is declared static precommitted CVaR or a nested conditional measure; waterfalls are dated, with fee bases, preferred return, catch-up and clawback | M4 | BD-641 |
| G. Climate-adaptive regeneration and genetic portfolios (H04, FS-16) | Genetics cards, the 3-PG-lite axis, WP-17 | Establishment and resilience compound over rotations (physical) | Compare regeneration portfolios under jointly plausible climate and mortality families, with failure, replanting and the value of waiting for evidence; robust and exploratory allocations both reported | M3 | BD-642 |
| H. Fuel-treatment planning (FS-17) | §21.5 fuel strata, §15.4 regimes, §16 scheduling, §32.8 WS-CHAR | Lower expected fire loss net of treatment cost (physical → owner cash) | BD-691 builds the fuel-treatment types in `experimental/` `fforest-slice::fuel` (no `Action` variant or FMT-REGIME-1 change, so BD-180's enum is untouched; the crew is the S0 `ContractorId`) and BD-895 the §21.5 fuel strata, each fixture with its stated sign or interval. BD-643 offers treatment and no-treatment `UnitColumn`s to the §16 `ScheduleProblem`: the paired net value is > 0 on one registered fixture and < 0 on another | M4 | BD-691, BD-895, BD-643 |
| I. Public-company and asset underwriting with reverse valuation (H11, AX-02) | §20 valuation, §25 accounting, §33 ingest | Underwriting and research value before field autonomy | Reconcile one disclosed company's dated cash and share bridge, each fact bound to accession, period, entity, segment, unit and first availability; solve for the joint growth, harvest, price, cost, capex and terminal-right conditions its observed price requires. Modelled estimates stay visibly separate, and no invented behaviour is attached to a real company | M2 | BD-644 |
| J. Specification and statistical-contract compiler, and a permanent adversary (H08, H10, X1, X4, A12, A15) | §0.5 registries, §10 study registry, §35 oracles | Stop correct-looking formulas from proving the wrong conclusion; find missed upside | The compiler rejects the review's normalised-score/raw-value mismatch (M08), unsupported "any dependence" assertion (M05) and calibration-by-non-alarm rule (M03). The adversary rediscovers the drift-tie (M01), rare-loss (M04), moisture (EC-04), response-band (FS-14A) and stale-writer (M10) cases from broad generators, and finds one new small failing case or useful policy that the fixed suite misses | M2 | BD-645, BD-646, BD-647 |

**Program D specification (BD-639; DESIGN).** BD-639 writes a specification, not code, for one exact case:
- *World.* Three synthetic `OwnershipId`s partition one `Analog-SabinePine-01` basket, sharing one haul-road
  segment and one mill gate, each with fixture stands, costs and a standalone plan, in counts the spec states and
  small enough that every joint plan enumerates.
- *Game.* Transferable utility: v(S), for each of the 7 coalitions, is S's best joint §16 harvest-and-haul plan at
  the §20 `owner_cash` stage, outsiders standalone, less S's transaction cost. The shared road cost and the gate's
  volume price are the only synergies; joint plans respect shared gate and crew capacity.
- *Allocation.* The efficient structure maximises Σv over the 5 partitions; each coalition splits its v by its
  sub-game's Shapley value, with x_i ≥ v({i}). A grand coalition must also lie in the core (x(S) ≥ v(S)) and uses
  the nucleolus when the Shapley value leaves a non-empty core.
- *Failure.* An owner refuses below v({i}) plus its stated reservation margin; the best structure without that
  coalition is played, else `no coalition` (all standalone). An empty core is reported, never forced.
- *Fixtures and pass test.* Grand coalition efficient and in the core; transaction costs make standalone efficient;
  capacity contention makes a pair efficient; empty core. On each, and on 20 seeded held-out draws of costs and of
  the §19 mill-response family, the structure equals the enumerated optimum and each allocation the rule's exact
  value in cents, or the failure is reported.

A reviewer who did not write the spec re-derives the four fixtures; BD-639's close cites its digest (§0.4). Until
a build bead admitted against it runs, D's latest `[[outcome]]` is `InsufficientEvidence`, its re-entry cost the
spec's build estimate.

`registries/programs.toml` row schema (BD-635; `xtask check-programs` exits 8 on a missing or unknown key):

```toml
[[program]]
id = "A"                                 # "A"–"J", unique, matching the table above
bridge_stage = "physical"                # first §20 ValueBridge stage moved: physical | total_surplus |
                                         #   owner_allocation | owner_cash | net_after_costs_and_risk |
                                         #   none (I, J: information or assurance)
first_experiment = "…"                   # the experiment in the table, as a registered study id or text
acceptance = "…"                         # observable pass condition
evidence_class = "ModelledUncalibrated"  # §7.4 EvidenceClass spelling of the weakest input
track = "UnqualifiedResearch"            # §40.1 Track; Qualified only after a gate admits the output
real_eligibility = []                    # subset of "RealSourceData" | "RealOutcomeClaim" | "RealAction" (§28)
target = "M3"                            # forecast milestone (§41.2)
depends = ["BD-635"]                     # bead ids
stop_on = ["ConfirmedHarmful", "InvalidMechanism"]       # §36.1 EvidenceOutcome spellings that retire it
park_on = ["InsufficientEvidence", "BlockedByData"]      # outcomes that park it with a re-entry condition
reentry = "…"                            # condition and cost of the next experiment after any
                                         #   outcome; once retired, the §37 re-entry condition
beads = ["BD-636"]

[[outcome]]                              # appended by the program bead that ran the experiment
program = "A"                            # a [[program]] id
experiment = "…"                         # the first_experiment it records, or a later registered one
outcome = "InsufficientEvidence"         # §36.1 EvidenceOutcome spelling
evidence_ref = "gate=…"                  # §0.4 close-reason evidence form: gate=<id> or output=<hex> command=<argv>
```

`xtask check-programs` also exits 8 on an `[[outcome]]` with an unknown program, outcome spelling or evidence form,
and on a `target` at or before any milestone whose closer is an ancestor of the program's beads (C's BD-638 waits
on the M2 closer BD-348, so M3; H's BD-691 on BD-499, so M4). BD-649 reads each program's latest `[[outcome]]`.

`registries/capabilities.toml` row schema (program J1, BD-645; `xtask spec` refuses a missing key). Before
BD-645 lands, an absent file is zero rows, and BD-627 owns the M0 reader of `id` and `beads` that
`xtask schedule` and check-partners share:

```toml
[[capability]]                           # registries/capabilities.toml row
id = "decision.card"                     # unique dotted capability id
inputs = ["…"]                           # DTO type names (§31.5 layer S0 or K0)
outputs = ["…"]
authority = "…"                          # §28 authority predicate the capability requires
produces = ["FMT-DECCARD-1"]             # artifact and format ids written
consumes = ["…"]                         # artifact and format ids read
semantics = "…"                          # one-sentence contract
assumptions = ["…"]
gate = "GATE-…"                          # gating predicate id, or "" when ungated
failure_states = ["FFOREST-REF-…"]       # refusal codes it may return
evidence = "…"                           # §7.4 EvidenceClass of its outputs
beads = ["…"]                            # implementing beads (§40.8 `dependents` resolve through this)
```

The owner decision slice and workbench (review A07, H01) are not a program: they are WP-18 and ship from M1 (§40.1).
Decision-specific robustness certificates (X3, A14) belong to §7 and §15. Review item ids name the external review's
findings for provenance only; every row above states its own content.

## 6. What franken_mining taught (rules, not history)

| Rule | Lesson (FACT from the mining repository, R1 §15.3) | How this plan applies it |
|---|---|---|
| L1 Bind work to the wedge | 59 crates and a 1.18M-LOC ceiling were planned before code; off-wedge crates were built while M0 stayed open | Milestone-locked crate and verb allowlists enforced in CI (GATE-SCOPE-01, §31) |
| L2 Drop nominal budgets | LOC budget amendments became standing allowances | LOC is reported, never a control |
| L3 Consume for real | "Consume, never fork" became "consume nothing": asupersync absent from the build graph for most of the project (mining now pins 0.6.2, E005) | asupersync `=0.7.0` admitted in WP-02 (BD-072, BD-077) behind a real protocol; runtime claims tested in M0 (§30) |
| L4 No stand-in data | Stand-in workbooks and silent fallbacks produced exit-0 results from literals | Registered inputs only; typed refusal on any missing file; synthetic output labelled and never gate-eligible (INV-DATA-1, §33) |
| L5 Process records must not overstate | Beads closed in bulk with one reason; PASS records with no external crate built | Own-evidence close reasons checked by `xtask check-close-reasons`; gate records re-derivable from their command (§36.1); milestone exits checked against the bead graph (§40.1) |
| L6 Keep history out of the plan | Audit history filled appendices | History lives in `planning/` and `docs/delivery/` |
| L7 Issuer-neutral public lane | A single-issuer plan pulled in MNPI and data-terms risk | Public-company lane issuer-neutral; data-terms rule before the first fixture (§33) |
| L8 Gate arithmetic up front | Thresholds repaired after the fact (pooling, null-run counts, ARL₀) | Every gate states pass probability under truth and alternative when written (§36) |
| L9 Generate tables from registries | Plan, registry and catalogue disagreed | Both-direction CI checks from commit 1 (GATE-REG-01) |
| L10 Check names | `fm-*`, `fmd`, `fm`, `fmn` were taken | `fforest-*` checked on crates.io 2026-11-28 (`ffor` is taken); ADR-NAME-01 (§6.1) |

### 6.1 Names (ADR-NAME-01)

- **Decision.** Crates are `fforest-*`, the binary is `fforest`, environment variables are `FFOREST_*` and refusal
  codes are `FFOREST-REF-nnn` (spine §S1). The one Tooling exception is `xtask`. Further binaries are allowlisted
  per milestone and closure in §31.8 FMT-ALLOW-1 (`fforest-sealer` at M0; `fforest-authd`, `fforest-mcp` and
  `fforest-fsim-worker` at M2; `fforest-slice` in the experimental workspace, §40.1), and `xtask check-names`
  (BD-002) enforces both.
- **Why.** Mining's first names were already taken (L10). On 2026-11-28 `fforest` and `fforest-core` were free on
  crates.io; one short prefix shared by crates, binary, variables and codes makes every string in a log or a
  `grep` attributable to this project.
- **Rejected.**
  - *`ffor-*`:* `ffor` 0.0.7 is already published on crates.io (an unrelated counter library).
  - *`ffs-*`:* the sibling frankenfs uses it.
  - *`franken-forestry-*`:* free, but long in every import, command and refusal code, and no less ambiguous.

```PART-REGISTERS
ADR-WEDGE-01 | Analog-SabinePine-01 micro-gym + tabular PNW/BC bench as M0–M1 wedge | §5.2
ADR-NAME-01 | fforest-* crates, fforest binary, FFOREST-REF-nnn | §6.1
ADR-EXPAND-01 | ten expansion programs A–J with value bridge, first experiment and stop rule (WP-20) | §5.3
BET-1 | robust ranking across misspecification family | §2
ADR-CHARTER-01 | owner-captured value objective; risk preference, constraints, evidence kept apart | §1.4
OPEN-THESIS-1 | "massive" threshold; ratify ADR-CHARTER-01, RiskPreference (C024, C041); default charter (M1) | §1.4
OPEN-THESIS-2 | Approve matched REIT/TIMO 10-K G&A benchmark schedule (§39.2; C040); default no operating-cost claim (M1) | §1.4
BET-2 | honest gym: exploits caught, known answers exact | §2
BET-3 | agent-operable from robot-docs | §2
BET-4 | real-world forecasts resolve at detectable count | §2
BET-5 | public data suffices for one region | §2
BET-6 | modelled robust-class levers beat the strong slate | §2
BET-7 | wood property cards ship as matdb data | §2
BET-8 | autonomy cuts operating cost below the 10-K G&A benchmark | §2
GATE-REG-01 | registry ↔ plan/catalogue both-direction CI check | §0.5
GATE-VALUE-01 | RobustValue: eight bounded mean contrasts; futility first, then all lower bounds > 0 (M2) | §2
KILL-VALUE-1 | GATE-VALUE-01 futility (UB < $2.1/ac/yr) → claim narrows to operating cost and assurance | §2
GATE-OPEX-01 | Performance: fixed Shadow window; certified model-bound UB ≤ 0.5, zero breaches and review Pass (M3) | §2
KILL-OPEX-1 | Certified model-bound LB on cost ratio > 1 → close operating-cost claim | §2
GATE-LIVE-01 | Reconciliation: per-lane prospective roster, power report and 0 overclaims | §10.9
GATE-WEDGE-01 | Pinned EVALID: ≥ 20 TX counties, ≥ 200 §14 pairs; TTPT not suspended and ≤ 50% Redacted in at least 1 of the last 2 expected issues (M0) | §2
```
