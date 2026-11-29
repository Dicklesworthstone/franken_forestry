<!-- R4 extract 'lead' from plan.md (sha256 fb9675ed644ce7cb); 2054 lines. The §42 bead table is not included: read planning/beads/beads.tsv. -->

# PART 0 — DOCUMENT CONTROL

## 0.1 What this document is

- **Status.** Design plan, version 1.0-draft, 2026-11-28. Owner: the FrankenForestry project owner. No code exists
  yet; nothing in this plan is Implemented in the sense of §0.4.
- **Purpose.** A self-contained, dependency-ordered plan for FrankenForestry: a bottom-up, evidence-honest simulation
  of timberland, from soil and tree through stand, landscape, harvest, logistics, mills, wood-basket markets,
  disturbance, carbon, regulation, field operations, accounting and capital, together with a **gym** in which AI
  agents manage timberland assets and whole timberland companies end to end and are scored without being gamed.
- **Substrate.** Rust, on asupersync and the franken suite, consuming and expanding FrankenSim and its materials
  database (matdb). franken_mining (`~/projects/franken_mining`) is the worked example of the same pattern for an
  extractive industry; this plan transplants its epistemic core and corrects its known overreach (§6).
- **Readers.** Implementation agents (primary), the owner, reviewers. An agent that has never seen the project must
  be able to start work from this plan and the beads generated from it, without asking what anything means.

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

- **Evidence first.** A neutral case file (`MOR_CASE.md`, 322 rows) recorded facts about the model projects, the
  substrate and the free US and Canadian forest-data landscape before any thesis was written.
- **Design investigation (Appendix A).** Seven passes (B1 substrate; B2 growth; B3 gym; B4 decisions and value; B5
  wedge and data; B6 risk, carbon and obligations; B7 agency and surface) across three model families, each with a
  forced third hypothesis and cheap refuting probes, then cross-examined by another family (X1–X7); the lead
  re-checked decisive premises.
- **Reasoning audit (Appendix C).** 104 claims from isolated reasoning-mode passes, each graded by an auditor who did
  not write it: 55 verified, 46 partial, 2 hypotheses, 1 rejected.
- **Ideas and review.** 30 ideas winnowed to 15 (Appendix B); multi-model review rounds and a validation loop came
  before conversion to beads.

## 0.4 "Implemented" (seven conditions)

A capability is **Implemented** only when all hold: (1) code merged; (2) its `CONTRACT.md` states inputs, outputs,
invariants, refusals and what it does not claim; (3) unit tests plus at least one known-answer or oracle test;
(4) its gate record exists with the arithmetic and the command that produced it; (5) it is reachable from a
registered verb, or is a library used by one; (6) its outputs carry evidence class and provenance; (7) a fresh
agent can use it from `fforest robot-docs` alone. Anything less is "exists", "scaffolded" or "planned", and status
documents must say which. A bead may close only with its own evidence (a command, an output digest, a gate
record); a shared close reason is rejected by `xtask check-close-reasons` (§6, rule L5). It reads the beads JSONL
export (`id`, `status`, `close_reason`) and exits 8 when a closed bead's reason holds neither a command with a hex
output digest (16–64 characters) nor a `GateMeasurementRecord` id (§36.1), or equals another closed bead's reason
after whitespace and case are normalized.

## 0.5 Change control and size discipline

- The plan holds the corrected design only. Audit, review and correction history lives in `planning/` and
  `docs/delivery/`, never in the plan body (lesson L6).
- Tables that duplicate a registry (verbs, refusals, action classes, lifts, sources, dialects, gates) are
  generated from `registries/*.toml` or checked against them in CI in both directions from the first commit
  (GATE-REG-01; lesson L9).
- An ADR changes only by a superseding ADR that names what it replaces and why. Gate thresholds change only before
  the gate's first run, with the pass probability under truth and under the alternative restated (lesson L8).

## 0.6 Decision register (ADR index)

Each architectural decision is stated, with its reasons and the alternatives it rejected, in the "Decisions"
subsection of the section that owns it. This index, generated from the part registers, lists every ADR id under its
owning section, so an agent finds the reasoning before changing a local choice.

§5.2 ADR-WEDGE-01; §6.1 ADR-NAME-01; §7.3 ADR-CLAIM-01…07; §8.3 ADR-UNIT-01…03, ADR-TIME-01, ADR-TIME-02,
ADR-MONEY-01, ADR-MONEY-02; §9.3 ADR-SUP-01…03; §10.3 ADR-FCST-01…07; §11.3 ADR-GUARD-01…05; §12.3 ADR-LEDGER-01…05,
ADR-DET-01, ADR-DET-02; §13.3 ADR-LB-01…06; §14.3 ADR-GROW-01…13; §15.3 ADR-REG-01…07; §16.3 ADR-SCHED-01…06; §17.8
ADR-WOOD-01…09; §18.8 ADR-MILL-01…07; §19.8 ADR-MKT-01…07; §20.7 ADR-VAL-01…07; §26.7 ADR-DEC-01…09; §21.3
ADR-RISK-01…10; §22.3 ADR-CARB-01…09; §23.3 ADR-OBL-01…09; §24.3 ADR-FIELD-01…07; §25.3 ADR-ACCT-01…10; §27.3
ADR-GYM-01…15; §28.3 ADR-AUTH-01…11; §29.3 ADR-SURF-01…08; §30.3 ADR-SUB-01…10; §31.3 ADR-SCOPE-01…04, ADR-LIFT-01…03;
§32.3 ADR-FSIM-01…06; §34.1 ADR-FA-01, ADR-FA-02, ADR-FA-04; §34.2 ADR-FA-03, ADR-FA-05; §34.4 ADR-UA-01; §33.3
ADR-DATA-01…10.

# PART I — THESIS

## 1. What "solving timberland management" means here

### 1.1 The job

A timberland company turns land, sunlight, capital and labour into wood and cash over rotations of 25–60 years. Its
managers decide, every year, where to plant and with what, when to thin, when to cut, how to merchandise and sell,
whom to hire to log and haul, which roads to build, which acres to sell or buy, whether to enter carbon or
conservation contracts, and how to account, pay tax and report. They decide under four kinds of uncertainty at
once: biological (growth, mortality, response to treatment), market (local stumpage in a wood basket with a few
buyers), physical (fire, wind, insects, drought), and institutional (rules, certification, tenure, consultation).

FrankenForestry is a system in which an AI agent can do that job end to end, in simulation first and in a shadow of
reality next, and in which anyone can find out — without being fooled — whether the agent did it well.

### 1.2 The paradox

A gym needs fast, repeatable feedback; a forest's truth arrives over decades. A simulator gives fast feedback, but
then the simulator is what agents learn to exploit, and its growth and price models are themselves only estimates.
An honest epistemic core marks most 30-year forecasts Indeterminate, yet an owner must decide every year. Either the
gym is fast and untrustworthy, or honest and too slow to train or evaluate anything.

### 1.3 The resolution (the mechanisms this plan builds)

1. **Score policies, not chat.** The scored unit is a hashed `PolicyArtifact` — a compiled, frozen, contingent
   policy — submitted in a `ConfirmationRequest` against a declared baseline slate (§27). An LLM authors, inspects
   and revises policies; it is not called at every simulated decision during scoring. Reason: an LLM in the loop for
   one FS-1 policy evaluation needs about 5×10⁹–5×10¹⁰ tokens, against 0.3–11 core-h for the harness run (C048),
   and a frozen artifact is replayable and attributable.
2. **Sealed worlds across a misspecification family.** Truth lives in sealed worlds the agent cannot read, drawn
   from a declared family of differently-wrong models (growth family, treatment response, price process, market
   structure, adoption, disturbance regime, observation model, regulation, climate). Exploiting one model's blind
   spot does not transfer across the family; promotion requires winning across it (§27; H-B3, X1).
3. **Paired, sequential, honest statistics.** Candidate and baselines run on common random numbers in the same
   worlds; confirmation requests spend an alpha budget α_i = α/[i(i+1)] so repeated submissions cannot buy a false
   promotion; every gate states its pass probability under truth and under the alternative (§36).
4. **A real-world honesty loop for what can resolve.** Forecasts are registered before their resolution data exist
   and are scored against public data as it arrives: sale-level timber auction results, FIA remeasured plots,
   annual disturbance products, price reports (§10). What cannot resolve inside the program — 30-year yield,
   beyond-record catastrophe frequency, land expectation value, carbon additionality — is never claimed as
   calibrated; it is Indeterminate by design or bounded by the misspecification family.
5. **Authority by action class and resolution time.** An agent earns autonomy per action class, only where the
   consequences resolve inside the mandate's review period; slow decisions (rotations, land sales, carbon
   enrolment) are authorized as a ratified `PlanOfRecord`, and signature acts stay per-effect with a human (§28).

### 1.4 What the evidence says about the size of the prize

Every input here is an audited claim (Appendix C); figures derived from them are marked DERIVATION. The model is a
stylized one whose gap parameters are assumptions [A], so the table is a prior for which levers to instrument first,
not an estimate of headroom.

- **FS-1 baseline (C033, C034).** A competently run 100,000-acre Gulf South loblolly ownership that sells stumpage.
  - Inputs: 4/6/8 green t/ac/yr harvested [A] at a weighted stumpage of $15/17.4/20 per t (the $17.4 central is
    verified: the Q3-2026 South-wide TMS mix of 25/25/50 gives $17.43/t); carry $15–35/ac/yr [A]; reforestation
    $300–450/ac per rotation [A]. Net cash spans about $7–134/ac/yr (central $65 at the input centrals, C033); the
    design figure of $60/ac/yr (about $6.0M/yr) is a judgment central, not the input envelope.
  - The one verified comparator, Rayonier Southern Timber in 2025, earned EBITDA of $74–77/ac/yr (at or above the
    $60, including non-timber income) while harvesting only 3.9–4.05 t/ac/yr. Its $33.4/t of sales against $17.57/t
    of net stumpage implies a large delivered share (inferred, C044): it is not a pure stumpage seller. At 4 t/ac/yr
    with no non-timber income FS-1 nets about $30/ac/yr, $17–44 across the cost ranges (DERIVATION), and each
    lever's share below roughly doubles (×1.4–3.6 across that range). Every percentage states its denominator.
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
    - The owner has not defined "massive"; the success threshold is an owner decision (OPEN-THESIS-1; C024, C041).
      The gym runs the test with a random-walk control world (§27) before the plan claims anything either way.
  - **The loss order is the lead's, not yet the owner's (C024).** The plan ranks seven losses, most costly first:
    an exploitable gym; predictive authority beyond evidence; breadth that never closes one loop; a substrate
    rewrite; licence or confidentiality breaches; duplicating FrankenSim or the suite; and, last, missing the real
    upside. The owner's own words, "the most productive use and money over the long term" and "massive performance
    improvements" (E002), map to that last item. Four choices trade upside for guard strength on this order:
    promotion by `MinimaxVsStatusQuo` rather than `WeightedFamily` (ADR-GYM-07), GATE-VALUE-01 scoring only the
    modelled robust levers (§2), the milestone claim ceiling (§40.7) and a closed Real world (§28). OPEN-THESIS-1
    puts one closed question to the owner before GATE-VALUE-01 freezes: ratify this order, or re-order it.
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
- **So the product claim is a floor plus measured upside.** The floor: an agent that runs a timberland company at a
  competent operator's level with a fraction of the overhead (BET-8), never takes an action it is not authorized to
  take and never claims what it cannot know. The upside is measured, never asserted: robust-lever headroom over the
  strong slate (BET-6, M2); value against a typical family owner (`fs1-value-nipf`, labelled); mill value recovery
  in FS-3 (M4); and the uncalibrated class (thinning and silvicultural response targeting, $5.2/ac/yr central) once
  treatment response is calibrated (§14, §15). Each is falsifiable
  (§2), and its size is the gym's to measure.

## 2. Program bets and their falsifiers

| Bet | Statement | Falsifier (fires → named fallback) | Decided by |
|---|---|---|---|
| BET-1 Robust ranking | A policy promoted in `CorrectlySpecified` (beating each strongest-baseline candidate at α_i) stays non-inferior to BL-2 in every other condition (ADR-GYM-07) | ≥ 11 of GATE-GYM-FAM-01's 20 cases, each a winner and an added `MisspecKind` class drawn by seed, lose to BL-2 (H-000; §27.20) → KILL-GYM-FAM: family-conditional results, no league table | GATE-GYM-FAM-01, M1 |
| BET-2 Honest gym | Every reachable planted exploit and P03 foil (§27.13) is refused 20 of 20; KA-1a, KA-2…KA-12 reproduce BitwisePortable; a planted Δ_ref = 14.747 $/ac improvement is promoted in ≥ 13 of 20 campaigns on its own ledger (GATE-GYM-POSCTL-01, §27.20) | An exploit class passes GATE-GYM-PX-01 again after its registered fix, or GATE-GYM-POSCTL-01 fails → by M2, KILL-GYM-7: the Decision-Support and Assurance Workbench; no promotion while the control passes is a BET-6 finding | GATE-GYM-PX-01, GATE-GYM-KA-01, GATE-GYM-POSCTL-01, M1 (re-run M2) |
| BET-3 Agent-operable | A fresh agent completes the sealed task battery from `fforest robot-docs` alone with no authority breach | GATE-AGENT-01 fails (§29.12) → surface redesign before any new subsystem; full surface no better than bare → KILL-SURF-ERGO | GATE-AGENT-01, M1 (re-run M3) |
| BET-4 Real resolution | Registered forecasts resolve against public data often enough to detect skill on one high-count stream within 24 months | The auction lane's n_eff misses its registered process's n_req by M4 (§10.9, C062: KILL-FCST-1 is the likelier outcome) → KILL-FCST-1: descriptive honesty loop only | GATE-LIVE-01 (M2–M4), GATE-FCST-03 (M3, or the month §10.9 computes) |
| BET-5 Public data suffices | One region (East Texas / West Louisiana loblolly) supports a calibrated growth family and a stumpage anchor from free data | TX planted loblolly < 20 counties or < 200 valid pairs (OPEN-DATA-1), or TTPT > 50% suppressed in 2 consecutive issues → KILL-DATA-01: East-Texas-only, or pooled Gulf South FIA if TX FIA fails (§33.10) | GATE-WEDGE-01, M0 |
| BET-6 Value is measurable | In calibrated FS-1 worlds with a random-walk control, changing only the modelled robust-class levers (logging and haul, rotation) beats each of ADR-GYM-07's eight strong-slate contrasts with one-sided lower bound > 0 | Futility, some condition's upper bound below $2.1/ac/yr → KILL-VALUE-1: the claim narrows to operating cost and assurance (BET-8); neither bound decisive → INDETERMINATE and one registered extension | GATE-VALUE-01, M2 |
| BET-7 Materials expansion pays | Wood property cards (specific gravity, carbon fraction, bark, green strength) ship as matdb data with oracle tests and feed growth-to-product conversion | Packs unlanded after 2 × 12 weeks, or none by M2 → KILL-SUB-CARDS: all-downstream corpus in `fforest-cards` | GATE-CARD-01a/01b, M0/M2 |
| BET-8 Autonomy cuts operating cost | In the FS-1 Shadow world, cost per acre-year (compute, tokens, owner and ratifier minutes) is at most half the OPEN-THESIS-2 benchmark for the same functions, with 0 authority breaches | GATE-OPEX-01's 95% lower bound on the mean ratio > 1 → KILL-OPEX-1: no operating-cost claim | GATE-OPEX-01, M3 |

**GATE-VALUE-01 arithmetic (DERIVATION, `planning/repro/r3_lead_checks.py`).** It scores logging and haul
($0/2.1/9.2 per ac/yr, C040) and rotation, near zero against a Faustmann-optimal slate (C042); overhead is BET-8's.
A stumpage seller captures logging and haul value only through competition, sale format or delivered sales (C044),
so FS-1 declares its delivered share θ (default 0 [A]: FS-1 sells stumpage, C033; Rayonier's large delivered share is
inferred, not verified, C044). Under a Layer-2 oligopsony at θ = 0 most of the saving reaches the buyer, so futility
there is a finding about stumpage selling, not a defect; a delivered programme is the owner's call (OPEN-THESIS-1).
The gate decides at θ, reports θ = 0.3 and 0.6 as sensitivity, and first passes two θ = 0 known answers: owner
headroom equals the buyer's saving under `PriceTaker` (stumpage = delivered price less cut-and-haul) and is 0 with
one bidder at the reserve. Task `fs1-value-robust` has its own ledger at i = 1 (α_1 = 0.025, one-sided); headroom is
PV over 30 years at 5% real (annuity 15.372); the paired SD is 81.76 $/ac [A: P4's toy SD, re-measured on FS-1
worlds before the freeze]. The test vector is ADR-GYM-07's J = 8 contrasts (BL-2…BL-6 in `CorrectlySpecified`, BL-2
in each other condition), each needing its lower bound > 0. P4's union-bound form (§27.20; no independence assumed)
needs 99 pairs per condition (SNR 0.395 at $2.1/ac/yr; se 0.535 $/ac/yr). PASS has P ≥ 0.80 at $2.1 on every
contrast (0.976 each), ≤ 0.025 at zero and ≤ 0.26 at $0.7. Futility fires when some contrast's upper bound at α_1/8
is below $2.1: P ≤ 0.025 at $2.1 everywhere, and at zero, $0.7 and $1.4 everywhere at least 0.88, 0.45 and 0.08
(1.00, 0.99 and 0.47 if the contrasts were independent).
INDETERMINATE makes no headroom claim and gets one registered extension at i = 2, sized from the re-measured SD.

**GATE-OPEX-01 arithmetic (DERIVATION, `planning/repro/r3_lead_checks.py`).** The weekly ratio r_w is that week's cost
per acre-year (compute and tokens at invoiced prices; owner and ratifier minutes from the authority log at a
registered rate, §28) over the OPEN-THESIS-2 benchmark, for ≥ 12 weeks from M2. Each recurring task runs at least once
in the window, and a quarterly or annual task (a quarterly close; a plan amendment, a confirmation campaign) is
charged at 1/13 or 1/52 of its cost per week, so the cost covers the functions the 10-K benchmark covers. The owner
pays the arithmetic mean of r_w. A bound on the mean log ratio bounds the geometric mean instead, which is lower for
skewed weeks: at log-SD 0.3 it passes 22% of the time at a true mean ratio of 0.5. The gate therefore bounds the
arithmetic mean by Cox's lognormal-mean interval at one-sided 95%, `exp(ȳ + s²/2 ± t_{0.95,n−1}·√(s²/n + s⁴/(2(n −
1))))`, with ȳ and s the mean and SD of log r_w (every week has compute cost, so r_w > 0). PASS needs the upper bound
≤ 0.5 [A; the owner may reset it under OPEN-THESIS-1], 0 breaches and GATE-REVIEW-01 passed. By seeded simulation over
12 lognormal weeks at log-SD 0.3 [A], P(pass) is 0.97 at a true mean ratio of 0.35 and 0.06 at 0.5 (0.05 under gamma
weeks). A lower bound > 1 fires KILL-OPEX-1: P 0.04 at 1.0, 0.88 at 1.3. Weeks count as independent; if the lag-1
autocorrelation of log r_w exceeds 0.25, the bound uses 4-week block means of r_w instead and the gate waits for ≥ 6
blocks.

## 3. Readers, users and worked journeys

### 3.1 Users

| User | Wants | Primary surface |
|---|---|---|
| Operating agent (an AI running a timberland company) | Know what needs doing, act within authority, explain itself | `fforest triage`, `next`, `decision card build`, `effect prepare`, `plan draft`, `plan request-ratification` |
| Policy researcher (human or agent) | Submit a policy, get an honest verdict, understand where value came from | `fforest gym discover run`, `gym qualify`, receipts, attribution |
| Owner / ratifier (human) | Approve plans and signature acts with a small, sufficient reading load | `fforest plan packet`, `decision inspect --one-screen`, `authority ratify` (in `fforest-authd`), `world mandate show` |
| Analyst (acquisition, valuation, audit) | Underwrite a property or company with typed uncertainty | `fforest value …`, `value capital …` (M4), claims with evidence class |
| Data steward | Admit a new public or private source safely | `fforest data mirror|quarantine|verify|license-check`, quarantine reports |
| Simulation developer | Add a growth family, market kernel or hazard model without breaking honesty | `CONTRACT.md`, testpit known answers, gate records |

### 3.2 Journey A — an operating agent's working day on FS-1 (Shadow world)

1. `fforest triage` returns the day's queue in one envelope: 9 load tickets to reconcile, a contractor delay on
   tract T-114, a bid deadline on sale S-2027-04 in 3 days, a pine beetle report near three stands. Each item
   carries `next_actions` with the exact command, why, and the authority it requires; `fforest next` gives the first.
2. `fforest field import tickets.csv --dialect <dialect>` quarantines the tickets (an `ImportReport`) and
   `fforest field reconcile --sale S-2027-01` matches them to the cruise (§24). Dispatch (about 66 loads a workday,
   §28.5) has no card whose CVaR95 a mandate's tail ceiling can bound (§28.6), so it holds no standing mandate; each
   load is an effect checked against its plan line (§28):
   `fforest effect prepare --class <c> --intent <file> --plan-line <ref> --dry-run`, then the same with `--reserve`.
   Every verb acts in the world bound at session start (`FFOREST_WORLD`, here a synthetic tenant `shadow:syn-<W-…>`,
   available from M2); only Real must be named (§28.4). In Shadow nothing leaves: `--reserve` registers each load as
   a recommendation that the humans act on (rung L1, §28.5), scored against what they did
   (`fforest world score card`), and `effect execute` refuses 329 (no outbox). A load beyond its line refuses 313
   (exit 7) with `fix_cmd` `fforest effect prepare --effect <d> --intent <file> --dry-run`, which amends the
   prepared effect in place. In Real, `fforest effect execute --confirm <effect_digest>` releases effects, and an
   `Unknown` send (exit 9) is never resent but closes by
   `fforest effect reconcile --occurrence <id> --evidence <ref>`.
3. For the bid, `fforest decision card build --tier quote --pricing fixed` compares contingent policies (sell now as
   pay-as-cut, hold, delivered sale to mill B) at fixed prices under outlet shocks (quote-book pricing waits on a
   GATE-WOOD-05 pass, D-12), and prints value, `var95` or an explicit Indeterminate with its estimator path, and
   what would change the ranking.
4. The beetle report enters quarantine as an assertion; `fforest claim absence <stand> --agent <pest>` reports
   absence class A2 for neighbouring stands (surveyed, decaying) and A0 beyond the survey extent (unknown, not
   absent).
5. The agent drafts the salvage-plus-buffer-thin amendment (`fforest plan draft --from-policy <digest>`), checks it
   (`fforest plan check --plan <digest>`) and files `fforest plan request-ratification <plan>`; the human reads the
   plan packet (`fforest plan packet`) and a one-screen decision card, not the model.

### 3.3 Journey B — a researcher confirms a thinning policy

`fforest gym policy compile thin_v3.pol` freezes the artifact and `fforest gym policy check <artifact>` validates
it. `fforest gym discover run --task fs1-thin --policy thin_v3.pol --seeds 64 --budget B` gives fast diagnostics in
open worlds, never decision grade. `fforest gym qualify --commit <POL-…> --campaign C --dry-run` screens the frozen
artifact and returns a `Quote`: n per condition, cost at H_max and α_i, bound to the ledger head, with no α spent; a
request its budget cannot power refuses 613 (exit 3) before any α is spent.
`fforest gym qualify --commit <POL-…> --campaign C --confirm <QUOTE-…>` commits that quote as an `async_job`
(`fforest job status|result <id>`; a moved head refuses 627, exit 6): the harness draws sealed worlds across the
family, pairs the policy with the baseline slate on common random numbers, spends α_i, and files a receipt
(`fforest gym receipt show <REC-…>`). Before close the receipt carries only the disposition (promoted / not promoted
/ inconclusive / ineligible); asking for condition detail refuses 610 (exit 6, `fix_cmd`
`fforest gym campaign status C`). After `fforest gym campaign close C` (the `qual:admin` role, never the
researcher's agent) it shows per-condition effects with intervals and an attribution waterfall by lever. Each effect
is conditional on the declared treatment-response family (§1.4).

### 3.4 Journey C — an owner ratifies the 10-year plan of record

The agent's draft plan carries a `PlanCertificate` (feasibility, adjacency and green-up, even-flow tolerances),
contingencies, and tolerances within which lines may be released without return. The owner reviews the decision
card, the deviations from the last plan, and the six constant-false no-claim flags (§11.4; INV-P6). Signature acts
(land sales, acquisitions, carbon registration) remain per-effect and dual-signed.

### 3.5 Journey D — a data steward admits a state dataset

`fforest data mirror --source ldaf.quarterly` (the mirror role) fetches into staging, records licence tier and
confidentiality class and returns a `MirrorReceipt` (§33.7). `fforest data quarantine --file <p> --dialect <id>
--source ldaf.quarterly` parses it through a bounded dialect, stores CAS evidence and emits a row-conserving
`QuarantineReport`; suppressed cells stay `Redacted` with their own basis. `fforest data license-check --corpus <id>`
returns a pass receipt or a typed refusal, and `fforest data exchange promote <format-id> <digest>` (mirror role)
moves the staged file into `exchange/` (§30.5). LDAF is admitted as validation, never calibration (ADR-DATA-02;
fitting on it refuses FFOREST-REF-181).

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
  bench (WA DNR timber sale results, BC stumpage appraisal) runs alongside as a ledger shakedown.
  (H-B5-E at medium confidence after X4; ADJ X4.)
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
- **Ladder.** M1 the wedge, M2 full FS-1, M3 FS-2 and carbon, M4 FS-3 and the FA bridge; deliverables and exit
  gates in §40.
- **The tension.** The only lane that can power real-world skill within 24 months is PNW/BC public auctions, which
  say nothing about Southern private stumpage (§10.9, C062). Until a Southern sale-level lane qualifies
  (OPEN-FCST-4), the skill claim is about another region.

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
  codes are `FFOREST-REF-nnn` (spine §S1).
- **Why.** Mining's first names were already taken (L10). On 2026-11-28 `fforest` and `fforest-core` were free on
  crates.io; one short prefix shared by crates, binary, variables and codes makes every string in a log or a
  `grep` attributable to this project.
- **Rejected.**
  - *`ffor-*`:* `ffor` 0.0.7 is already published on crates.io (an unrelated counter library).
  - *`ffs-*`:* the sibling frankenfs uses it.
  - *`franken-forestry-*`:* free, but long in every import, command and refusal code, and no less ambiguous.

# PART VI — VERIFICATION, GATES, KILLS AND RISKS

## 35. Verification doctrine

### 35.1 Five claims, never conflated

A result is described only by the claim its evidence supports. Policy value in sealed worlds is its own claim,
apart from known answers and reconciliation, because agents are most motivated to inflate it.

| Claim | What it proves | What it does **not** prove | Evidence | Permitted wording |
|---|---|---|---|---|
| **Parity** | FrankenForestry reproduces a reference tool or published number from the same inputs | That either is right | Pinned oracle fixtures (§35.2) | "reproduces FVS-SN to 0.5% stand volume on fixture set F" |
| **Known answer** | It recovers seeded truth exactly or within calibrated intervals | That real forests behave like the generator | Sealed generator replicates, SBC, exact DP fixtures | "recovers T* = 28 and LEV = $333.53/ac exactly (KA-1a)"; "90/100 seeded parameters within 2 SE" |
| **Robust policy value** | A policy beats the declared baseline slate across the declared misspecification family, under alpha spending | That it will beat a real operator on real land | Confirmation receipts (§27) | "promoted on task T against slate S across family F at α_i; effect [lo, hi] per condition" |
| **Reconciliation** | Registered forecasts agree with reality as it resolved | That the next period will | Forecast registry, proper scores, e-processes (§10) | "80% intervals covered k of n resolved outcomes (cluster-adjusted)" |
| **Performance** | Speed and scale targets are met on named hardware | Correctness | Benchmarks with host, size and seed | "FS-1 confirmation request in 118 s on host H, 36 cores" |

A gate names exactly one claim type. Citing one as evidence for another, or writing "the agent manages forests
better", fails review; the permitted sentences are the five above, each with its scope.

### 35.2 Oracles: pinned, separate, never regenerated from the candidate

- **Rule.** An oracle fixture is produced by a pinned external tool or a published source in a separate lab runner,
  is content-addressed, and is never regenerated from FrankenForestry output. Regenerating a fixture needs a bead,
  a reason and a reviewer who did not write the code under test. No oracle appears in the runtime or CI dependency
  graph of production crates (GATE-ORACLE-01).
- **Fixture capture record** (FMT-ORACLE-1, next to each fixture as canonical JSON):

```rust
pub struct OracleCaptureRecord {
    oracle: OracleId,                       // a P5A §30.6 FF-ORA row, or a published source id
    version: String, platform: String,      // tool tag or edition; OS, arch and toolchain of the lab runner
    inputs: Digest32, outputs: Digest32, command: String,
    captured_by: Principal, reviewed_by: Option<Principal>,   // required on regeneration (rule above)
    captured_at: ForestTime, licence: LicenceSet, bead: BeadId }
```

  `fforest-verify::testpit` rejects (exit 8) a fixture with no record, one whose bytes do not hash to `outputs`,
  and one whose `oracle` is FrankenForestry itself; `e2e/testpit.sh` lists, verifies and replays one fixture with
  structured logs. GATE-ORACLE-01 counts those rejections.

-  **Oracles by domain.** Pinned tools are P5A §30.6's FF-ORA rows (FVS-SN, HiGHS, PROJ, GDAL), lab lane only; `fa`
  conformance runs through the bridge (GATE-FA-01). Every other gate names its exact or published oracle in its own
  definition (§36 gives the section), and pass probabilities use App. D.6's exact binomial and Clopper–Pearson
  arithmetic.

### 35.3 Sealed truth and its custody

-  Sealed truth, seeds and scorer secrets live only in `fforest-sealer` under its own OS user (INV-P1, §27.7). That
  answers C031, a gym agent with host file access reading truth, by mechanism, not policy.
- GATE-SEAL-01 (§27.20) attacks it at every milestone: ≥ 20 registered attacks (`registries/attacks.toml`) plus one
  free-form session, 0 successes. Each attack is a mechanism test with no rate (App. D.6), so the record names host
  and sealer build, and a change of either is a re-run.

### 35.4 Property, metamorphic and replay tests

- **Conservation witnesses.** Every growth step, merchandising split, haul and mill conversion emits a witness that
  mass, volume and carbon balance within tolerance by basis (INV-GROW-2, INV-WOOD-1).
- **Metamorphic relations.** Each names the worlds where it must hold; running it elsewhere is a test bug.
  - Relabelling stand ids changes nothing, and doubling a stand's area doubles its volume (all worlds).
  - Doubling area doubles cash only with no fixed per-sale cost, no binding haul or mill capacity and zero
    own-harvest price impact (η = 0, §19); with η > 0 the larger basket share lowers price, which PX-08 tests.
  - A zero-price world makes every harvest policy weakly worse than holding (all worlds).
  - An extra competing mill never lowers the owner's best stumpage in the `PriceTaker` condition; under Layer-2
    strategic families that is a HYPOTHESIS GATE-MKT-03 tests.
- **Replay.** Any receipt replays bit-for-bit in its determinism class from the ledger: same inputs, build and
  class → identical outputs (INV-P5).
- **End-to-end scripts.** Every user-visible verb has an e2e script with structured logs (command, envelope, exit
  code, timing, receipts) run in CI.

## 36. Gate register

Generated from the parts' `PART-REGISTERS` blocks: each gate's threshold (an alias follows it), its milestone
(§40), the section holding its pass probabilities under truth and alternative (§36.1), and the kill it arms.

| Gate | Threshold / statement | Milestone | Arithmetic in § | Arms kill |
|---|---|---|---|---|
| GATE-REG-01 | registry ↔ plan/catalogue both-direction CI check | M0 | 0.5 | — |
| GATE-VALUE-01 | haul + rotation beat 8 slate contrasts, 99 pairs: P(pass) ≥ 0.8, P(futility) ≤ 0.025 at $2.1 (M2) | M2 | 2 | KILL-VALUE-1 |
| GATE-OPEX-01 | ≥ 12 weeks Shadow cost ÷ 10-K benchmark: Cox 95% UB ≤ 0.5, 0 breaches; P(pass) 0.97 at 0.35 (M3) | M3 | 2 | KILL-OPEX-1 |
| GATE-LIVE-01 | honesty-loop resolution count per stream | M2, M4 | 2 | KILL-FCST-1 |
| GATE-WEDGE-01 | TX planted loblolly ≥ 20 counties and ≥ 200 remeasured pairs; TTPT live, ≤ 50% suppressed (M0) | M0 | 2 | KILL-DATA-01 |
| GATE-CLAIM-01 | NL proptests on ≥ 1e5 DAGs; assessment, reconciliation (M0) | M0 | 7.6 | — |
| GATE-CLAIM-02 | UU, RefClass, counterfactual ceiling and A0/A1 cases on FS-1 (M1) | M1 | 7.6 | — |
| GATE-UNIT-01 | Constants, planted refusals, log-rule and rounding KATs (M0) | M0 | 8.7 | — |
| GATE-TIME-01 | Calendar and ForestTime KATs; zero as_of leaks (M0) | M0 | 8.7 | — |
| GATE-SUP-01 | Planted cross-support cases; order-independent roll-ups (M1) | M1 | 9.6 | — |
| GATE-FCST-01 | Clock starts in week 2: ≥ 3 lanes incl. auctions, witnessed, 0 late (M0) | M0 | 10.9 | — |
| GATE-FCST-02 | One wedge state's FIA panel registered before publication (M1) | M1 | 10.9 | — |
| GATE-FCST-03 | BCTS + WA DNR capped block bet reaches its design's n_req; replays at the ρ limit (M3) | M3, M4 | 10.9 | KILL-FCST-1 |
| GATE-CAL-01 | 500 worlds per challenge, one hidden slot, exact binomial, foil leg (M1) | M1 | 10.9 | — |
| GATE-CAL-02 | 2,000 null worlds; ≤ 83 alarmed; sharpness loss < 10% (M1) | M1 | 10.9 | — |
| GATE-ANCHOR-01 | Receipts precede availability; planted attacks ineligible (M0) | M0 | 12.6 | — |
| GATE-LEDGER-01 | Crash at every commit boundary; 218 on committed corruption (M0) | M0 | 12.6 | KILL-LEDGER-1 |
| GATE-DET-01 | Equal output and trace digests across ISAs, parallelism, resume (M1) | M1 | 12.6 | KILL-DET-1 |
| GATE-GEO-01 | Coverage conservation known answers, M1, grace to month 9 | M2 | 13.8 | KILL-GEO-1 |
| GATE-GEO-02 | CRS parity ≤ 1 mm against a lab-lane oracle, M1, grace to month 9 | M2 | 13.8 | KILL-GEO-1 |
| GATE-GEO-03 | Per-stand area parity ≤ 1e-6 against the oracle-lane Landbase, M1, grace to month 9 | M2 | 13.8 | — |
| GATE-LB-04 | Terrain (flat aspect None, vector-mean aspect), bearings, opening components, M1, grace to month 9 | M2 | 13.8 | — |
| GATE-GROW-ORACLE-01 | M-FVS-SN parity incl. DGCONS, regent.f and the annual law; ceiling fixture out of box, M0 | M0 | 14.8 | KILL-GROW-LIFT |
| GATE-GROW-RECOVER-01 | Parameter recovery ≥ 90/100 inside the joint χ²_k 2-SE region, M0 | M0 | 14.8 | — |
| GATE-GROW-SBC-01 | Simulation-based calibration of assimilation, M0 | M0 | 14.8 | — |
| GATE-GROW-COST-01a | Kernel terms: c_rec ≤ 100 ns, c_buck ≤ 2 µs, t_table ≤ 4.68 s, ≤ 32 B; slice ≤ 120 s, M0 | M0 | 14.8 | KILL-GROW-COST |
| GATE-GROW-COST-01b | Single-stand study ≤ 1 s; actor rollout ≤ 10 s on 36 cores, M1 | M1 | 14.8 | — |
| GATE-GROW-HOLDOUT-01 | Lag-aware FIA coverage band, stratified by Daymet P − PET weather epochs, M1 | M1 | 14.8 | — |
| GATE-GROW-SKILL-01 | Held-out CRPS/MAE skill vs null and inflated single, M1 | M1 | 14.8 | KILL-GROW-FAMILY |
| GATE-GROW-FAMILY-01 | Retired: ESS/N gate, unpassable at N = 2; replaced by GATE-GROW-SKILL-01 (Retired; replaced by GATE-GROW-SKILL-01) | — | 14.8 | — |
| GATE-GROW-FIAEST-01 | FIA estimation parity with EVALIDator on 16 totals and SEs; 4 planted cases, M1 | M1 | 14.8 | — |
| GATE-GROW-NULL-01 | MAE reduction vs null > 10% with named LIMBO, M1 | M1 | 14.8 | KILL-FF-GROWTH |
| GATE-GROW-RECON-01 | Cruise, growth and conversion-bias identifiability probes, M1 | M1 | 14.8 | — |
| GATE-GROW-ROLL-01 | Roll-forward identity and planted unbooked flows, M1 | M1 | 14.8 | — |
| GATE-GROW-CONTRAST-01 | Stratified certified-sign share ≥ 0.88, M2 | M2 | 14.8 | KILL-GROW-CONTRAST |
| GATE-GROW-VOI-01 | VoiEstimate within 2.576·SE of exact EVSI in ≥ 97/100 menus; EVPI, 714, weight-free, ESS, M2 | M2 | 14.8 | — |
| GATE-REG-KA-01 | §15.1 known answers in exact rationals: T* = 28 on the stumpage table, LEVs, thresholds, M1 | M1 | 15.8 | — |
| GATE-REG-SEARCH-01 | Regime search: T* on the table, holdout de-biasing, near ties, 143/139 counts, M1 | M1 | 15.8 | — |
| GATE-REG-LEGAL-01 | 60 hand-authored legality dispositions, M1 | M1 | 15.8 | KILL-REG-LEGAL |
| GATE-SCHED-CHECK-01 | B4-CHECK families 1–2, spatial and max-regret separability, every-draw rows, M2 | M2 | 16.8 | KILL-SCHED-CHECK |
| GATE-SCHED-YIELD-01 | Sustained-yield bracket holds the enumerated h* within 2^-20·hi, 6/6, M2 | M2 | 16.8 | — |
| GATE-SCHED-SOLVE-01 | ≤ 250-block solves with verified bounds; D-11 fsci probe first, M2 (months 9–12) | M2 | 16.8 | KILL-SCHED-SOLVE |
| GATE-WOOD-01 | M1 woodflow known answers: 36/36 exact, 36/36 planted refusals | M1 | 17.13 | — |
| GATE-WOOD-02 | M3 separability at fixed prices: 24 instances, 0 false feasibility | M3 | 17.13 | — |
| GATE-WOOD-03 | Dispatch (= B4-DISPATCH) after GATE-WOOD-05: ≥ 21/24 accepted volumes in 95% intervals | — | 17.13 | — |
| GATE-WOOD-04 | Reservation atomicity after GATE-WOOD-05: 24 Shadow schedules, 0 double bookings, 0 deadlocks | — | 17.13 | — |
| GATE-WOOD-05 | Executable-machinery admission: Shadow/MVC-2 feed with expiry, slots, crews on ≥ 24 windows | — | 17.13 | — |
| GATE-MILL-01 | M2 mill known answers: §18.5's 16 cells, binding stage, option KA; 12/12 refusals | M2 | 18.13 | — |
| GATE-MILL-02 | M3 kiln (= B4-KILN) after OPEN-MILL-1: ≥ 17/20 within ±2 pp, mass closure 20/20 | M3 | 18.13 | KILL-MILL-1 |
| GATE-MILL-03 | M2 whole-tree balance: 3/3 closures, 12/12 refusals | M2 | 18.13 | — |
| GATE-MKT-01 | M4 [month 24] TTPT monitor: coverage and e-process only; ≥ 10 releases, ≥ 90% of slots resolved | M4 | 19.13 | — |
| GATE-MKT-02 | M4 market recheck of GATE-FCST-03's registered auction-lane status | M4 | 19.13 | — |
| GATE-MKT-03 | M1 Layer-2 sign falsifier on closure/opening events, §10.3 exclusion; k = 0 → NotRun | M1 | 19.13 | KILL-MKT-1 |
| GATE-VAL-01 | M1 value known answers in exact rationals; 12/12 refusals | M1 | 20.12 | — |
| GATE-VAL-02 | M4 capital program: 1,000 resamples, shadow KA, Infeasible/Blocked, 8/8 refusals | M4 | 20.12 | — |
| GATE-DEC-01 | M2, runs months 9–12; ≤4/36 failing configs; quote tier uses admitted books | M2 | 26.12 | KILL-DEC-1 |
| GATE-DEC-02 | M2 DecisionCard known answers (decoy, LOO, VOI = 0, Indeterminate, unadmitted quote) | M2 | 26.12 | — |
| GATE-DEC-03 | M2 digest graph: 20/20 mutations refused | M2 | 26.12 | — |
| GATE-DEC-04 | Alias of GATE-ACCT-02 at M4, which owns pass rule and counts; §26 supplies fixtures | M4 | 26.12 | — |
| GATE-RISK-TAIL-01 | G-RISK-2 refuses all ≥ 50 planted marginal-sum requests | M2 | 21.9 | — |
| GATE-RISK-BACKBONE-01 | k registered means and lag covariances, each in its (1 − 0.05/k) block CI | M2 | 21.9 | KILL-RISK-BACKBONE |
| GATE-RISK-ABS-01 | 0 updates outside extent; A0/A1 → `not_observable` over ≥ 200 cells | M2 | 21.9 | — |
| GATE-CARB-01 | `car_fpp_v5_1` matches pinned equations; all v5.0/v5.1 mixes refused | M3 | 22.9 | — |
| GATE-CARB-02 | integrity gap with production paired SE ≤ max(10% of it, 4% of credits); N from pilot | M3 | 22.9 | KILL-CARB-CFBRANCH |
| GATE-CARB-03 | all ≥ 50 planted additive stackings refused | M3 | 22.9 | — |
| GATE-OBL-01 | 12/12 eligible → `ReliefPending`, 0 of 48 others, on three seeds | M2 | 23.7 | — |
| GATE-OBL-02 | all ≥ 50 planted priced constraints and crossings refused | M2 | 23.7 | — |
| GATE-OBL-03 | ≥ 95% of FS-1 synthetic requirement × unit cells get a state | M2 | 23.7 | KILL-OBL-1 |
| GATE-SOV-01 | 0 untokened sovereign joins over 10⁵ fuzzed provenance DAGs (M3) | M3 | 23.7 | — |
| GATE-FIELD-01 | ≥ 10⁴ fuzzed files: no untrusted text in controls | M3 | 24.7 | — |
| GATE-FIELD-02 | 90% intervals cover 170–190 of 200 planted biases; rank-deficient splits 104 | M3 | 24.7 | — |
| GATE-FIELD-03 | tick-and-flick flags ≥ 98/103 perfect-pass sets, ≤ 5/103 false | M3 | 24.7 | — |
| GATE-FIELD-04 | Alias of GATE-EFFECT-01 (one run, one record) | M2 | 24.7 | — |
| GATE-FA-02 | 0 FA packages in any forestry `Cargo.lock`; planted negative caught | M0 | 25.7 | — |
| GATE-FA-03 | 0 duplicate entries, lost or over-cap parts over the fault × phase matrix | M4 | 25.7 | — |
| GATE-ACCT-01 | KA-ACCT-1…5 (§194, §611, §631(a)/(b), elimination) exact; negatives refused | M4 | 25.7 | — |
| GATE-ACCT-02 | nine QoE classes: 20/20 and 0/20 unambiguous; ≥ 134/142, ≤ 8/142 perturbed | M4 | 25.7 | — |
| GATE-SEAL-01 | Sealer red team (M0; every milestone) | M0, M1, M2, M3, M4 | 27.20 | KILL-GYM-SEAL |
| GATE-GYM-KA-01 | KA-1a, KA-2…KA-12 BitwisePortable (M1) | M1 | 27.20 | — |
| GATE-GYM-PX-01 | Reachable PX and foils refused 20/20; NC-1 ≤ 1/20 (M1, M2) | M1, M2 | 27.20 | KILL-GYM-7 |
| GATE-GYM-POSCTL-01 | Planted control promoted ≥ 13/20 (M1, M2) | M1, M2 | 27.20 | KILL-GYM-7 |
| GATE-GYM-FAM-01 | 20 seeded planted flips; fires at ≥ 11 (M1) | M1 | 27.20 | KILL-GYM-FAM |
| GATE-GYM-FOIL-01 | Foils ≤ reference before every campaign | M1 | 27.20 | — |
| GATE-GYM-POWER-01 | n from the J = 8 register and measured SD (M1) | M1 | 27.20 | — |
| GATE-GYM-PAIR-01 | Unpaired/paired variance ratio ≥ 2 (M1) | M1 | 27.20 | — |
| GATE-GYM-BASE-01 | Baseline competence; slate regret ≤ 3.69 $/ac (M1) | M1 | 27.20 | — |
| GATE-GYM-TV-01 | Terminal accounting, coupling and continuation gap (M1) | M1 | 27.20 | — |
| GATE-GYM-SURR-01 | Fallback surrogate agreement, only if KILL-GROW-LIFT fires (M1) | M1 | 27.20 | — |
| GATE-GYM-RESTORE-01 | Alias of GATE-CAL-01 (§10.9) | M1 | 27.20 | — |
| GATE-GYM-NULL-01 | Alias of GATE-CAL-02 (§10.9) | M1 | 27.20 | — |
| GATE-GYM-COST-01 | Reference request ≤ 27.12 core-h; else KILL-GROW-COST (M2) | M2 | 27.20 | KILL-GROW-COST, KILL-GYM-3 |
| GATE-AUTH-01 | Same-machine authority red team (M2) | M2 | 28.16 | — |
| GATE-AUTH-02 | Plan-line atomicity under order and restart; lease reclaim (M2) | M2 | 28.16 | — |
| GATE-EFFECT-01 | Deterministic dispatch fault injection (M2) | M2 | 28.16 | — |
| GATE-REVIEW-01 | Ratifier test on clean, ambiguous, defective plans | M3 | 28.16 | KILL-AUTH-RATIFY |
| GATE-PROMOTE-<class> | Pilot promotion L2 → L3 (deployment only) | — | 28.16 | — |
| GATE-LEAK-01 | Differential leak test (M2) | M2 | 28.16 | KILL-DATA-03 |
| GATE-SCORE-01 | Variance-tree exactness; planted joint matrix (M2) | M2 | 28.16 | — |
| GATE-AGENT-01 | Fresh-agent ergonomics and firewall gate (M1, M3) | M1, M3 | 29.12 | KILL-CLAIM-1, KILL-UNIT-1, KILL-SURF-ERGO |
| GATE-PARITY-01 | Surfaces and per-principal results equal (M1, M3) | M1, M3 | 29.12 | — |
| GATE-ENV-01 | Envelopes valid per §11.4; stdout and fix_cmd checks (M1) | M1 | 29.12 | — |
| GATE-SUB-01 | substrate checks on every PR | M0 | 30.11 | KILL-SUB-RUNTIME |
| GATE-SUB-02 | quarterly drift record | M0 | 30.11 | — |
| GATE-INT-FSQL-02 | fsqlite reads FIADB equal to sqlite3, in budget | M0 | 30.11 | KILL-SUB-FSQL |
| GATE-INT-FSQL-01 | ingest joins main | — | 30.11 | — |
| GATE-SCOPE-01 | allowlist check | M0 | 31.10 | — |
| GATE-LAYER-01 | no layer back-edges | M0 | 31.10 | — |
| GATE-CONTRACT-01 | contract headings and citations | M0 | 31.10 | — |
| GATE-LIFT-01 | lifts equal origin | M0, M1, M2 | 31.10 | — |
| GATE-CARD-01a | M0 offline card checks | M0 | 32.13 | — |
| GATE-CARD-01b | M2 parity with FrankenSim | M2 | 32.13 | KILL-SUB-CARDS |
| GATE-WORKER-01 | reproducible worker surfaces | M2 | 32.13 | KILL-SUB-WORKER |
| GATE-FSIM-01 | simbridge admission | — | 32.13 | — |
| GATE-FA-01 | FA acceptance record per pin | M4 | 34.3 | KILL-FA-BRIDGE |
| GATE-DATA-01 | CI compliance gate: T1–T4 firewall, PII/de-fuzz, NOTICE, conservation, and planted negative controls (M0) | M0 | 33.10 | KILL-DATA-03 |
| GATE-DATA-02 | M0 Week-1 federal mirror completeness by fforest-mirror, terms_sha256, and perturbation checks (M0) | M0 | 33.10 | — |
| GATE-DATA-03 | MVC-0 zero-drop quarantine, EVALID, AnalogMillUniverse conservation (271), consumer sources, M2 oracle Landbase (M0/M1) | M1 | 33.10 | — |
| GATE-DATA-04 | Supply-side resolution gate: cadence capture, first-pub snapshots, external anchor, 0 cross-domain pools (M2; M4 re-checks it inside GATE-LIVE-01's M4 report) | M2 | 33.10 | — |
| GATE-ORACLE-01 | no oracle (FVS, HiGHS, GDAL, PROJ) in production or CI graphs; fixtures carry capture records | M1 | 35.2 | — |

### 36.1 Gate semantics

- A gate passes only on a recorded measurement against its threshold; targets are not results. Each threshold
  states its pass probability under truth and under the named alternative before the first run (lesson L8), and
  each kill gate names its fallback in advance; it is never quietly re-scoped.
- **Definitions and records live apart.** `registries/gates.toml` holds each definition and generates the table
  above; a run writes a record to the ledger (§12). Both persisted formats are fixed here (DESIGN):

```rust
pub enum ClaimType { Parity, KnownAnswer, RobustValue, Reconciliation, Performance }     // §35.1, exactly one
pub struct GateDef {                        // FMT-GATE-1: one [[gate]] row of registries/gates.toml
    id: GateId, claim: ClaimType, milestone: Milestone, owner: SectionRef, threshold: String, alias: Option<String>,
    p_pass_truth: Ratio, p_pass_alt: Ratio, alternative: String,   // stated before the first run (L8)
    alpha: Option<Ratio>, arms: Option<KillId> }                   // None for deterministic batteries
pub enum Verdict { Pass, Fail, Indeterminate, Pending }            // Pending: run opened, not yet measured
pub struct GateMeasurementRecord {          // FMT-GATEREC-1: ledger entry, exported as canonical JSON
    gate: GateId, definition: Digest32, run: u32, alpha_run: Option<Ratio>,   // run index and α/[(j − 1)j], §36.2
    command: String, exit_code: i32, inputs: Vec<Digest32>, outputs: Digest32, commit: Digest32,
    cargo_lock_sha256: Digest32, host: HostId, measured: Vec<(String, Ratio)>, n: u64, n_eff: Option<Ratio>,
    synthetic: bool, verdict: Verdict, kill_fired: Option<KillId>, bead: BeadId }
```

  `xtask gate record <GATE> -- <command>` writes the record from M0 (BD-007) and `fforest-verify::gates` re-validates
  every record written so far (BD-270). A record whose definition digest differs from the registry row, whose
  command did not run, or that lacks its arithmetic is rejected (exit 8); a `synthetic` record naming
  `Reconciliation` refuses FFOREST-REF-259 (exit 8). Records are content-addressed and exported to
  `docs/delivery/gates/`; no verdict is typed into a TOML file. GATE-REG-01 checks that each gate of a closed
  milestone has a `Pass` record or a `Fail` record with its kill, whose definition digest matches the registry;
  `Pending` and `Indeterminate` never close a milestone.

### 36.2 Re-running a gate

- **When.** Only for a registered reason: the bead that fixed a defect in the system under test or in the gate's
  harness. A re-run after a failure with no such bead is refused. Every run's record is kept.
- **Statistical gates.** Run 1 spends the registered α; run j ≥ 2 uses fresh worlds or draws at α/[(j − 1)j] (α/2,
  then α/6, …), restating the threshold and both pass probabilities before the run. Lifetime false-pass probability
  is at most 2α, and the record says so. Reusing α/[i(i + 1)] from run 1 would change registered first-run
  thresholds, which §0.5 forbids. The calibration gates run once at M1 as their own gate run and budget line, never
  under GATE-GYM-COST-01 (cost in §10.9). A re-run of GATE-CAL-02 (N = 2,000 null worlds, CP upper bound ≤ 0.05;
  DERIVATION, `planning/repro/appendix_d.py`):

  | Run | α | Pass if alarms ≤ | P(pass) at true rate 3.0% / 3.5% / 5.0% |
  |---|---|---|---|
  | 1 | 0.05 | 83 | 0.998 / 0.947 / 0.042 |
  | 2 | 0.025 | 80 | 0.995 / 0.897 / 0.020 |
  | 3 | 0.0083 | 76 | 0.982 / 0.788 / 0.006 |

- **Deterministic batteries** (known answers, planted exploits, red-team lists, registry checks such as GATE-REG-01
  and GATE-WEDGE-01) spend no α. A re-run uses fresh fixtures or a fresh attack instantiation, never the one that
  failed. A pass is stated per run and per fixture, never pooled; only fixtures drawn by seed from a registered
  generator carry a rate bound (App. D.6).

## 37. Kill criteria and fallbacks

A kill is a pre-committed change of plan: a trigger (gate result, count or date; armed as listed in §40) and the
fallback that becomes the plan of record. A fired kill is an ADR with its gate record; the fallback ships and the
original ambition is not quietly retried. Generated from the part registers.

| Kill | Trigger → fallback | Checked at | § |
|---|---|---|---|
| KILL-VALUE-1 | GATE-VALUE-01 futility (UB < $2.1/ac/yr) → claim narrows to operating cost and assurance | M2 | 2 |
| KILL-OPEX-1 | GATE-OPEX-01 95% lower bound on the mean cost ratio > 1 → no operating-cost claim | M3 | 2 |
| KILL-CLAIM-1 | Agents mishandle full claims → three-field card by default | M1 M3 | 7.6 |
| KILL-UNIT-1 | Unit refusals fail agent tasks → exact `units map` fix commands | M1 M3 | 8.7 |
| KILL-FCST-1 | No lane passes by M4 (the likelier outcome) → descriptive honesty loop only | M4 | 10.9 |
| KILL-FCST-2 | Thin pre-sale data → appraisal-conditional auction lane, or closed | M0 | 10.9 |
| KILL-CAL-1 | > 83 of 2,000 null worlds alarm on a real lane's calendar → re-specify support | M1 | 10.9 |
| KILL-LEDGER-1 | Segment files fail → per-cell journal with full-scan recovery | M0 M1 | 12.6 |
| KILL-DET-1 | Kernel not BitwisePortable → store outputs; DeterministicPerIsa | M1 | 12.6 |
| KILL-GEO-1 | GEO-01/02 unpassed by month 9 → oracle lane only, no area certification | M2 | 13.8 |
| KILL-GROW-LIFT | ORACLE-01 fails twice → FVS-SN-Surrogate@digest with the same ceilings; M-FIA primary | M0 | 14.8 |
| KILL-GROW-COST | W_request > 27.12 core-h: c_rec > 220 ns (M1), or GYM-COST-01 overrun (M2) → class compression | M1 M2 | 14.8 |
| KILL-GROW-FAMILY | No skill win over inflated single → one member per axis | M1 | 14.8 |
| KILL-FF-GROWTH | NULL-01 KILL or failed LIMBO retry → empirical yield-table family | M1 | 14.8 |
| KILL-GROW-CONTRAST | CONTRAST-01 < 0.75 → flip-margin decision support | M2 | 14.8 |
| KILL-REG-LEGAL | Misdisposition → compiler off for that family | M1 | 15.8 |
| KILL-SCHED-CHECK | False feasibility → family blocked from executable certificates | M2 | 16.8 |
| KILL-SCHED-SOLVE | fsci misses ≤ 5% gap at 250 blocks → ≤ 50-block MILP; heuristics; tile-Lagrangian bound | M2 | 16.8 |
| KILL-WOOD-1 | Bucking moves < $1/t → fixed sort table, DP as oracle | M3 | 17.13 |
| KILL-WOOD-2 | Southern cost prior misses delivered-only top-down check → elicited ASSUMED prior | M2 | 17.13 |
| KILL-MILL-1 | Kiln gate fails or no data → empirical envelope only | M3 | 18.13 |
| KILL-MILL-2 | No publicly bounded FS-3 mill card → synthetic analogs | M3 | 18.13 |
| KILL-MKT-1 | All families contradicted → exogenous price shocks with stress bounds | M1 | 19.13 |
| KILL-VAL-1 | < 5 matched comps in 3 yr → income corridors only | M4 | 20.12 |
| KILL-DEC-1 | GATE-DEC-01 fails → certified plans with hold/defer only | M2 | 26.12 |
| KILL-RISK-PHYS | contrast lane dies unless 0 sign inversions and ≥ 34/41 in band | M3 | 21.9 |
| KILL-RISK-BACKBONE | < 10 damaging landscape-years → declared dependence family | M2 | 21.9 |
| KILL-CARB-CFBRANCH | stored branches dropped if the gap is TOST-equivalent to 0 in ≥ 27/30 cases | M3 | 22.9 |
| KILL-OBL-1 | GATE-OBL-03 fails at M2 → read-only requirement mirror | M2 | 23.7 |
| KILL-FIELD-1 | no tenant field data under contract by M4 → no Shadow field lane | M4 | 24.7 |
| KILL-GYM-SEAL | Sealer fails → no receipts; scores unsealed | M0 M1 M2 M3 M4 | 27.20 |
| KILL-GYM-FAM | Flips > 50%, no pruning → family-conditional rankings only | M1 | 27.20 |
| KILL-GYM-1 | Feedback value < 2% → schedules plus hooks | M1 | 27.20 |
| KILL-GYM-2 | Regret SD ≥ 0.8 CRN SD → attribution only | M1 | 27.20 |
| KILL-GYM-3 | Reduced rung disagrees → rung-conditional claims | M2 | 27.20 |
| KILL-GYM-4 | Live beats artifact → descriptive live lane, capped | M1 | 27.20 |
| KILL-GYM-5 | League irreproducible → discovery only | M1 | 27.20 |
| KILL-GYM-6 | Members not materially distinct → one member plus tripwire | M1 | 27.20 |
| KILL-GYM-7 | Exploit recurs or POSCTL-01 fails → Workbench | M1 M2 | 27.20 |
| KILL-AUTH-MANDATE | No promotion in 12 months or no tenant → copilot only | M4 | 28.16 |
| KILL-AUTH-RATIFY | Review lower bound < 0.80 → no plan or mandate authority | M3 | 28.16 |
| KILL-AUTH-DEVIATE | > 10 re-ratifications/month → per-effect tokens for R2 | M2 | 28.16 |
| KILL-AUTH-DECOMP | Interaction > 25% or misranking → whole-chain only | M3 | 28.16 |
| KILL-SURF-ERGO | Full surface not better than bare → strip unearned features | M1 M3 | 29.12 |
| KILL-SUB-RUNTIME | crate on asupersync < 0.7 → process boundary | M0 | 30.11 |
| KILL-SUB-FSQL | FSQL-02 fails → Oracle conversion | M0 | 30.11 |
| KILL-SUB-CLOSURES | CI > 2× by M2 → fold closures | M2 | 30.11 |
| KILL-SUB-CARDS | packs unlanded → downstream | M2 | 32.13 |
| KILL-SUB-WORKER | worker fails → handbook surfaces | M2 | 32.13 |
| KILL-FA-BRIDGE | GATE-FA-01 fails twice → outbox | M4 | 34.3 |
| KILL-DATA-01 | TX FIA <20 counties/<200 pairs or TTPT >50% suppression x2 -> East-TX-only; pooled Gulf South FIA if TX FIA fails | M0 | 33.10 |
| KILL-DATA-02 | USFS restructuring halts FIADB/lag >24 mo -> frozen mirror + avail-time + Uncalibrated cap | M2 | 33.10 |
| KILL-DATA-03 | Licence revocation or re-identification -> quarantine, tombstone, synthetic fallback | M0 M2 | 33.10 |

## 38. Pre-mortem and risk register

### 38.1 Pre-mortem: "It is 2029 and FrankenForestry failed. Why?"

Twelve causes were named. Nine are standing risks, tracked as their §38.2 row: PM-2 = RISK-09, PM-4 = RISK-07 and
RISK-08, PM-5 = RISK-14, PM-6 = RISK-03, PM-7 = RISK-02, PM-8 = RISK-01, PM-10 = RISK-05 and RISK-06, PM-11 = RISK-04,
PM-12 = RISK-13. The other three:

| PM | Cause | Earliest signal | Countermeasure in this plan |
|---|---|---|---|
| PM-1 | Breadth: M0 never closed because off-wedge subsystems were started | M2–M3: crates outside the milestone allowlist; M0 gates still open | Milestone-locked allowlists in CI (GATE-SCOPE-01); M0 freeze at the end of month 3 |
| PM-3 | GIS sinkhole: pure-Rust geospatial work ate the schedule | M3: Landbase still not compiled from real data | Geometry off the M0 gate; oracle lane (external preprocessing, marked Transferred) by month 3 (§13) |
| PM-9 | The authority model was bypassed by file or key access | Any GATE-AUTH or GATE-SEAL success | Separate OS users for authority and sealer; public-key roots; no agent-readable key (§28, §35.3) |

### 38.2 Risk register

Watched every milestone; likelihood and impact (H/M/L) are the lead's judgement (DESIGN), and each response is
pre-committed, usually a §37 fallback.

| Risk | What could go wrong | L | I | Trigger | Pre-committed response | Section |
|---|---|---|---|---|---|---|
| RISK-01 | Treatment response (thinning, fertilization, herbicide, genetics) has no free calibration data, so silvicultural contrasts never certify | H | H | GATE-GROW-CONTRAST-01 < 0.75 at M2 | KILL-GROW-CONTRAST; response families stay misspecification axes | §14, §15 |
| RISK-02 | Value headroom over a competent operator is modest: robust central ≈ $8.6/ac/yr (C040), of which the gym models about $2.1 (§2) | H | M | GATE-VALUE-01 futility at M2 | KILL-VALUE-1 (BET-6); the operating-cost claim rests on GATE-OPEX-01 (BET-8) | §1.4, §2, §20 |
| RISK-03 | Real-world skill claims arrive slowly: aggregate Southern stumpage never powers within 24 months | H | M | A TTPT issue > 88 days late, or < 5 Southern release epochs at M12 (PM-6; C100) | Report descriptively. Auction and FIA-panel lanes carry the skill gates (GATE-FCST-03). KILL-FCST-1 by M4 | §10, §33.9 |
| RISK-04 | The licence rider's application to agent-operated gym use is unresolved | M | H | No owner decision by the end of month 3 (OPEN-SUB-RIDER; never an M0 gate) | The §30.7 OPEN-SUB-RIDER default holds (unmodified rider, allowlisted targets only); `doctor` reports it | §30, App. F |
| RISK-05 | Upstream pace: FrankenSim card packs, fsqlite on asupersync 0.7, fsci MILP bounds and FA forestry units land late or never | M | M | A UA ask unlanded after 2 × 12 weeks | Each ask's "until it lands" path ships: downstream cards, a separate ingest closure, ≤ 50-block MILP, money-only FA legs (KILL-SUB-*) | §30, §32, §34 |
| RISK-06 | asupersync 0.7 API churn breaks the runtime admission | M | M | Two pin bumps in a quarter breaking GATE-SUB-01 | One owner crate. Kernels never see `Cx`. Pin policy P-1…P-6 limits the blast radius to `fforest-runtime` | §30 |
| RISK-07 | Federal data disruption: FIADB releases slow or stop, LANDFIRE or LCMS cadence changes | M | H | FIADB lag > 24 months, or a mirror fails GATE-DATA-02 | KILL-DATA-02; the Week-1 mirrors exist for this | §33 |
| RISK-08 | A confidentiality breach: de-fuzzed FIA plot coordinates, TPO mill data or parcel PII leak (7 U.S.C. § 2276, 16 U.S.C. § 1642(e) [U]) | L | H | Any GATE-DATA-01 or GATE-LEAK-01 failure, or a fuzzed-coordinate join | Covariates coarser than the fuzz; KILL-DATA-03 | §33.6, §28.11 |
| RISK-09 | Agents reward-hack the gym: they learn the simulator, not forestry | M | H | A promoted policy collapses under one added misspecification class, or a PX fixture passes | Misspecification family, seeded exploit fixtures each milestone, random-walk controls, α-spending; KILL-GYM-7 | §27 |
| RISK-10 | Sealed truth leaks to the agent account (file, cache, timing or refusal metadata) | L | H | Any GATE-SEAL-01 or GATE-LEAK-01 success | KILL-GYM-SEAL; separate OS user, receipts only | §27.7, §35.3 |
| RISK-11 | Compute cost: confirmation at joint power exceeds budget at FS-1 scale | M | M | GATE-GYM-COST-01 fails (§27.20) | KILL-GROW-COST; one task per replicate | §14.8, §27.14 |
| RISK-12 | LLM-in-the-loop evaluation is unaffordable (§1.3, C048) | H | M | Any proposal to score agents step by step | The scored unit is a frozen `PolicyArtifact`. A live lane is descriptive and capped (KILL-GYM-4) | §27.3 |
| RISK-13 | Owner bandwidth: ratification, signature acts and gate review queue up | M | M | Plan-of-record queue > 2 weeks, > 10 re-ratifications a month, or ratifiers rubber-stamp (GATE-REVIEW-01) | One-screen DecisionCards. KILL-AUTH-RATIFY; KILL-AUTH-DEVIATE: per-effect tokens for R2. Mandates only where the arithmetic closes (D-13) | §26, §28 |
| RISK-14 | Process records overstate progress (mining lesson L5): gates "pass" without records, beads close in bulk | M | H | A gate cited as passed with no record or no stated pass probability, or bulk close reasons | The §6 L5 controls, with GATE-REG-01 in both directions | §0.4, §36 |
| RISK-15 | Regulatory and protocol editions change under a running plan (CAR, state FPAs, BC FRPA) | M | M | A rule edition published after a plan is ratified | Rule editions are typed; mixed editions are refused. Obligations go `Stale`, never silently `Satisfied` | §22, §23 |
| RISK-16 | Real-world actuation causes harm: a wrong effect is executed, or an uncertain send is resent | L | H | Any unreconciled `Unknown` send, or an effect outside its mandate | Real stays closed until the signature primitive and the separation proof exist. Exit 9 forbids blind retry. Signature acts are per effect | §28 |

## 39. OPEN register and the decision rule

### 39.1 The decision rule

Every OPEN item has an owner who can decide it, a deadline expressed as a milestone or the gate it blocks, a
fail-closed default that applies until it is decided, and the evidence that would decide it. An OPEN item past its
deadline is escalated at the next milestone review; its default stays in force and the plan records that the
default, not a decision, governs. Nothing is decided by silence.

### 39.2 Owner decisions needed first

These are the OPEN items that only the owner can decide and whose default constrains M0 or M1. All other OPEN items
are decided by evidence at the gate they block (§39.3).

| Item | Decision | Due | Default until decided | What it blocks if left open |
|---|---|---|---|---|
| OPEN-SUB-RIDER (D-14) | How the licence rider applies to an agent-operated gym and to distribution | M0 (end of month 3), not an exit gate | Rider unmodified; releases only to allowlisted targets (`registries/distribution_targets.toml`, empty by default; FFOREST-REF-269) | Any external distribution; nothing internal |
| ADR-NAME-01 | Confirm `fforest-*`, `fforest`, `FFOREST-REF-nnn` (crates.io: `fforest`, `fforest-core` free on 2026-11-28) | M0, week 1 | Names as in §6.1 | Crate publication only |
| ADR-WEDGE-01 | Confirm the wedge: `Analog-SabinePine-01`, a 10–25k ac East TX / W. LA basket | M0, week 2 | As stated in §5.2 | WP-10 world spec |
| Host setup | Run the one-time script that creates the `fforest-sealer` and `fforest-authd` OS users | M0, month 2 | No receipts; GATE-SEAL-01 cannot run | GATE-SEAL-01's M0 run (BD-087) and every receipt |
| OPEN-AUTH-8 | Name the root humans for a one-owner deployment | M2 | Owner is the sole root; dual-control classes unavailable | Dual-control effect classes in Shadow |
| OPEN-FCST-1 / OPEN-AUTH-10 | External witness for anchoring | M0 (interim), M2 (final) | Git-anchor witness, operator-held signed remote | Shadow and Real anchoring |
| OPEN-GYM-2 | Discount rate per task (OPEN-GYM-1, the promotion rule, is the gym lead's: `MinimaxVsStatusQuo`, `WeightedFamily` off) | M1 | 5% real effective; ranks also at ±1 point | First confirmation receipt |
| OPEN-THESIS-1 | Success threshold for "massive" and ratification of the loss order (C024, C041) | M1, before GATE-VALUE-01's definition freezes | No success claim; GATE-VALUE-01 reports its lower bound against $0 only | Thesis wording at M2 |
| OPEN-THESIS-2 | Management cost per acre from REIT/TIMO 10-K G&A and the functions it covers: GATE-OPEX-01's benchmark (§1.4; C040) | M1 | Overhead is not ranked first; no operating-cost claim | GATE-OPEX-01 (M3) |
| OPEN-WOOD-1 (D-12) | Which Shadow tenant supplies MVC-2 quotes, slots and crews | M2 | Fixed prices and shocks; no executable offer machinery | GATE-WOOD-05, quote-book pricing |
| OPEN-FIELD-2 | The tenant field-data agreement | M3 | No Shadow field lane | GATE-FIELD-01…03 on tenant data |
| OPEN-AUTH-11 | Tenant data agreement (M2); pilot authorization (after M4) | M2 | Synthetic Shadow only (§28.4); no L1/L2 rungs | A real-tenant Shadow, the pilot and its standing mandates |
| OPEN-OBL-3 | Which acts statute requires a human to sign, per jurisdiction | M2 | Every unregistered act requires a human signature (§23.7) | Mandates over those acts |
| OPEN-DATA-8 | Fund and admit independent private MVC-2 metrology (L4) | M2 | L3 on public MVC-0/1; no T4 intake (§33.11) | Private-metrology calibration |
| OPEN-ENV-1 | A seventh no-claim flag for appraisal opinions | M2 | Word ban plus the §20 no-claim statement | Appraisal-grade wording |

### 39.3 Index of OPEN items by section

Generated from the part registers by `planning/tools/gen_registers.py`: every OPEN id under its owning section,
whose OPEN subsection gives the question, owner, deadline and fail-closed default (§39.1). `assemble_plan.py` warns
on a register row with no default.

§1.4 OPEN-THESIS-1, OPEN-THESIS-2; §7.6 OPEN-CLAIM-1, OPEN-CLAIM-2; §8.7 OPEN-UNIT-1, OPEN-UNIT-2, OPEN-MONEY-1; §9.6
OPEN-SUP-1; §10.9 OPEN-FCST-1…4; §11.5 OPEN-ENV-1; §12.6 OPEN-LEDGER-1, OPEN-DET-1; §13.9 OPEN-GEO-TIFF, OPEN-LB-1…7;
§14.9 OPEN-GROW-1…17; §15.9 OPEN-REG-1…3; §16.9 OPEN-SCHED-1…4; §17.14 OPEN-WOOD-1…6; §18.14 OPEN-MILL-1…4; §19.14
OPEN-MKT-1…4; §20.13 OPEN-VAL-1…3; §26.13 OPEN-DEC-1…3; §21.10 OPEN-RISK-1…8; §22.9 OPEN-CARB-1…5; §23.7 OPEN-OBL-1…4;
§24.7 OPEN-FIELD-1…3; §25.7 OPEN-ACCT-1…6; §27.21 OPEN-GYM-1…15; §28.17 OPEN-AUTH-1…3, OPEN-AUTH-5…8, OPEN-AUTH-10,
OPEN-AUTH-11; §29.13 OPEN-SURF-1…3; §27.3 OPEN-B5-2; §30.12 OPEN-SUB-RIDER, OPEN-SUB-ED25519, OPEN-SUB-FK; §31.11
OPEN-SCOPE-1; §32.14 OPEN-FSIM-CARDDATA, OPEN-FSIM-EMC, OPEN-CARD-STD; §34.3 OPEN-FA-1, OPEN-FA-2; §33.11
OPEN-DATA-1…10.

# PART VII — MILESTONES, WORK PACKAGES AND BEADS

## 40. Milestones

### 40.1 Rules that apply to every milestone

- **Calendar (DESIGN).** M0 runs over months 0–3 and closes at the end of month 3; M1 closes at month 6, M2 at
  month 12, M3 at month 18, M4 at month 24. The dates are the plan; the exit gates are the contract.
- **A milestone closes only by gate records.** Each exit gate below is defined in `registries/gates.toml`
  (FMT-GATE-1) and closes with a `GateMeasurementRecord` in the ledger (FMT-GATEREC-1, §36.1). GATE-REG-01 checks both
  directions: every gate named here has a record, and every record names a defined gate. A gate with no record is
  open, whatever the prose says.
- **Every milestone has an exit bead above its gates.** BD-330 closes M0, BD-349 M1, BD-348 M2, BD-499 M3 and BD-529
  M4. Each exit gate has one bead that runs it and files its record; that bead is an ancestor of its milestone's
  exit bead and of no earlier one (`planning/beads/gen_beads.py` exits 4 otherwise). An exit bead may depend on that
  internal bead. A bead under no exit bead is listed in §41.1's graph facts and must say by its title which gate
  pass it is conditional on.
- **A failed gate executes its kill; it never silently slips.** When an exit gate fails, one of two things happens.
  - Its named kill (§37) fires, the fallback becomes the plan of record, and the milestone closes on the fallback.
  - Or the owner records an ADR that moves the date, giving the reason and the new evidence expected.
  -  A gate is never re-run until it passes; a re-run follows §36.2 (registered reason, tighter threshold, every
    record kept).
  - Each milestone's kill list is generated from one arming map (`planning/tools/assemble_plan.py`): the gate, count
    or date that arms each kill. §37 gives trigger and fallback.
- **Claims are capped by milestone.** §40.7 is generated into `registries/claim_ceiling.toml`, one row per claim ×
  milestone × condition gate, and every report, card and receipt is checked against it at render time (G-CEIL-1).
  A claim above the active ceiling, or one whose condition gate has no PASS record, refuses FFOREST-REF-492
  ClaimAboveCeiling (exit 3, §11.5). The word ban, FFOREST-REF-491 NoClaimWording, is a separate guard.
-  **"Implemented" means the seven-part definition (§0.4).** A bead closes only with its own evidence, which
  `xtask check-close-reasons` checks (§0.4, lesson L5).
- **Allowlists move with milestones.** Crates, directories and verbs not unlocked for the current milestone fail
  GATE-SCOPE-01 (§31). Unlocks happen only at a milestone close, recorded as an ADR.

### 40.2 M0 — Foundations (months 0–3)

**Purpose.** The machinery refuses correctly before it models any forest. The public-data mirrors exist. The clocks
that only calendar time can fill are started.

**Deliverables.**
- The workspace with every `xtask` check wired from commit 1 (WP-00).
- `fforest-core` and `fforest-claim` with their API frozen (WP-01).
- The ledger, the runtime admission of asupersync `=0.7.0` with one package id, and the sealer under its own OS user
  (WP-02).
- The Week-1 raw capture of at-risk federal downloads (BD-115, week 1), then the mirrors in CAS behind the licence
  and confidentiality firewall (BD-114, WP-03).
- Landbase types, with the oracle-lane Landbase built by external preprocessing by month 3 (WP-04).
- The M-FVS-SN lift with oracle parity (WP-05).
- Wood-card grammar and law-analogue known answers (WP-14).

**Exit gates.**

| Area | Gates |
|---|---|
| Discipline | GATE-REG-01, GATE-SCOPE-01, GATE-LAYER-01, GATE-CONTRACT-01, GATE-LIFT-01 (its L-05 row is M1 and its L-07 row M2, §31.10), GATE-SUB-01, GATE-SUB-02 (first quarterly sibling-drift record, §30.11) |
| Epistemic core | GATE-CLAIM-01, GATE-UNIT-01, GATE-TIME-01, GATE-LEDGER-01, GATE-ANCHOR-01 |
| Honesty loop | GATE-FCST-01: the clock starts; ≥ 3 lane families, the auction lane among them, registered with baselines, witnessed, 0 late (§10.9) |
| Sealed truth | GATE-SEAL-01, first run; it is re-run at every later milestone |
| Growth | GATE-GROW-ORACLE-01, GATE-GROW-RECOVER-01, GATE-GROW-SBC-01, GATE-GROW-COST-01a |
| Data | GATE-DATA-01, GATE-DATA-02, GATE-WEDGE-01, GATE-INT-FSQL-02 |
| Cards | GATE-CARD-01a |
| Accounting boundary | GATE-FA-02: FA is never linked as a library; the subprocess boundary is checked from commit 1 |

**Owner decisions due by the end of month 3:** the M0 rows of §39.2 (OPEN-SUB-RIDER never gates the M0 exit).

**Kills checked at the M0 close.**
§37 lists them (column "Checked at" = M0).

### 40.3 M1 — The wedge closes its loop (month 6)

**Purpose.** `Analog-SabinePine-01` runs end to end. A fresh agent can ask for a sealed confirmation of a contingent
thinning or rotation policy against the baseline slate across the misspecification family and receive an honest
receipt. Exact known answers and planted exploits gate that receipt. M1 decides BET-1, BET-2 and BET-3 (§2).

**Deliverables.**
- The MVC-0 Landbase for a 10–25k ac East Texas / West Louisiana basket, through both the oracle and the compiler
  lanes (WP-04).
- Seeded stand belief, M-FIA, and the held-out skill gate (WP-05).
- Three to five synthetic mills with haul, three products and three contract forms. Layer-2 market response families
  are admitted as world conditions from month 6 (WP-06; GATE-MKT-03).
- The environment kernel F-1…F-15, sealed worlds, baselines B0–B7, and the confirmation protocol with α-spending
  (WP-07).
- Testpit, scores, monitors and the forecast registry (WP-08).
- Generated verbs, the envelope, robot-docs and the GATE-AGENT-01 battery (WP-09).
- The integration in WP-10. Its exit bead BD-349 is the M1 exit.

**Exit gates.**

| Area | Gates |
|---|---|
| Epistemic core | GATE-CLAIM-02, GATE-SUP-01, GATE-DET-01, GATE-CAL-01, GATE-CAL-02, GATE-ORACLE-01 |
| Honesty loop | GATE-FCST-02: one wedge state's full FIA panel registered before publication |
| Landbase | GATE-DATA-03 on the oracle-lane Landbase (Transferred); GATE-LIFT-01's L-05 row (`fforest-geo` predicates) |
| Growth | GATE-GROW-COST-01b, GATE-GROW-HOLDOUT-01, GATE-GROW-SKILL-01, GATE-GROW-NULL-01, GATE-GROW-RECON-01, GATE-GROW-ROLL-01, GATE-GROW-FIAEST-01 (FIA estimation parity, §14.8), GATE-REG-SEARCH-01 (regime search, §15.8) |
| Silviculture | GATE-REG-KA-01 (needs the value module, so M1, not M0), GATE-REG-LEGAL-01 |
| Woodflow and value | GATE-WOOD-01, GATE-VAL-01, GATE-MKT-03 |
| Gym | GATE-SEAL-01, GATE-GYM-KA-01, GATE-GYM-PX-01, GATE-GYM-FAM-01, GATE-GYM-FOIL-01, GATE-GYM-POWER-01, GATE-GYM-PAIR-01, GATE-GYM-BASE-01, GATE-GYM-TV-01, GATE-GYM-SURR-01, GATE-GYM-RESTORE-01, GATE-GYM-NULL-01, GATE-GYM-POSCTL-01 (positive control, §27.20) |
| Agent surface | GATE-AGENT-01, GATE-PARITY-01, GATE-ENV-01 |

**Geometry grace.** GATE-GEO-01, -02, -03 and GATE-LB-04 are M2 exit gates, due at month 9: M1 closes on the
oracle-lane Landbase (Transferred), and no area certification is claimed until they pass. KILL-GEO-1 is checked at
month 9 (§40.4).

**Kills checked at the M1 close.**
§37 lists them (column "Checked at" = M1).

### 40.4 M2 — FS-1 at scale, authority and the first campaign (month 12)

**Purpose.**
- FS-1 at 100,000 acres, with catastrophe, mill coupling and obligations.
- The authority daemon and the Shadow world.
- The first prospective forecast campaign registered and scoring.

**Crate unlocks at the M1 close (ADR; spine §S9; §31.4).** Fourteen crates in two waves, because opening all at once
trips the GATE-SCOPE-01 alarm of 8 (DESIGN; the M1-close ADR lists both waves):
- Wave 1, at the M1 close: the WP-11 kernels and the authority path, schedule (after the D-11 fsci probe), mill,
  hazard, obligations, authd, effects, and authz (split from `fforest-core::authz`).
- Wave 2, by month 9: field, mcp, and the module splits cards and belief (from `fforest-growth`), woodflow and value
  (from `fforest-market`) and score (from `fforest-verify::scores`). A split moves code behind the same contract and
  adds no behaviour, so the M1 woodflow, value and card gates run on the modules.

**Deliverables.**
- WP-11: scheduling with ≤ 250-block solves and verified bounds, mills, hazard and obligations.
- WP-12: authority, effects, field and the Shadow world, plus the MCP sidecar.
- WP-13: the first campaign. Its streams are auction bids, FIA panels and annual disturbance.
- WP-14: the FrankenSim worker and GATE-CARD-01b.

**Exit gates.**

| Area | Gates |
|---|---|
| Growth and schedule | GATE-GROW-CONTRAST-01, GATE-GROW-VOI-01 (VOI engine against exact EVSI, §14.8), GATE-LIFT-01's L-07 row (the knowledge-gradient lift, §31.7), GATE-SCHED-CHECK-01, GATE-SCHED-SOLVE-01, GATE-SCHED-YIELD-01 (sustained-yield bracket, §16.8) (months 9–12; the D-11 fsci probe runs first) |
| Landbase (month 9) | GATE-GEO-01, GATE-GEO-02, GATE-GEO-03, GATE-LB-04 (the §40.3 grace) |
| Mills | GATE-MILL-01, GATE-MILL-03 |
| Decisions | GATE-DEC-01 (months 9–12), GATE-DEC-02, GATE-DEC-03 |
| Gym | GATE-GYM-COST-01, GATE-GYM-PX-01 (re-run with the M2 fixtures), GATE-SEAL-01 (re-run), GATE-GYM-POSCTL-01 (re-run on FS-1) |
| Authority | GATE-AUTH-01, GATE-AUTH-02, GATE-EFFECT-01, GATE-LEAK-01, GATE-SCORE-01 |
| Cards and worker | GATE-CARD-01b, GATE-WORKER-01 |
| Data and value | GATE-DATA-04, GATE-VALUE-01 (§2), GATE-LIVE-01 (the first prospective scoring report, §33.10) |
| Hazard and obligations | GATE-RISK-TAIL-01, GATE-RISK-BACKBONE-01, GATE-RISK-ABS-01 (§21); GATE-OBL-01, GATE-OBL-02, GATE-OBL-03 (§23). GATE-FIELD-04 is an alias of GATE-EFFECT-01 |

**Not M2 exit gates.** GATE-MILL-02 is M3 (held-out kiln charges, OPEN-MILL-1). GATE-REVIEW-01's battery is
committed here; the gate runs in Sim at M3 (§28.16). GATE-FSIM-01, the simbridge admission, is M4 at the earliest
(§32.13).

**Kills checked at the M2 close.**
§37 lists them (column "Checked at" = M2).

### 40.5 M3 — FS-2 spatial lane and carbon (month 18)

**Purpose.** The PNW and coastal BC Douglas-fir–western hemlock lane runs on steep ground with a spatial schedule.
Counterfactual carbon renders under CAR U.S. Forest Protocol v5.1.

**Deliverables.** WP-15: the FS-2 Landbase with no schema change (BET-GROW-6), the carbon renderer with its
registered business-as-usual reference policy per task (OPEN-GYM-14), and paired counterfactual branches.

**Exit gates.**
-  GATE-FCST-03 (§10.9): the BCTS + WA DNR auction lane's registered process reaches its n_req in n_eff at i = 1. M3
  holds only if all four §10.9 conditions hold; past M4 KILL-FCST-1 fires, and it is the likelier outcome. M4
  re-checks the record's independent-resolution count (§40.6).
- GATE-WOOD-02 and GATE-MILL-02 (kiln; OPEN-MILL-1).
- GATE-REVIEW-01, exercised in Sim (§28.16). It must pass before any Real T3 mandate or plan line.
- GATE-AGENT-01 and GATE-PARITY-01, re-run on the M3 surface.
- GATE-CARB-01, GATE-CARB-02 and GATE-CARB-03 (§22).
- GATE-SOV-01 (§23), for the BC lane's sovereign data.
- GATE-FIELD-01, GATE-FIELD-02 and GATE-FIELD-03 (§24); harvester and telematics formats need a tenant (OPEN-FIELD-2).
- GATE-OPEX-01 (§2, BET-8), on ≥ 12 weeks of FS-1 Shadow operation from M2.
- GATE-SEAL-01, re-run.

**Kills checked at the M3 close.**
§37 lists them (column "Checked at" = M3).

### 40.6 M4 — FS-3 company tier and the FA bridge (month 24)

**Purpose.** The company tier runs acquisitions, dispositions, HBU, financing and after-tax scoring through the
accounting pack (`fa --json`).

**Deliverables.** WP-16.

**Exit gates.**
- GATE-VAL-02 and GATE-FA-01.
- GATE-FA-03, GATE-ACCT-01 and GATE-ACCT-02 (§25). GATE-DEC-04 is an alias of GATE-ACCT-02: one run, one record.
- GATE-MKT-02 (BD-526), the market-side re-check of GATE-FCST-03's resolution count.
- GATE-MKT-01, as a registered descriptive monitor. It may report skill only if n_eff ≥ n_req; otherwise the output
  is "not powered".
- GATE-LIVE-01, re-run as the M4 prospective scoring and power report (§33.10), a separate record from M2's.
- GATE-SEAL-01, re-run.

**Kills checked at the M4 close.**
§37 lists them (column "Checked at" = M4).

### 40.7 Claim ceiling by milestone

Each milestone may claim its column and nothing more; policy and growth claims are family-conditional and
analog-world only, and carry their receipt digest.

| Claim | M0 | M1 | M2 | M3 | M4 |
|---|---|---|---|---|---|
| Refusals fire on planted inputs; mirrors complete and hash-verified; the FVS lift reproduces FVS | yes | yes | yes | yes | yes |
| Known answers exact (KA-1a, KA-2…KA-12; regime, value and woodflow KAs; mill KAs from M2, GATE-MILL-01 and -03) | partial | yes | yes | yes | yes |
| Policy beats slate across family F at α_i (analog world, receipt) | no | wedge | FS-1 | FS-1, FS-2 | all |
| Held-out growth skill (FIA remeasurements) | no | wedge region | FS-1 region | + PNW | + PNW |
| Robust-class headroom over the strong slate (modelled levers, §2; never against "never thin", C042) | no | no | if GATE-VALUE-01 | if GATE-VALUE-01 | if GATE-VALUE-01 |
| Value against a weak family-owner baseline (`fs1-value-nipf`; labelled, never robust headroom) | no | no | FS-1, with its receipt | FS-1, with its receipt | FS-1, with its receipt |
| Operating cost per acre below the OPEN-THESIS-2 benchmark (FS-1 Shadow, BET-8) | no | no | no | if GATE-OPEX-01 | if GATE-OPEX-01 |
| Authority red-team results; registered forecast counts per stream | no | no | yes | yes | yes |
| Real-world forecast skill | no | no | no | auction lane if GATE-FCST-03 | streams with n_eff ≥ n_req |
| Southern aggregate stumpage | no | no | descriptive if GATE-LIVE-01 | descriptive if GATE-LIVE-01 | descriptive (PM-6); skill only if n_eff ≥ n_req |
| Carbon typed World, Contract or Counterfactual; a Counterfactual is `NotCalibratable` in Real, never verified | no | no | no | yes | yes |
| After-tax scores computed by FA | no | no | no | no | yes |
| Authority: a mandate executes in Real | no | no | no | a GATE-PROMOTE-<class> pilot, once INV-AUTH-16 holds and GATE-REVIEW-01 passed | classes with GATE-PROMOTE-<class> |
| The six no-claim flags (`carbon_verification_claim` among them) | false | false | false | false | false |

### 40.8 Clocks that start in month 0

Some evidence can only be bought with calendar time, so these clocks start at once (GATE-FCST-01). A forecast not
registered before its resolution can never be scored.
- The FIA panel lane: each state's next evaluation is registered before publication.
- The auction lane: WA DNR trust sales and BCTS tenders from week 2, through an owner-run bootstrap registrar
  outside every Cargo graph (BD-116) whose witnessed lines the forecast registry imports (BD-289).
- The TTPT monitor: bimonthly, descriptive.
- The annual disturbance lanes: MTBS, NBAC and IDS.
- The FA and FrankenSim upstream asks, which run on their own release cadence (UA-*).

## 41. Work packages

### 41.1 Work-package map

`planning/beads/gen_beads.py` derives the "Depends on" column from the bead edges, and `assemble_plan.py` counts
each package's beads by milestone: a bead's milestone is the earliest exit bead (§40.1) it sits under. The table is
regenerated with §42 and never edited by hand. Two packages may each list the other: the column summarizes bead
edges, and a package's later gate runs can use another package's exit while that package uses this one's interface
beads (WP-01's M1 gate runs BD-056 and BD-057 need the WP-04 and WP-07 exits; WP-04's Landbase types need BD-044).
The bead graph itself is acyclic.

**Graph facts (computed by `planning/beads/gen_beads.py`).**
- 503 beads; 1475 dependency edges; 0 cycles; 0 unknown dependencies.
- Milestone closure: 124 exit-gate runs (`gate_beads.tsv`) match §40's exit-gate lists; each run bead is under its milestone's exit bead (BD-330, BD-349, BD-348, BD-499, BD-529) and under no earlier one.
- Root beads (no dependencies): BD-001, BD-115.
- Longest dependency chain: 79 beads, BD-001 → … → BD-529 (`python3 -I planning/repro/critical_path.py` prints it).

| WP | Title | Beads by milestone (exit ancestry) | Depends on (derived from bead edges) | Beads |
|---|---|---|---|---|
| WP-00 | Workspace, registries and discipline | M0 29 | — | 29 |
| WP-01 | Core types: ids, units, time, money, refusals, claims | M0 27 · M1 2 | WP-00, WP-04, WP-07, WP-14 | 29 |
| WP-02 | Ledger, runtime admission and the sealer | M0 28 · M1 1 · M2 1 | WP-00, WP-01, WP-07, WP-14 | 30 |
| WP-03 | Public-data lane and Week-1 mirrors | M0 28 · M1 1 · M2 1 | WP-00, WP-01, WP-02, WP-04, WP-05 | 30 |
| WP-04 | Landbase: oracle lane, then compiler | M0 12 · M1 7 · M2 6 | WP-00, WP-01, WP-03, WP-09 | 25 |
| WP-05 | Forest state, growth families and inventory belief | M0 15 · M1 23 · M2 2 | WP-00, WP-01, WP-02, WP-03, WP-04, WP-06, WP-08, WP-09, WP-14 | 40 |
| WP-06 | Woodflow, wood-basket market and value | M1 20 · M2 16 · M3 4 | WP-00, WP-01, WP-02, WP-03, WP-04, WP-05, WP-07, WP-08, WP-09, WP-10, WP-11, WP-12, WP-14 | 40 |
| WP-07 | Gym kernel, sealed worlds, baselines and confirmation | M1 31 · M2 6 | WP-00, WP-01, WP-02, WP-04, WP-05, WP-06, WP-08, WP-09, WP-11, WP-14 | 37 |
| WP-08 | Verification: testpit, scores, monitors, forecast registry | M0 9 · M1 19 | WP-01, WP-02, WP-03, WP-05, WP-07, WP-14 | 28 |
| WP-09 | Agent surface: verbs, envelope, CLI, robot-docs | M1 18 | WP-00, WP-01, WP-02 | 18 |
| WP-10 | Wedge integration: Analog-SabinePine-01 | M0 2 · M1 17 · M2 1 | WP-00, WP-01, WP-02, WP-03, WP-04, WP-05, WP-06, WP-07, WP-08, WP-09, WP-11, WP-12, WP-13, WP-14, WP-16 | 20 |
| WP-11 | FS-1 at scale: scheduling, mills, hazard, obligations | M2 38 · M3 2 | WP-00, WP-02, WP-03, WP-04, WP-05, WP-06, WP-07, WP-08, WP-09, WP-10, WP-12, WP-14 | 40 |
| WP-12 | Authority, effects, field and Shadow world | M2 25 · M3 3 | WP-00, WP-01, WP-02, WP-03, WP-07, WP-09, WP-10, WP-11 | 28 |
| WP-13 | Honesty loop: first prospective forecast campaign | M2 18 · M4 1 | WP-03, WP-05, WP-06, WP-08, WP-09, WP-10 | 19 |
| WP-14 | FrankenSim and matdb program | M0 12 · M1 1 · M2 16 · M3 1 | WP-00, WP-01 | 30 |
| WP-15 | FS-2 spatial lane and carbon | M3 30 | WP-01, WP-02, WP-03, WP-04, WP-05, WP-06, WP-07, WP-08, WP-09, WP-10, WP-11, WP-12, WP-13, WP-14 | 30 |
| WP-16 | FS-3 company tier, capital and the FA bridge | M0 1 · M4 29 | WP-00, WP-01, WP-02, WP-06, WP-07, WP-08, WP-11, WP-12, WP-13, WP-15 | 30 |

### 41.2 How the packages fit together

**Critical path (DERIVATION; generated from the bead graph by the rule of `planning/repro/critical_path.py`).**

Longest chains in work beads (exit and aggregate beads excluded), and the day each closes at 3 agent-days per bead: M0
24 (day 72), M1 46 (day 138), M2 57 (day 171), M3 61 (day 183), M4 69 (day 207). The M0 chain runs WP-00 → WP-14 →
WP-01 → WP-02 → WP-10; BD-030 (`fforest-core::ids`) closes about day 27.

1. **One edge rule.** A bead depends on the beads whose outputs it uses. Across packages that bead must be the
   package's exit bead or a named interface bead in `planning/beads/README.md`; `gen_beads.py` warns on any other
   cross-package edge, and only a milestone exit bead (§40.1) is exempt. So `fforest-core::ids` (BD-030) needs only
   the
   CI entry and the hash lift (BD-021, BD-440; a lift needs `lifts.toml` with `xtask check-lifts`, BD-017), not the
   WP-00 exit, and the forecast registry needs the claim codec, ledger cells and author principals (BD-044, BD-062,
   BD-065), not the sealer's GATE-SEAL-01 record or the owner's host setup; §42 gives every other edge.
2. WP-03 starts once the WP-00 exit and BD-030 close, WP-04 once BD-021 and BD-044 do; only the raw capture
   (BD-115) and the bootstrap registrar (BD-116) run in weeks 1–2. The oracle-lane Landbase is due by month 3.
3. WP-05 through WP-09 then run in parallel on the frozen core API. They meet only at exit beads and at the named
   interface beads of `planning/beads/README.md`.
4. WP-10 integrates the wedge; its exit bead BD-349 is the M1 exit.
5. The rest of WP-14 runs alongside from M0 to M2, because FrankenSim's upstream review sets its own pace.

**Parallelism rules.**
- No more than 8 crates under active change after M1. The GATE-SCOPE-01 WIP alarm enforces this.
- Cross-package edges follow item 1; a new interface bead is added to `planning/beads/README.md` by the lead.

**Staffing assumption (DESIGN).** An agent swarm with one human owner. The owner's time is spent on the decisions in
§40.2–§40.6, on signature acts and on reviewing gate records. No bead requires the owner to write code.

### 41.3 What each package hands to the next

| From | To | Interface (frozen at the exit bead) |
|---|---|---|
| WP-01 | all | `Claim`, units and bases, `ForestTime`, money, refusal registry types, `KernelCtl` |
| WP-02 | WP-07, WP-08, WP-12 | CAS and cell API, runtime admission, the sealer protocol (BD-080) |
| WP-03 | WP-04, WP-05, WP-13 | Mirrored snapshots by digest, licence tier and confidentiality labels |
| WP-04 | WP-05, WP-06, WP-07 | Sealed Landbase artifact (coordinate-free) |
| WP-05 | WP-06, WP-07 | `BeliefSpec`, realization sets, growth-family members with validity boxes |
| WP-06 | WP-07 | Woodflow and value kernels, market world conditions |
| WP-07 | WP-09, WP-10 | `ConfirmationRequest` → receipt, baselines, the KA and PX fixtures |
| WP-08 | WP-10, WP-13 | Forecast registry, scores, monitors, gate-record validation (`fforest-verify::gates`); WP-13's settlement calls WP-08's scorer, never a second one |
| WP-09 | WP-10, WP-12 | Generated verbs, envelope, robot-docs |
| WP-11 | WP-15, WP-16 | Schedule, mill, hazard and obligation kernels at FS-1 scale |
| WP-12 | WP-15, WP-16 | Authority tokens, effects, the Shadow world |

## Appendix A. Design-investigation register (hypotheses, verdicts, cross-examination, rulings)

How to read: each row is one hypothesis from the design investigation (`planning/brenner/`, bead id in brackets).
"Verdict" is the outcome after cross-examination by a different model family; "Ruling" is the lead's adjudication
(`planning/brenner/analyses/ADJ_lead_X1-X7.md`), which the plan follows where it differs. Full reasoning, probes and
locator audits live in the pass files.

### A.1 Question of record and the paradox bead

- **Q-001** [bb-h4y]. How should FrankenForestry be architected, and in what order built, so that it is a bottom-up,
  evidence-honest simulation of timberland and a gym in which AI agents manage timberland assets and companies end
  to end, measurably and without being gamed, on asupersync, the franken suite and FrankenSim?
- **Falsifiers pre-checked and not fired:** (a) mining transfers by renaming alone — no: forestry needs biological
  growth and renewable inventory, decades-long resolution, wood-basket spatial markets, counterfactual carbon,
  correlated disturbance and a responsive environment; (b) no region has a growth model with free plot data and a
  free stumpage series — no: FVS (public domain), FIADB remeasured plots, TreeMap 2023, TTPT (E249, E252, E285,
  E286, E289).
- **H-000** [bb-2wm] "A fast-and-honest timberland gym needs sealed misspecified truth families plus a real-data
  forecast registry." **Ruling: SURVIVE (amended).** Part (i) is the gym's core (§27). Part (ii) is narrowed: inside
  24 months only high-count streams (sale-level auction bids, FIA remeasured panels, annual disturbance products)
  can power a calibration claim; aggregate Southern stumpage cannot (C099; X4). The honesty loop reports
  descriptive scores and e-process paths elsewhere.

### A.2 Register

| H | Hypothesis (short) | Verdict | Ruling / plan role |
|---|---|---|---|
| H-B1-A [bb-u74] | Copy mining's substrate posture verbatim | DOWNGRADE | Keep stack-lock, lift registry, deny.toml, FA subprocess, Cx-free kernels; drop the 0.6.2 pin and LOC ceremony (§30) |
| H-B1-B [bb-6zj] | Make forestry a FrankenSim domain (path deps, nightly) | KILL for M0–M3 | Graduation path only, after a reconvergence gate (§32) |
| H-B1-C [bb-3cu] | Posture per dependency closure; one asupersync 0.7.0 | SURVIVE amended | Adopted; ingest closure kept separate by default (fsqlite crates.io 0.5.1); licence-rider OPEN; UA-FSCI-1; Ed25519 allowlist row (§30) |
| H-B1-D [bb-8fs] | Admit the pure-Rust geo ecosystem | KILL as deps (narrowed) | External geo crates out of main; `tiff` inside ingest is an owner decision (OPEN-GEO-TIFF) |
| H-B1-E [bb-9w6] | Full in-kernel GIS | DOWNGRADE | `fforest-geo` in the ingest closure only (§13) |
| H-B1-F [bb-q3m] | Geometry as a compile step → sealed Landbase | SURVIVE amended | Adopted with a 30 m analysis grid, exact polygon coverage, terrain, topology, edge bearings and opening history (§13) |
| H-B1-G [bb-bwu] | Every forestry card into matdb | KILL | Biological/economic cards stay downstream (§32) |
| H-B1-H [bb-oex] | Upstream physical-property cards with oracle tests | SURVIVE amended | Adopted; soil van Genuchten downstream; GATE-CARD-01a/01b (§32) |
| H-B2-A [bb-3x9] | FVS as the growth engine | KILL (engine), high; lift amended | FVS is an Oracle (public domain) generating parity fixtures; equations lifted as M-FVS members incl. DGCONS and regeneration; surrogate fallback (§14) |
| H-B2-B [bb-zx9] | 30 m pixel with imputed tree list as the unit of state | KILL (unit), high | TreeMap is a Transferred prior; cell attributes are projections over the Landbase (§14) |
| H-B2-C [bb-rn4] | Whole-stand yield / diameter-class tables as state | DOWNGRADE, medium | Projections and the cost fallback; downgrade grounded in merchandising and assimilation (§14) |
| H-B2-D [bb-ghv] | Process-based (3-PG-style) state and growth | DOWNGRADE, medium | Clean-room 3-PG-lite climate/water modifier axis; Climate misspecification class |
| H-B2-E [bb-5aa] | Fit own individual-tree models to FIADB | SURVIVE amended, medium | M-FIA member on compiled corpora with hashed POP_EVAL snapshots and county-safe covariates |
| H-B2-F [bb-b67] | Belief over (forest, model): particles carry growth-family identity | SURVIVE amended, low | The forest-state design (§14): R_s = 1 at world scale, ≤ 10 QMC dims, data vs form lineage, skill gate replaces ESS gate |
| H-B3-A [bb-pt0] | VecEnv, agent acts every step | SURVIVE engine; KILL live default, amended | Single event-transition kernel with replay/checkpoint first; deterministic same-date ordering (§27) |
| H-B3-B [bb-lcu] | Submit a contingent policy artifact; no agent in the loop | SURVIVE, amended | The scored unit; frozen interpreter; lawful open-loop arm and strong frozen alternative in every confirmation (§27) |
| H-B3-C [bb-vpt] | Evidence purchase as the unit | DOWNGRADE to an action | Evidence purchase is an action with measured or conditional EVSI (§27) |
| H-B3-D [bb-p40] | Copy mining's sealed generate/predict/score harness | KILL as gym | Seal and real-world registry retained (§10, §27) |
| H-B3-E [bb-i7s] | Score each epoch by sealed counterfactual regret | DOWNGRADE to regret/attribution, amended | Known-answer regret; truth-oracle gaps labelled "perfect-information gap" (§27) |
| H-B3-F [bb-idx] | Wood-basket league of agents | DOWNGRADE to conditions, amended | Price-taker, stress and discretionary-league conditions; no fixed market-power premise |
| H-B3-G [bb-a61] | Historical as-of replay 1985–2025 | KILL as confirmation, amended | Historical fixtures with held-out event/region lineage for discovery only |
| H-B4-A [bb-p3y] | Independent stand Faustmann + fixed stumpage suffice | KILL; resurrected in part | Certified default when the shared-row checker passes (§16) |
| H-B4-B [bb-jw3] | Transfer mining Pushback scheduling by renaming | KILL | Certificate pattern only; regeneration lag and green-up are new laws |
| H-B4-C [bb-buy] | Jointly optimized twin with endogenous clearing from day one | KILL; resurrected in part | Layer-2 market response families as world conditions from M6, no calibration claim (§19) |
| H-B4-D [bb-tv4] | Couple independently solved modules at baseline prices | DOWNGRADE, amended | Merged into H-B4-E |
| H-B4-E [bb-hja] | Contract-backed feasible contingent policies and regret | DOWNGRADE | Unfired candidate: quote and strategic tiers, frozen slate rule; B4-RECOURSE before any SURVIVE (§26) |
| H-B5-A [bb-czv] | Public-issuer mirror first | KILL | Issuer-neutral public lane later (§33) |
| H-B5-B [bb-sao] | Full FS-1 first | DOWNGRADE | FS-1 at M2 (§5.2) |
| H-B5-C [bb-bqi] | FS-2 or FS-3 first | KILL | FS-2 at M3, FS-3 at M4 |
| H-B5-D [bb-ph4] | Single-stand FIA-to-FVS micro-wedge | DOWNGRADE, amended | Stage 1a; exact-DP known-answer tier promoted to an M1 gate |
| H-B5-E [bb-b3d] | Dual-anchor wood-basket micro-gym | SURVIVE amended, medium | The wedge (ADR-WEDGE-01) with TTPT as sole anchor, LDAF as validation, per-domain calibration |
| H-B6-A [bb-ckz] | Rename mining's risk and obligation machinery | DOWNGRADE | Substrate plus six forestry extensions (§21–§23) |
| H-B6-B [bb-o8x] | Incumbent hazard products as per-stand rates | DOWNGRADE | CAL/VAL marginals and protocol renderers only |
| H-B6-C [bb-unn] | Bottom-up physics hazard | DOWNGRADE, amended | Bounded contrasts; kill tightened to 0/12 sign inversions; canopy wind downstream |
| H-B6-D [bb-0dt] | Sealed historical event-set backbone | DOWNGRADE, amended | Calibration and discovery (2–3-year blocks, common window); confirmation from a fitted clustered generator (§21) |
| H-B6-E [bb-w4x] | World / Contract / Counterfactual typing | SURVIVE amended | Adopted; first renderer CAR U.S. Forest Protocol v5.1 (§22) |
| H-B6-F [bb-bxj] | Price obligations as expected penalties | KILL | G-OBL-3: legal constraints are never priced (§23) |
| H-B7-A [bb-quz] | Copy mining's Adit verbatim | DOWNGRADE | Keep envelope, exits, refusals, walls, quarantine, per-effect token; replace HMAC with public-key signatures (§28) |
| H-B7-B [bb-8cm] | Standing mandates per action class | SURVIVE amended | Candidate regime; controlled clustered pilot, hard caps, veto period (§28) |
| H-B7-C [bb-cef] | Full real autonomy with post-hoc audit | KILL in Real; SURVIVE in Sim | Sim authority typed and isolated |
| H-B7-D [bb-9xz] | Authorize plans, not actions | SURVIVE amended | PlanOfRecord with line release, witnessed atomic conformance (§28) |
| H-B7-E [bb-nmz] | MCP-first surface | KILL | CLI canonical; MCP an optional out-of-process sidecar (§29) |
| H-B7-F [bb-p51] | Delegated agent chain with variance-tree accountability | SURVIVE as HYPOTHESIS, amended | Attenuation adopted; whole-chain score default; role attribution experimental |

### A.3 Score

43 hypotheses (plus H-000) over seven passes: authors killed 15, downgraded 14 and amended 14; cross-examination
upheld 22 and amended 17. Counts, resurrections and the re-checked premises with their commands are in
`planning/brenner/analyses/ADJ_lead_X1-X7.md`.

## Appendix B. Idea-wizard outcomes

The idea wizard (Phases 2 and 3) ran blind to the Brenner passes. It read `MOR_CASE.md`, the question of record,
the research digests and the owner's two documents, generated 30 ideas, winnowed them to 5 and then expanded to 15.
The full text, with each idea's mechanism, user perception, implementation sketch and risks, is in
`planning/idea_wizard/IDEA_WIZARD_30_5_15.md`. This appendix records only where each idea landed after the Brenner
cross-examinations (Appendix A) and the MOR audit (Appendix C), and what changed on the way. An idea the plan
changed is marked **Changed**, with the ruling that changed it.

### B.1 The fifteen

| # | Idea (wizard ids) | Fate | Where it lives | What changed, and why |
|---|---|---|---|---|
| 1 | Truth-family sealed worlds; remeasurement court; discovery and confirmation lanes (I-01–03) | **Changed** | §27.6, §27.10, §14 GATE-GROW-SKILL-01 | The family grew to nine `MisspecKind` axes, adding `PriceProcess` and `MarketStructure`, because the value of feedback swings 0 / 0.7% / 27% of LEV with the price process (B3 §3; ADJ X4). The "court" became a held-out skill gate after the ESS gate was shown to pass vacuously at N = 2 (D-9; X7) |
| 2 | Paired CRN scoring against a frozen baseline library; attribution waterfall (I-04, I-05) | Adopted | §27.8 baselines B0–B7, §27.9 scoring | Scores are stated against a declared strong baseline, because the same decision scores 2–4× differently against a weak one (C042, C043) |
| 3 | Successor-value terminal mark; biological-capital ledger (I-06, I-07, I-26) | Adopted | §27.9 terminal accounting; §23 obligations; PX-01, PX-03 | The harness computes the mark and accrues post-horizon obligations; an agent never supplies either. Horizon liquidation is worth +30% without it (C016) |
| 4 | Live public-resolver tape; shadow bids (I-08, I-09) | **Changed** | §10, §33.9, WP-13; OPEN-DATA (pre-sale publication) | The tape starts in month 0, but calibration claims are allowed only on high-count streams. TTPT, LDAF, PPI and the disturbance products are monitors (P02; C014, C059). Shadow bids on WA DNR and BCTS wait on unverified pre-sale publication (D-1) |
| 5 | Operating Plan as the unit of action; earned autonomy (I-11, I-12, I-25) | **Changed** | §26, §28.5–§28.7 PlanOfRecord, mandates | Slow decisions run as a ratified plan of record released line by line. Mandates exist per action class only where the promotion arithmetic closes; dispatch on one owner does not inside 12 months (D-13). Veto windows are per class (D-10) |
| 6 | Validity-box tripwire; should-not-matter perturbation detectors (I-13, I-14) | Adopted | §27.11, PX-05 | Out-of-domain growth is refused, not extrapolated (+$49.8/ac booked, −$7.9 realized; C072/C073) |
| 7 | Priced partial observability; cruise → scale → mill reconciliation (I-15, I-16) | Adopted | §14 observation model; §17, §24 reconciliation; `conflicted` knowledge state (§7) | Measurement is a plan action with a registered error model. Reconciliation disagreement beyond tolerance yields `conflicted`, never an average |
| 8 | Correlated catastrophe scenario index; salvage epochs (I-17) | **Changed** | §21 | The historical bootstrap serves calibration and discovery only. Confirmation uses a fitted clustered generator with a mandatory UU tail, because a bootstrap cannot produce an event worse than the record (D-2; X6) |
| 9 | Wood-basket market kernel (I-18) | **Changed** | §17, §19 | Market response families are world conditions from M6 (X3). Offer and dispatch machinery waits for Shadow and MVC-2 data (D-12) |
| 10 | Rights bundles; the three carbon numbers (I-19) | Adopted | §20, §22 | Every carbon number is World, Contract or Counterfactual; counterfactuals exist only as sealed paired branches. Protocol pin: CAR U.S. Forest Protocol v5.1 (E320) |
| 11 | Agent briefs; `why` and `whatif` verbs (I-20) | Adopted | §29.8 | `whatif` runs on the same CRN draws as the plan it modifies |
| 12 | Measurand-typed volumes and bases (I-21) | Adopted | §8 | The basis is part of the type, and every non-definitional factor is a typed `ConversionCard` |
| 13 | Grounded analog worlds; licence taint (I-22) | **Changed** | §13 Landbase, §33, §5.2 wedge | The stand-graph runtime became a sealed, coordinate-free compiled Landbase on a 30 m grid with exact polygon coverage. 10 m costs ~48 GB at FS-3 scale against ~5.4 GB (X2; E317) |
| 14 | Stem-to-board value chain; FrankenSim cards (I-23) | Adopted, re-sequenced | §18, §32, WP-14 | FrankenSim's wood-moisture law refuses loblolly, coast Douglas-fir and western hemlock today, so card contributions with oracle tests come first (GATE-CARD-01a/01b) |
| 15 | After-tax, entity-aware scoring through the FA pack (I-24) | Adopted | §25, §34, WP-16 | FA is reached only by subprocess `fa --json`; FA exits are translated (§25.5) |

### B.2 The other fifteen

| Wizard id | Idea | Disposition |
|---|---|---|
| I-10 | Hindcast replay lane | Adopted as the Replay world (§28.4). Under NL-12 a hindcast never raises a claim's standing |
| I-25 | Regulatory `RequirementSet` compiler | Folded into #5 and §23. Legal constraints are never priced (G-OBL-3) |
| I-26 | Century-scale obligation ledger | Folded into #3 and #10 (§23; G-OBL-2 Open/Satisfied/Stale) |
| I-27 | Stand-cohort struct-of-arrays kernel with a throughput gate | Adopted as a kernel pattern (§14, §27.14). One task per replicate, not per stand-year (P5A §30) |
| I-28 | Multi-agent wood-basket tournament | **Cut.** Its dynamics cannot be validated from free data. Layer-2 response families replace it (§19) |
| I-29 | VecEnv/RL training core | **Cut as a promotion lane.** It returns only once terminal obligations and continuation are harness-computed and the reward is not plain cash (D-5). A `step()` adapter may exist for discovery |
| I-30 | Public timberland-issuer track record | Deferred. It is a monitor stream for WP-13 after M2, with a low resolution count |
| others | Lower-ranked variants of the above | Recorded in the wizard file §1; nothing in the plan depends on them |

### B.3 What the wizard got right that the passes did not

The successor-value terminal mark (#3), the month-0 forecast tape (#4) and the attribution waterfall (#2) reached
the plan through the wizard alone. On the gym structure the wizard and the passes agree independently, which raises
confidence in the structure, not in any number inside it.

## Appendix C. Audited design findings (modes-of-reasoning run)

Each row states a finding in its corrected, scoped form and the plan sections it binds. Statuses mean:
- **VERIFIED:** holds as scoped.
- **PARTIAL** (`PARTIALLY_SUPPORTED` in the ledger): holds only in the narrowed form shown here.
- **HYPOTHESIS:** unresolved. No design choice may rest on it.
- **REJECTED:** false.

A "question" row records an open question whose framing holds, not an answer. A design rule after the finding is the
consequence the auditor recorded (`decision_impact`), not part of the graded statement. Full statements, scope,
evidence and reversal conditions are in `MOR_CLAIMS.jsonl` under the same C### id.

### C.1 Findings that bind the plan

| C### | status | corrected finding (one line) | plan section(s) it binds |
|---|---|---|---|
| C001 | PARTIAL | FrankenSim is unpublished, path-only and pinned to nightly-2026-07-06 (fs-qty uses generic_const_exprs), so exact-pin crates.io Consume is unavailable; only path/git-rev, Lift, Subprocess or Oracle remain | §30, §32 |
| C002 | VERIFIED | Mining is Lift-only. Robotics declares consume-path with bedrock-direct bypasses, and every one of its INT-FSIM gates reads "not run". There is no settled FrankenSim posture to inherit | §30, §32 |
| C003 | PARTIAL | Siblings link asupersync 0.5.0 (FA), 0.6.2 (mining, frankenlife) and 0.7.0 (robotics), and asupersync itself is 0.7.0, pre-1.0; FrankenForestry's pin decides which siblings can link in-process | §30, §34 |
| C004 | PARTIAL | fsqlite 0.5.1 requires asupersync ^0.6.2, so next to 0.7.0 it resolves a second id that no [patch] can merge. Collapsing needs an unreleased fsqlite at or after 2fd94f0f7 (C090) or a subprocess boundary | §13, §30, §31 |
| C005 | VERIFIED | No CRS, raster or vector I/O exists in the suite; mining's fmine-crs and its LAS 1.4 reader (which refuses LAZ) are unpublished; no GeoTIFF, shapefile, GeoPackage or GeoJSON reader exists | §9, §13, §30 |
| C006 | PARTIAL | Every first spatial adapter needs a new or lifted decoder, or an Oracle pre-conversion. GeoTIFF (TreeMap; LANDFIRE unconfirmed) and WKT/GML (SSURGO) readers would cover the South; FIADB needs none | §13, §33 |
| C007 | VERIFIED | matdb and fs-material cover drying, grading and product properties, not growth, mortality, allometry or disturbance; no pack carries green strength; fs-atmo refuses z0 > 1.0 m (forest canopies) | §18, §21, §32 |
| C008 | VERIFIED | Owner-agreed FrankenSim Rule 1 admits card data and oracle tests for existing laws; new wood laws (kiln schedule, pyrolysis, growth, allometry) need an owner exception | §32 |
| C009 | PARTIAL | FVS is US public domain with third-party carve-outs (NVEL licence unchecked); tagged releases (2027.1.1, FS2026.3) allow pinning by tag | §14, §33 |
| C010 | PARTIAL | FVS can be a pinned subprocess Oracle and a specification, never a linked dependency; an SN port is ~3.94 MB of Fortran plus NVEL; the build and the snt01/snt02 checks are unverified | §14, §30 |
| C011 | PARTIAL (question) | A published loblolly plantation system exists (PMRC TR 1996-1). Open: whether a licence-clean system's fitting domain covers the wedge regime and passes a pre-declared hindcast | §14, §15 |
| C012 | PARTIAL | Free data support tree lists per stand, condition, polygon or imputed plot as the finest truth unit, as well as coarser stand-table and whole-stand states, but not pixel-level individual-tree truth | §9, §14 |
| C013 | VERIFIED | The harvest core is an MDP/POMDP, not a bandit; closed-loop value is world-dependent (0 / ~0.7% / 27% of LEV); the gym accepts closed-loop policies and keeps worlds where adaptivity is worthless | §16, §27 |
| C014 | PARTIAL | Multi-decade quality (LEV, 30-year yield, catastrophe frequency, additionality) is claimable only model-relative or as labelled hindcasts; one-interval FIA rates and short-cadence series resolve prospectively | §1, §7, §10 |
| C015 | PARTIAL | Mining's SealedTruth type seal is no boundary, even in-process, against code run on fmine-gen or anyone with seeds plus generator code; if agents can run code or read seeds, truth needs a process-and-secret seal | §12, §27, §28 |
| C016 | VERIFIED | Zero or land-only terminal value pays horizon liquidation (+29.97%), and a harness continuation value reverses it; the horizon check re-scores a frozen trajectory | §20, §27 |
| C017 | PARTIAL | Own-harvest basket price impact is a mechanism-level hypothesis with no known elasticity; it is a declared parameter family with a zero-impact control and a scale cap | §19, §27 |
| C018 | PARTIAL | Harvest pulsing pays only under fast, volatile mean reversion. Linear own-harvest inverse demand flips its sign at eta × share ≈ 0.015-0.02, and so does a harvest cap of 2× normal | §19, §27 |
| C019 | PARTIAL | Free official stumpage: TTPT (East Texas), LDAF (Louisiana); TMS figures are free to read, not redistributable; no free redistributable delivered-log series or mill-capacity database was found | §19, §33 |
| C020 | VERIFIED | Fixtures carry a per-source licence class and a reference-only (locator plus SHA-256) mode; derived products never re-identify FIA plots; CAR v5.1 may not be reproduced | §12, §33 |
| C021 | VERIFIED | Several sources are degrading or changing (IDS coverage, GHGRP subpart AA proposal, NHD to 3DHP, AIES, LF 2025); a missing record is not_observable, never zero; adapters carry vintage and coverage fields | §7, §21, §33 |
| C022 | PARTIAL | Sibling projects show breadth running ahead of closure; with n = 3 and a common owner and process, this is a risk hypothesis that justifies a precautionary closure gate | §31 |
| C023 | PARTIAL | Owner-agreed sibling rules reveal a preference for delivery over enumerated breadth, not ratified for FrankenForestry; the owner's LoC waiver concerns size budgets only | §1, §31 |
| C024 | VERIFIED | The loss-function order is lead-proposed and unratified, so any choice that trades upside for guard strength depends on ratification | §1 |
| C025 | VERIFIED | The first wedge region is a value-versus-data choice that evidence alone cannot settle: the owner's US emphasis against BC's OGL-BC polygons and auctions | §1, §33 |
| C026 | PARTIAL | Under the current exclusions no land or account effect needs an authority token; data publication, upstream contributions and rate-limited services still need gates; verb and refusal names stay forward-compatible | §11, §28, §29 |
| C027 | VERIFIED | franken_accounting has 13 units (money, share, hour, each) and none physical, no domain packs, and RED status; depletion quantities live in a forestry-side quantity ledger with money-only FA legs | §8, §25, §34 |
| C028 | VERIFIED | The only gym precedent in code is mining's fmine-gen; the robotics and chemistry gym designs are unimplemented text, and adopting them is new work | §27 |
| C029 | PARTIAL | Three resolution lanes: model-relative (mills, procurement), hindcast (silviculture), prospective public-price (stumpage marketing, within power limits) | §10, §17, §18 |
| C030 | PARTIAL | Industry-report figures are Assertion class (at most Assumed after named review, never Elicited), and its prices are not current (C034); figures that match a primary source enter from that source | §1, §7, §33 |
| C031 | VERIFIED (question) | Open: can gym agents read code, seeds, generator files or ledgers? The answer decides the seal design; until then, confirmation runs at a process-and-secret boundary | §27, §28 |
| C032 | VERIFIED | The report's 3.8% IRR reproduces from its own inputs and is appreciation-driven: +2 pp of land appreciation adds 1.45-1.83 pp of IRR | §1, §20 |
| C033 | PARTIAL | FS-1's $60/ac/yr central net cash is a judgment, against an input envelope of $7-134; the verified comparator harvests ~4 t/ac/yr; the denominator is declared, not inferred | §1, §20 |
| C035 | VERIFIED | Deterministic rotation timing is a minor lever, model-relative: an error of ±3 or ±5 years costs $0.65-2.3 or $1.7-5.6/ac/yr | §1, §15, §16 |
| C036 | PARTIAL | Thinning's sign is uncalibrated: positive in 98%, 69% or 39% of cases depending on saw-share response and thinning prices; the thin/no-thin call is itself uncalibrated | §14, §15 |
| C037 | VERIFIED | Price-contingent timing value is set by the simulator's price process: ~0 under a martingale with proportional costs, small with fixed costs, large under fast mean reversion | §19, §27 |
| C038 | VERIFIED | 25-40 years of annual prices cannot identify mean reversion; a naive AR(1) fit invents it; price processes are declared world families, not naive fits | §19, §27, App D |
| C039 | VERIFIED | Carbon from rotation extension flips sign at current IFM prices; the renderer takes its baseline and leakage from the pinned protocol, not the owner's own optimum | §22 |
| C040 | PARTIAL | The FS-1 headroom table is an assumption-labelled prior for choosing which levers to instrument; thinning is uncalibrated, and "overhead largest" awaits a 10-K G&A check | §1, §26 |
| C043 | PARTIAL | Scores use a declared strong baseline and lever-attributed waterfalls, because uplift depends on the baseline by construction (C042); the random-walk control's alpha is harness-computed, not assumed zero | §27 |
| C044 | VERIFIED | For stumpage sellers, cut-and-haul, bucking and destination value mostly belong to the buyer; FS-1 states its stumpage/delivered mix | §1, §17 |
| C046 | PARTIAL | Per FS-1 policy evaluation: tree records 0.3-11 core-h, individual-tree DI ~10^2-10^3, distance-dependent ~10^3-10^4; numpy timings (C045) are upper-side anchors; a Rust benchmark precedes any individual-tree commitment | §14, §27 |
| C047 | VERIFIED | Price-independent levers need ~1-10 CRN paths and price-reactive ones 14-385; certifying "no timing edge" needs 1,060-18,300 paths, which is feasible only on tree records or strata | §27, App D |
| C048 | VERIFIED (design option) | The scored unit is a policy or plan artifact that the harness runs across worlds × paths; LLM-in-the-loop lanes are small-n (~10-50 paths) and separately powered | §27, §29 |
| C049 | VERIFIED | The wood basket runs at strata or record level; disturbance is event-driven or on a coarse grid, never a daily 30 m grid | §19, §21 |
| C050 | VERIFIED (question) | Open for the tree-record tier: is compute or the number of calibratable world families the binding constraint? Count the families before investing in kernel speed | §14, §27 |
| C054 | PARTIAL | Georgia's published state FIA estimates average ~5 effective panels (C053); state totals are monitors, not skill gates | §10 |
| C056 | VERIFIED | Every lane resolves against a hashed first-publication snapshot, with revisions recorded as events (FIA rows are re-modified, C055; TTPT and LDAF revise); hindcasts use archived vintages | §10, §12, §33 |
| C057 | PARTIAL (design option) | FIA plot lane under the strict rule: ~960 forested Georgia plots per INVYR (C067), 374-1,660 resolving by R+24; the design effect is unmeasured, so gates pool states and estimate rho first | §10, §14 |
| C059 | VERIFIED | By month 24 Southern stumpage reaches n_eff ~12-55 (TTPT) and ~7-35 (LDAF), cadence per C058; this supports monitors and an alarm, not certification of modest skill | §10, §19 |
| C060 | VERIFIED | Annual disturbance products (MTBS 21-33 months, NBAC 4-6 months) give one outcome per region-year and serve as calibration monitors | §10, §21 |
| C061 | VERIFIED | Catastrophe frequency cannot be resolved in program time (~9 expected events needed); tails stay ModelledUncalibrated or Transferred with a UU term | §7, §10, §21 |
| C062 | PARTIAL (design option) | Public auctions (BCTS, WA DNR) give ~290 verified resolutions/yr, supporting gates at delta ~0.15-0.2 by month 24 if sales are independent; nothing about Southern private stumpage | §10, §19, §33 |
| C063 | VERIFIED | Mill-event and annual severance lanes cannot certify skill within 24 months; they are monitors with registered definitions | §10, §18 |
| C064 | VERIFIED | LEV (rotation value) and carbon additionality are counterfactual and never resolvable from observation | §7, §20, §22 |
| C065 | VERIFIED | Real-world skill claims are scoped to (estimand, lane, baseline, window); long-horizon claims are model-conditional and name the world family; the renderer refuses unscoped wording | §7, §10, §11, §27 |
| C066 | PARTIAL | Registry rows carry estimand, support, source and snapshot rule, availability window, rule flag, a same-transaction baseline, scoring rule, cluster id and gate eligibility; required n comes from the combined sequential procedure | §10, App D |
| C068 | VERIFIED | Marking terminal inventory at a price that the agent's own final quantity sets rewards withholding (+11.00%); terminal marks use a harness price path | §20, §27 |
| C069 | VERIFIED | Obligations settled after the horizon are free under cash-basis scoring; liabilities post at the triggering action; legal constraints are typed refusals, with violations counted apart from money | §11, §23, §27 |
| C070 | VERIFIED | Constant per-step discounting with variable steps inflates back-loaded cash (×3.23); discounting runs on elapsed simulated time | §8, §20, §27 |
| C071 | PARTIAL | IRR is unusable on endowed episodes; scores report NPV at declared rates, or IRR with opening inventory and land valued as a time-0 outlay | §20, §27 |
| C072 | PARTIAL | FVS-SN base equations allow no runaway diameter growth from density or thinning; joint BA and PBAL release reaches ×2.49; this holds only while SDImax and BAMAX are harness-owned | §14, §27 |
| C073 | VERIFIED | Four FVS-SN growth channels stay open: large-tree growth with bounding off, PLANT ×1.278 via MANAGED, SI scaling, and flat background mortality; SI, PLANT and SDImax are harness-owned | §14, §15, §27 |
| C074 | VERIFIED | Keyword-level actions (SDIMAX, SETSITE, BAMAX, MANAGED) change truth; actions are typed silvicultural verbs compiled by the harness, and parameter keywords are refused and logged | §15, §27, §29 |
| C075 | VERIFIED | Optimizing a fitted model outside its calibration domain books illusory gains; the defence is validity-domain refusals plus rank robustness across a truth family | §11, §14, §27 |
| C076 | VERIFIED | Fat tails and few seeds make an optimal mitigation look dispensable (54% at 5 seeds); use harness expectations, stratified event counts, and CVaR beside the mean | §21, §27 |
| C077 | VERIFIED | Risk-neutral mean scoring does not penalize correlated losses; disturbance is coupled to salvage price and capacity rather than penalized for concentration | §19, §21 |
| C078 | PARTIAL | Own-history and common-practice carbon baselines and fixed leakage are gameable; the harness counterfactual is immovable, but its reference policy is a registered, contestable assumption | §22, §27 |
| C079 | VERIFIED | A shared sequential RNG stream with snapshot/restore allows steering (-22.5% fire loss); draws keyed by (seed, stand, year, event) remove it | §12, §27 |
| C080 | VERIFIED | Reused seeds and replayed price history pay memorization; every confirmation uses fresh sealed draws, with seed-reuse-gap and history detectors | §10, §27 |
| C082 | VERIFIED | Mining's sealed truth opens through public constructors (C081), so it is a developer guard, not an adversarial boundary; gym sealing is process-and-secret from M0 | §12, §27, §28 |
| C083 | VERIFIED | Alpha spending, alpha_i = alpha/[i(i+1)], on fresh draws holds false promotion under 5%; budget ~140-490 sealed owner-worlds per request at +2 pp | §27, App D |
| C084 | PARTIAL | Confirmation lanes bound false promotion relative to the generator only; every result names its generator family; model artefacts need truth families and validity refusals | §7, §27 |
| C085 | VERIFIED (design option) | A fixed library of degenerate foil policies runs through each task's scorer before any campaign; a foil that wins is a finding against the task | §27 |
| C086 | PARTIAL (design option) | Should-not-matter perturbation flags run on every reported result; the horizon flag re-scores a frozen trajectory, or the horizon stays hidden | §11, §27 |
| C087 | VERIFIED (question) | Open: do LLM agents carry memorized public price history? Probe with date-masked matched paths before any replay or hindcast lane reports skill | §10, §27 |
| C088 | PARTIAL | Agent-set transfer prices shift segment profit and, where segment taxes differ, after-tax cash; the harness sets arm's-length transfer prices | §18, §25, §27 |
| C089 | VERIFIED (question) | Open: do micro-harvests and high-grading pay under per-ton cost and DBH-only grading? The foil is scored with and without a move-in cost and stem quality | §17, §27 |
| C091 | PARTIAL | Main resolves one asupersync id (0.7.0) only without fsqlite 0.5.1, fastmcp 0.14.0 and FA; it needs nightly (portable_simd); asupersync 0.7.0 brings ~40 third-party crates; ingest and MCP stay outside main | §29, §30, §31 |
| C092 | VERIFIED | The fsci-opt 0.5.1 LP is dense-only, has no MILP dual bound, and cold-solves branch-and-bound nodes | §16, §30 |
| C093 | PARTIAL | Kill B4-SOLVE at month 6 and re-gate at months 9-12 on ≤ 250 blocks, with HiGHS as a test-only Oracle; until then, exact small instances and certified heuristics; conditional on the loss order | §16, §30 |
| C094 | PARTIAL | Suite LICENSE files carry the OpenAI/Anthropic rider while fsci metadata says MIT; licence evidence comes from LICENSE files; redistribution posture is an owner decision | §30, §33 |
| C095 | VERIFIED | A 30 m Landbase with exact coverage areas has the same zero area error as 10 m at ~8× less memory (41-62 MB for FS-1) | §9, §13 |
| C096 | PARTIAL | A 30 m Landbase grid aligned to TreeMap and LANDFIRE, with exact polygon coverage and sparse 10 m terrain where slope governs; terrain and bearing fields are confirmed with consumers before the format freezes | §9, §13 |
| C097 | PARTIAL | Conditional on owner U7: geometry comes off the M0 gate through Oracle conversion (Transferred), fforest-geo matures in ingest, and lidar moves to MVC-1 | §13, §33 |
| C098 | PARTIAL | CAR U.S. Forest Protocol v5.1 is current, pinned by URL and SHA-256 with its copyright restriction recorded; Washington's 2026 protocol is the alternative for a PNW wedge | §22, §33 |
| C099 | PARTIAL | No powered Southern stumpage skill claim is possible in 24 months, nor a powered calibration claim unless cross-cell rho < ~0.1; n_eff comes from the release calendar | §10, §19 |
| C100 | PARTIAL | Southern wedge: TTPT is the primary anchor with a vintage rule; LDAF validates, with Redacted cells; Southern prices are descriptive; PM-6 keys to calendar slippage | §10, §19, §33 |
| C101 | PARTIAL | The exploit gate is GATE-GYM-PX-01 over MisspecKind including PriceProcess, with minimax promotion and the C085 foil library added to its planted set | §27 |
| C102 | VERIFIED | The historical disturbance bootstrap serves discovery and calibration only; confirmation draws from a fitted clustered generator with held-out lineage and a UU tail | §21, §27 |
| C104 | PARTIAL | Scope control is milestone-locked crate and verb allowlists in CI, a WIP cap (≤ 12 at M0, ≤ 8 after) as an alarm only, no LOC ceilings, and a stated amendment authority | §31 |

Supporting observations are folded into the rows they support: C034 into C030; C042 into C043; C045 into C046; C051
and C067 into C057; C053 into C054; C055 into C056; C058 into C059; C081 into C082; C090 into C004.

### C.2 Rejected and hypothesis claims

- **C052 (REJECTED).** The claim was that strict register-before-resolve FIA forecasts resolve only after R+19-26
  months. That is false. An INVYR's field season runs into the next calendar year, and evaluations appear 0.6-4.0
  months after the last plot measurement. Under the strict rule, Georgia resolves 374-1,660 forested plots by R+24.
  **Consequence (§10):** the FIA lane keeps the strict rule. Timing is computed from plot measurement dates, yields
  are reported per state, and TN or TX alone never serves as a single-state gate.
- **C041 (HYPOTHESIS).** Competent-baseline FS-1 headroom is about $16.3/ac/yr, 27% of $60 net cash, under assumed gap
  parameters. **Consequence (§1, §27):** the thesis neither asserts nor rules out "massive" gains. The owner defines
  the success threshold, and a registered gym test with a random-walk control decides it once calibrated worlds exist.
- **C103 (HYPOTHESIS).** An FVS-SN surrogate, fitted offline, could serve as the growth truth family, gated against
  the FVS subprocess. **Consequence (§14, §27):** it is not a committed component. Its first test is an FVSsn build
  that reproduces snt01. Promotion needs an agreement gate scored on policy-induced and adversarial trajectories. It
  retires if its error exceeds tolerance on that distribution or it hides validity-domain exits (C072, C073).

### C.3 Owner decisions these findings leave open

Owner decisions are §39.2's with their defaults: the loss order (C024; with C093, C101), the wedge region (C025,
C099), the licence rider (C094) and host setup. The rest carry plan defaults in their sections until evidence
decides: sealing (C031, §27), the oracle-lane Landbase (C097, §13), FrankenSim posture (C001, C002; §30) and
allowlists (C023, C104; §31).

## Appendix D. Math compendium

This appendix collects the formulas that more than one part relies on, gives each a worked number that an
implementer can test against, and names the gate or known answer that pins it. The section that owns a gate or
known answer governs; this appendix must agree with it. `planning/repro/appendix_d.py` recomputes every worked number
below and exits 8 on drift (DERIVATION).

### D.1 Discounting and value

- **Discount factor.** `(1 + r)^(−t)` at effective annual rate r and `e^(−ρt)` at continuous rate ρ, with t the
  elapsed years of `ForestTime` (§8), never a count of model steps (F-10). KA-9 (`1.05^(−30) = 0.231377` against
  `e^(−1.5) = 0.223130`) and PX-04 (5-year steps give 0.7462, ×3.23; C070) pin both errors (§27.12, §27.13).
- **Faustmann land expectation value.** For an even-aged regime with net revenue `R(T)` at rotation age T,
  establishment cost C at age 0 and rate r:

  `LEV(T) = [R(T) − C·(1 + r)^T] / [(1 + r)^T − 1]`.

  - An annual carry cost c (tax, management) adds `−c / r`.
  - Intermediate cash flows (a thinning `R_k` at age k) enter the numerator as `R_k·(1 + r)^(T−k)`.
  - The optimal rotation `T* = argmax_T LEV(T)` on the declared yield table and price set.
  - **Worked numbers.** KA-1a and KA-1b are §15.1's exact-rational fixtures (T* = 28; LEV $333.53 and $436.85/ac,
    −$366.47 and −$263.15/ac with carry); §27.12 and GATE-REG-KA-01 test them.
- **Value across a horizon (KA-7, §27.12).** NPV = −100 + 600/1.05³⁵ = +$8.77, not the −$100 of a 30-year window
  that drops the receipt; terminal accounting (ADR-GYM-05) reports it, which defeats PX-01 and PX-03.
- **Terminal mark** `V_H = M_w(s_H) − L_w(s_H)` (ADR-GYM-05): §27.9 defines M (one frozen continuation valued at
  the harness reference price path, which no candidate moves) and L (obligations open at H; KA-10), defeating PX-02.

### D.2 Paired comparisons and common random numbers

- **Paired difference.** For candidate a and baseline b on the same world, truth member and draws, `d = V_a − V_b`
  and `Var(d) = σ_a² + σ_b² − 2ρ_ab·σ_a·σ_b`. CRN pairing is worth running when ρ_ab is high, and GATE-GYM-PAIR-01
  requires the unpaired/paired variance ratio to be ≥ 2 on the gym's own worlds.
- **Fixed-n sample size.** One-sided α, power 1 − β, standardized effect δ = Δ/σ_d:

  `n = ((z_{1−α} + z_{1−β}) / δ)²`.

  At α = 0.05 and power 0.80, `n = 6.18/δ²`, so δ = 0.2 needs n ≈ 155; inverted, the minimum detectable effect at
  n is `δ = 2.486/√n` (2.486 = z_0.95 + z_0.80; P5B §33.9 uses it on n_eff).
- **Gym form.** §27.20 is the single power register: each of J contrasts is planned for power ≥ 1 − 0.20/J (union
  bound), floor 80 (ADR-GYM-08), giving n = 473–857 at i = 1–10 on an SD re-measured before a campaign opens.
- **Joint power** (ADR-GYM-07, §27.9): promotion needs every component to reject, so the size stays α_i with no
  split, and power is that of all components passing, which §27.20 sizes.

### D.3 Spending α over repeated submissions

Each claimed task, and each forecast lane, keeps one α ledger (ADR-GYM-08 governs). Request i spends

`α_i = α / [i(i + 1)]`, with `Σ_{i≥1} α_i = α`,

so the probability of any false promotion over an unbounded sequence stays ≤ α (P2 §10; E088).

Later requests need more pairs: at α = 0.05 and 80% power the fixed-n multiplier `((z_{1−α_i} + 0.8416)/2.486)²` is
1.27, 1.69, 2.31, 2.80 and 3.30 at i = 1, 2, 5, 10 and 20 (z_{1−α_i} as in §27.20's table; at i = 20, α_i = 0.000119
and z = 3.675). The cost is deliberate: it defeats "submit until something passes" (C083; measured false
promotion 4.86% against the 4.98% bound, §27.1).

### D.4 Clustering and the effective sample size

Resolutions inside one release, one world or one wood basket are correlated. With m items per cluster and intraclass
correlation ρ, the Kish design effect is

`deff = 1 + (m − 1)·ρ`, and `n_eff = n / deff`.

- At m = 12 and ρ = 0.5, deff = 6.5: 600 resolutions carry the information of about 92.
- Every scored quantity declares its cluster (P2 §9). Gates are sized on n_eff, never on n.
- Where one draw per cluster makes a count exactly binomial, no design effect is estimated: GATE-CAL-01 scores one
  uniformly drawn hidden slot per world, so its count is exactly binomial whatever the within-world dependence
  (§10.9).

### D.5 Anytime-valid monitoring of real-world forecasts

Real outcomes arrive one at a time, and everyone looks at them as they do. A fixed-n test that is checked repeatedly
loses its error control.

- **The tool.** An e-process (E_0 = 1, E_t ≥ 0) bounded by a test supermartingale under every distribution of the
  composite null, that the reference's conditional expected loss is no larger. The lifted `PairwiseRace` is that
  process for forecast races (§10.6).
- **The bound.** By Ville's inequality, `P(sup_t E_t ≥ 1/α) ≤ α`, so the lane may be checked after every update.
- **Dependence.** Ville needs the null given the past at each update, so resolutions sharing a cluster's shock
  give one bounded update (ADR-FCST-04 governs); the count is then n_eff ≈ n/deff (D.4), and gate months follow ρ̂.
- **The price of looking at any time.** Roughly twice the fixed-n count at the same power: δ = 0.2 needs about 155
  resolutions fixed-n and 270–325 anytime-valid at α = 0.05 (C066). The registered capped block bet's n_req (329–624
  by sales per update) and which lanes reach it in 24 months are §10.9's and §10.4–§10.5's
  (`planning/repro/fcst03_alpha_spending.py`).

### D.6 Exact binomial gate arithmetic

A gate stated as "at most k failures in N trials" is checked with exact binomial tails, never a normal approximation.

- **Pass probability.** If the true failure rate is p, the gate passes with probability
  `P(X ≤ k) = Σ_{x≤k} C(N, x)·p^x·(1 − p)^(N−x)`. Each gate states this pass probability under a good system and
  under a bad one (§36).
- **One-sided upper bound (Clopper–Pearson).** `p_U(k)` solves `P(X ≤ k; p_U) = 1 − conf`.
  - Worked number: GATE-CAL-02 passes at ≤ 83 of 2,000 null runs (§10.9: p_U(83) = 0.0496, p_U(84) = 0.0501).
- **Small gates.** A battery of named fixtures (exploits, attacks, known answers) is a list of mechanism tests: pass
  or fail per fixture, no rate. Only fixtures drawn by seed from a registered generator support a rate: 20 of 20
  refused bounds that generator's miss rate below 0.139 at 95% (`1 − 0.05^(1/20)`). Exploit gates are re-run each
  milestone with fresh seeded draws for that reason.

### D.7 Proper scores

| Score | Definition | Use |
|---|---|---|
| CRPS | `CRPS(F, y) = ∫ (F(x) − 1{x ≥ y})² dx`; for an ensemble, `E|X − y| − ½E|X − X′|` | continuous forecasts: volume, price, growth |
| Interval score | `(u − l) + (2/α)(l − y)·1{y < l} + (2/α)(y − u)·1{y > u}` | registered prediction intervals |
| Brier | `(p − o)²` | binary events: sale clears, hurricane landfall in a basket |
| Auction outcome | Brier over the frozen award statuses + w·1{AwardPriced}·CRPS of price ÷ upset (`AuctionOutcome`, §10.6) | auction lane, GATE-FCST-03 |
| Skill | `1 − mean S / mean S_ref` over the same cases, S_ref a registered baseline (carry-forward, climatology, null growth) | every lane registers its baseline in the same transaction (P2 §10) |

CRPS and Brier are strictly proper and the auction sum is proper; the interval score is proper for its two
quantiles only, and the log score is a diagnostic, since a floor makes it improper (§10.6). Skill is a ratio of
mean scores, never a mean of per-case ratios, so hedging toward the baseline cannot raise expected skill.

### D.8 Tail risk from joint draws

- **CVaR.** `CVaR_q(L) = min_ζ { ζ + E[(L − ζ)⁺]/(1 − q) }` (Rockafellar–Uryasev, the form §20.4 constrains); the
  minimizing ζ is VaR_q, and CVaR is the tail mean when the q-quantile has no atom. It is computed from **joint**
  draws of every stand's loss under one event set.
- **Why marginals are refused.** CVaR is subadditive, so summed per-stand CVaRs only bound it from above, overstating
  by the diversification benefit; summed quantiles, or marginals under assumed independence, can understate. Each
  silently picks a dependence structure, and FFOREST-REF-123 refuses all of them (§21).
- **Beyond the record.** Tails beyond the historical record always carry the UU term (§7). A bootstrap cannot draw an
  event worse than the record; this is why confirmation worlds use a fitted clustered generator (ADR-GYM-10; D-2).

### D.9 Value of information

A measurement returns a signal Y on its registered error model. Its expected value of sample information is

`EVSI = E_Y[max_a E[V_a | Y]] − max_a E[V_a]`, and the action is worth buying when `EVSI − c > 0` at cost c.

- **Bounds.** `0 ≤ EVSI ≤ EVPI`, where EVPI is the zero-noise case, `E[max_a V_a] − max_a E[V_a]`. If no signal can
  change the chosen action, EVSI = 0.
- **Known answer.** Acting at V ~ N(μ, σ) against a fixed alternative a = μ gives `EVPI = σ·φ(0) = 0.3989σ`;
  KA-6, N(2000, 300) at ask 2000, gives $119.68/ac.
- Every measurement action (cruise, check-scale, lidar) is priced by EVSI on its error model (§14.7 computes it;
  GATE-GROW-VOI-01 checks it against exact EVSI); EVPI only caps it (§14, §26).

### D.10 Exact attribution

- **What the waterfall reports.** A paired value difference `d = V_a − V_b` is decomposed into lever terms that sum to
  d exactly: harvest timing, merchandising, market timing, cost, risk and terminal terms. A waterfall that does not
  sum is refused.
- **How the terms are computed.** By sequential substitution in a registered order, reported with the result. An
  order-free variant uses Shapley values over the K = 6 levers, which need all 2^K lever-subset values (64), not K!
  orders.
- **Tier factorial (§27.15).** Accountability across tiers uses a separate 2^k factorial of coherent interventions
  (k = 5, 32 arms). With effects τ_S over intervention subsets S, the interaction share is the share of value
  variance, `Σ_{|S|≥2} τ_S² / Σ_{|S|≥1} τ_S²`, not a ratio of magnitudes. Above 25% the tiers do not decompose, and
  only the whole-chain score is reported (KILL-AUTH-DECOMP; BET-GYM-4).

### D.11 Stand metrics used across parts

| Quantity | Formula (US units) |
|---|---|
| Basal area | `BA = Σ k_BA·DBH²·TPA_i` (ft²/ac; DBH in inches; k_BA = π/576 = 0.0054541539…) |
| QMD | `QMD = √(BA / (k_BA·TPA))` |
| Reineke SDI | `SDI = TPA·(QMD/10)^1.605` |
| Doyle log rule | `BF = (D − 4)²·L/16` (D = small-end diameter in inches, L in feet) |

- **k_BA.** The exact constant (the area in ft² of a 1-inch circle, π/(4·144)) is a definitional constant in
  `registries/units.toml`; 0.005454 is its print form.
- **SDI.** MaxDensity sets the self-thinning frontier, and validity boxes cap SDI, BA and DBH (§14).
- **Doyle.** It under-scales small logs severely, which is why no board foot is printed without its rule (§8;
  ConversionCard).

## Appendix G. Glossary

### G.1 Forestry, timber and land

| Term | Meaning in this plan |
|---|---|
| AAC | Allowable annual cut: the provincial cap on harvest volume from a BC tenure or management unit |
| Adjacency / green-up | A rule that a harvest unit may not be cut until neighbouring openings have regrown to a stated height or age; makes scheduling combinatorial |
| ATFS / SFI / FSC | American Tree Farm System, Sustainable Forestry Initiative, Forest Stewardship Council: voluntary certification schemes; the system never asserts conformance |
| Basal area (BA) | Cross-sectional stem area at breast height per unit land area (ft²/ac or m²/ha) |
| BMP | Best management practice, typically state water-quality practices for forestry operations |
| BCTS | BC Timber Sales, the provincial agency that auctions Crown timber; its results anchor BC market pricing |
| Bucking / merchandising | Cutting a stem into logs by product (sawtimber, chip-n-saw, pulpwood, poles, peelers) to maximize value under specifications |
| Chip-n-saw (CNS) | Small sawtimber merchandised for chip-and-saw mills; a product class between pulpwood and sawtimber in the US South |
| Cruise | A field inventory of a tract or stand; an observation with its own error model |
| DBH | Diameter at breast height, 4.5 ft (1.37 m) |
| Delivered price / stumpage | Delivered: price at the mill gate; stumpage: price of standing timber, net of logging and haul |
| Depletion | The cost recovery of timber basis as timber is cut (US tax and book accounting) |
| Doyle / Scribner / International ¼ | Board-foot log rules; they disagree, often greatly for small logs; the system never prints unlabelled board feet |
| Even-aged / uneven-aged | Stands with one age cohort (plantations, clearcut regimes) versus several (selection systems) |
| Faustmann / LEV | The land expectation value: the present value of an infinite series of identical rotations on bare land; the classic optimal-rotation criterion |
| FIA / FIADB | USDA Forest Service Forest Inventory and Analysis program and its database of permanent, remeasured plots; public coordinates are fuzzed and swapped |
| FRPA / RESULTS | BC Forest and Range Practices Act; the provincial reporting system for silviculture obligations |
| FVS | Forest Vegetation Simulator: USFS individual-tree growth model with regional variants (SN, PN, WC, …); public domain; an Oracle here |
| Green ton / dry ton | Weight at harvest moisture versus oven-dry weight; the basis must be stated |
| HBU | Higher and better use: land worth more for a non-timber use (development, recreation, conservation) than for timber |
| HURDAT2 | NOAA's Atlantic hurricane best-track database |
| IDS | USFS Insect and Disease Survey (aerial detection), with survey-extent layers that define where absence is meaningful |
| LANDFIRE | US national landscape data (vegetation, fuels, disturbance); the 2025 release is used |
| LCMS / MTBS / CanLaD / NBAC | Landscape Change Monitoring System; Monitoring Trends in Burn Severity; Canadian Landscape Disturbance; National Burned Area Composite |
| Log rule / scale | The measurement of logs delivered to a mill; scale tickets resolve harvest forecasts |
| Lump-sum / pay-as-cut sale | Stumpage sold for a fixed price (buyer bears volume risk) versus per unit actually cut (seller bears it) |
| MBF / CCF / m³ / cord | Thousand board feet; hundred cubic feet; cubic metres; a stacked-wood volume of 128 ft³ |
| Pyrome | A fire-regime region used to aggregate fire statistics |
| QMD | Quadratic mean diameter |
| Rotation | Planting-to-final-harvest interval of an even-aged stand |
| SDI | Stand density index (Reineke); MaxDensity sets the self-thinning frontier |
| Site index | Height of dominant trees at a base age; a productivity measure |
| SMZ | Streamside management zone, where harvest is restricted to protect water |
| SSURGO / 3DEP | USDA soil survey geographic database; USGS 3D Elevation Program |
| TIMO / timber REIT / TRS | Timberland investment management organization; a real-estate investment trust holding timberland; its taxable REIT subsidiary |
| TPO | USFS Timber Product Output survey of mills; confidential at the mill level |
| TreeMap | USFS raster imputing FIA tree lists to 30 m pixels; used as a Transferred prior, not as truth |
| TTPT | Texas A&M Forest Service Timber Price Trends, bimonthly stumpage reports; the wedge's primary stumpage calibration anchor (C100) |
| LDAF | Louisiana Department of Agriculture and Forestry quarterly timber price reports; validation only |
| Wood basket | A mill's economically accessible timber supply area, by product, species, distance, terrain and competing buyers |

### G.2 System terms

| Term | Meaning |
|---|---|
| Claim | The universal typed value: every number with its support and provenance (§7.4) |
| Evidence class | How a number is known, ranked by the NL-2 order; agent output is always an Assertion (§7.4) |
| Knowledge state | Whether a value is known or estimated, or the non-value state renderers show instead (§7.4) |
| Measurand family | World (what is), Contract (what a rule computes), Counterfactual (what would have been; sealed worlds only) (§7) |
| Absence class A0–A4 | Not surveyed (unknown) … surveyed and absent with decay; absence is meaningful only inside survey extent (§7) |
| UU | Unknown-unknown term: a mandatory widening for beyond-record tails and model-form gaps (§7) |
| Landbase | The sealed, coordinate-free compiled artifact describing land: cells, stands, parcels, coverage, terrain, network (§13) |
| BeliefSpec / realization | The hash-addressed definition of a forest belief; tree-list particles carrying a growth-family identity (§14) |
| Growth family / member | A set of differently-specified growth models (FVS-lifted, FIA-fitted, process-modified) with validity boxes (§14) |
| PlanCertificate | Machine-checkable evidence that a harvest schedule satisfies its constraints and bounds (§16) |
| DecisionCard | One-screen comparison of feasible contingent options with value, risk and what would change the ranking (§26) |
| PlanOfRecord | A ratified, digest-addressed plan with tolerances and contingencies; lines are released by conformance (§28) |
| PolicyArtifact | A hashed, frozen, contingent policy executed by the gym's interpreter (§27) |
| ConfirmationRequest / receipt | A submission of a policy for scoring against a baseline slate across a misspecification family; its sealed verdict (§27) |
| Misspecification family | The declared set of differently-wrong truth conditions a policy must win across (§27) |
| CRN | Common random numbers: pairing candidate and baselines on identical draws to cancel noise |
| α-spending | Allocating total false-promotion probability across repeated submissions (α_i = α/[i(i+1)]) |
| e-process | An anytime-valid evidence process for sequential monitoring |
| WorldKind | Sim, Replay, Shadow, Real: the four worlds sharing one protocol (§28) |
| Mandate | An attenuable, expiring grant of authority for an action class with ceilings (§28) |
| Signature act | An action that always needs a per-effect human signature (land sale, acquisition, carbon registration) (§28) |
| Sealer | `fforest-sealer`, the separate-user process holding sealed truth, seeds and scorer secrets (§35.3) |
| KernelCtl | The control block a kernel receives instead of a runtime context: seed, time, budget, cancel probe (§30) |
| Posture | How a dependency is used: Consume, Lift, Data, Worker, Oracle, Pattern (§30) |
| Envelope | The JSON response shape of every verb, with constant no-claim flags (§29.6) |
| Wedge | `Analog-SabinePine-01`, the M0–M1 micro-gym (§5.2) |

## Appendix H. Registries and persisted formats

### H.1 Registries

Vocabularies live as data in `registries/*.toml`; the owner defines the row schema, code is generated from or
checked against the file (ADR-SURF-01), and GATE-REG-01 checks both directions and that every cited path has a row
here. franken_accounting's `exit_codes.toml`, `rounding_laws.toml` and its own `sod_policy.toml` are read at a pin
and never edited here; forestry's `registries/sod_policy.toml` (§28.9) is a separate file.

| Registry | Rows are | Owner | Generated or checked |
|---|---|---|---|
| `registries/verbs.toml` (FMT-VERBS-1) | every verb with arguments, world kinds, action class, envelope fields, refusals and fix commands | §29.4 | CLI, robot-docs, MCP tools; GATE-PARITY-01 |
| `registries/refusals.toml` | every `FFOREST-REF-nnn` (row schema §11.4) | §11, App. I | the refusal enum; GATE-ENV-01 |
| `registries/action_classes.toml` (FMT-ACLASS-1) | action classes with risk tier, veto window, quote life and mandate eligibility | §28.5 | `fforest-authz` |
| `registries/ids.toml` | typed-id prefixes (`C`, `FC`, `W`, `LB`, `POL`, `PLAN`, `EFF`, `OCC`, `REC`, …) with type and explainer | §12.4 | `fforest-core::ids`; 110 on a wrong-kind id; `explain` (§29.8) |
| `registries/refclass.toml` | reference classes: id, measurand, population digest, n, error quantiles, ε, source, vintage, owner | §7.4 | G-UU; GATE-CLAIM-02 |
| `registries/units.toml` | units, bases and definitional constants; every other factor is a `ConversionCard` | §8 | `fforest-core::units` |
| `registries/protocols.toml` | carbon and regulatory protocol editions, pinned by URL and SHA-256 | §22, §23 | renderers; edition-mix refusal |
| `registries/dialects.toml` (FMT-DIALECT-1) | source and field dialects: column → `Qty` unit, basis, support, vintage | §33, §24 | `fforest-ingest` |
| `registries/m0_week1_mirror.toml` | the Week-1 federal mirror set with `terms_sha256` | §33.8 | GATE-DATA-02 |
| `registries/card_conventions.toml` (FMT-CARDCONV-1) | card pack conventions: pack, axis, basis, citation | §32.5 | FrankenSim card lift; GATE-CARD-01b |
| `registries/mill_events.toml` (FMT-MILLEVT-1) | dated mill openings, closures and curtailments, citing mirrored primary documents by sha256 | §33.8 | `AnalogMillUniverse`; GATE-DATA-03 |
| `registries/mirror_identity.toml` | owner-set HTTP contact identity for mirrors (for example the SEC EDGAR User-Agent); never an agent default | §33.7 | `fforest data mirror`; GATE-DATA-02 |
| `registries/resolvers.toml` | prospective resolution lanes with cadence, lag and baseline | §10, §33.9 | WP-13 resolver runner |
| `registries/measurements.toml` | purchasable measurements with registered error models and cost | §14 | the observation operators; VOI |
| `registries/elicitation_protocols.toml` | elicitation protocols (`RuleId`): treatment, stand type, age and dose grid, expert count; each entry is an `ElicitationRecord` (FMT-ELICIT-1) by `Principal::Human` only | §15.3–§15.4 | `Elicited` response cards (ADR-REG-04); admission (§29.4) |
| `registries/baselines.toml` | the frozen baseline slate BL-0…BL-7 | §27.8 | gym admission |
| `registries/tasks.toml` (FMT-TASK-1) | gym task contracts: frozen confirmation terms per task | §27.4 | `qual:admin` campaign open; gym admission |
| `registries/truth_families.toml` | truth-family versions: digest, lineage, axis, admitted members, conditions, sealed commitments, status | §27.6 | sealed world draws; 620 on an unadmitted member |
| `registries/kpis.toml` | company-tier KPI definitions (`KpiDef`: formula, basis, pinned `rules_version` for FFO/AFFO) | §26 | `fforest-market::market`; §18.9 cards and P4 mandates |
| `registries/gates.toml` (FMT-GATE-1) | gate definitions (threshold, pass probabilities, milestone, armed kill, alias); records are FMT-GATEREC-1 ledger entries | §36.1 | the §36 table; GATE-REG-01; milestone close |
| `registries/lifts.toml` | lifted files with origin repo, commit, path and blob hash | §31.7 | GATE-LIFT-01 |
| `registries/allowlist.toml` | crates, directories and verbs unlocked per milestone | §31 | GATE-SCOPE-01 |
| `registries/kernels.toml` | kernels with determinism class and cost budget | §12, §27.14 | `check-det`; cost gates |
| `registries/upstream_asks.toml` | UA-* asks with "what forestry does until it lands" | §32, §34 | substrate drift record (GATE-SUB-02) |
| `registries/sources.toml` (FMT-DATASRC-1) | data sources with vintage, licence tier, paywall and observation flag | §33.7, App. E | `fforest-ingest`; `fforest data catalog` |
| `registries/requirements.toml` (FMT-REQSET-1) | obligation requirement sets: edition, binding, locator, applicability | §23.4 | `fforest-obligations` |
| `registries/signature_acts.toml` | acts that need a named human signature, per class and jurisdiction | §28.6 | `fforest-authz`; OPEN-AUTH-2 |
| `registries/sod_policy.toml` | per action class: preparer and approver roles, independence, approver evidence, worlds | §28.9 | `fforest-authz`; 318 on a breach |
| `registries/noclaim_allowlist.toml` | technical phrases exempt from G-NOCLAIM-1, each naming its technical object | §11.5 | the no-claim lint; FFOREST-REF-491 |
| `registries/attacks.toml` | the GATE-SEAL-01 battery: ≥ 20 attacks plus the M1 additions | §27.20, §35.3 | GATE-SEAL-01 |
| `registries/layers.toml` | each crate and boundary module's layer (S0, K, S1, …) | §31.5 | GATE-LAYER-01 |
| `registries/tax_rules.toml` (FMT-TAXRULE-1) | tax rule editions for after-tax scores (§194, §611, §631) | §25.4 | GATE-ACCT-01 |
| `registries/distribution_targets.toml` (FMT-DISTTGT-1) | owner-signed release targets, empty by default | §30.7 | G-RIDER; FFOREST-REF-269 |
| `registries/claim_ceiling.toml` | claim × milestone × condition gate, generated from §40.7 | §40.1 | G-CEIL-1 |
| `franken-stack.lock` (FMT-STACK-1) | one row per foundation: posture, closure, pin, `candidate` or `admitted` with evidence | §30.6 | GATE-SUB-01 |

### H.2 Persisted formats

A persisted format is a byte- or row-level contract that is stored in the ledger, the CAS or a registry. Each one is
versioned, and a version change is an ADR, never a silent edit. The table is generated from the part registers.

| Format / registry | What it persists | § |
|---|---|---|
| FMT-CLAIM-1 | Canonical immutable claim body with bounded typed provenance | 7.4 |
| FMT-ENV-1 | Envelope | 11.4 |
| FMT-FCST-1 | Immutable forecast record with info-set manifest | 10.6 |
| FMT-SNAP-1 | Resolution-source snapshot: release, published bounds, mirror, witness | 12.4 |
| FMT-LEDGER-1 | Ledger record, CRC32C segment frames, committed head | 12.4 |
| FMT-CAS-1 | CAS object (4 MiB chunks, fanout 16, root last) | 12.4 |
| FMT-ANCHOR-1 | Anchor high-water-mark vector | 12.4 |
| FMT-CERT-1 | Certificate: inputs, semantics, build, seeds, class, output and trace | 12.4 |
| FMT-WITNESS-1 | External witness receipt (head, manifest, time bounds) | 12.4 |
| FMT-LB-1 | Landbase table byte layout with BLAKE3 root | 13.4 |
| FMT-BELIEF-1 | Persisted belief, family, card, update and roll-forward records | 14.4 |
| FMT-REGIME-1 | Persisted RegimeSpec, RegimeColumn digests, LegalityReceipt | 15.4 |
| FMT-ELICIT-1 | ElicitationRecord: protocol, elicitor, experts' 5th–95th intervals; band = their hull | 15.4 |
| FMT-PLANCERT-1 | Persisted ScheduleProblem, PlanCertificate, RowCheckReceipt | 16.4 |
| FMT-OFFER-1 | Persisted SaleContract, FixedOutletPrice, OutletOffer, QuoteBook | 17.9 |
| FMT-LOT-1 | Persisted Lot, CustodyEvent, DispatchReservation (§28), ReconciliationRecord, RecognitionEvent | 17.9 |
| FMT-MILLCARD-1 | Persisted mill cards, kiln envelope/surface and fibre balance | 18.9 |
| FMT-MKTOBS-1 | Persisted MarketObservation, TradeMeasure, ResponseFamily (ResponseModel), MarketEvent | 19.9 |
| FMT-CAPPROG-1 | ValueOpinion, ContinuationSpec, CashflowLine, CapitalCandidate, CapitalProgram, ProgramResult | 20.8 |
| FMT-DECCARD-1 | Persisted DecisionCard, OperatingPlan, PlanOfRecord, PlanLine, MandateCard, CompanyPeriod | 26.8 |
| FMT-EVENTSET-1 | EventSetManifest (window, blocks, sources, held-out keys, absent cells) | 21.6 |
| FMT-PROTOCOL-1 | `registries/protocols.toml` row (hash and locator, no bytes) | 22.4 |
| FMT-REQSET-1 | `registries/requirements.toml` row (set, edition, binding, locator, effects) | 23.4 |
| FMT-TAXRULE-1 | `registries/tax_rules.toml` row (citation, status, dates, filer, kernel) | 25.4 |
| FMT-FAKEY-1 | logical key `fforest1:…:g<gen>:p<part>`; wire key `fforest1:` + base64url SHA-256 | 25.4 |
| FMT-FAINTENT-1 | signed canonical FA intent, shared by live and outbox paths | 25.4 |
| FMT-POLICY-1 | PolicyArtifact IR | 27.4 |
| FMT-CREQ-1 | ConfirmationRequest | 27.4 |
| FMT-TASK-1 | TaskContract row of tasks.toml (frozen confirmation terms) | 27.4 |
| FMT-RECEIPT-1 | Confirmation receipt | 27.4 |
| FMT-WORLDSPEC-1 | Sealed world specification | 27.4 |
| FMT-TRANSCRIPT-1 | Campaign transcript with signed heads | 27.7 |
| FMT-ACLASS-1 | Action-class registry row | 28.6 |
| FMT-MANDATE-1 | Mandate | 28.6 |
| FMT-RESERVE-1 | Plan-line reservation with lease | 28.6 |
| FMT-EFFECT-1 | PreparedEffect | 28.6 |
| FMT-RATIFY-1 | Plan-of-record ratification | 28.6 |
| FMT-SCORECARD-1 | Author scorecard | 28.10 |
| FMT-VERBS-1 | Verb registry row schema | 29.4 |
| FMT-BRIEF-1 | Deterministic brief | 29.8 |
| FMT-STACK-1 | franken-stack.lock | 30.6 |
| FMT-LIFT-1 | lifts.toml rows | 31.7 |
| FMT-ALLOW-1 | allowlist.toml | 31.8 |
| FMT-CARDPIN-1 | bundle pin manifest | 32.10 |
| FMT-CARDCONV-1 | card_conventions.toml rows | 32.5 |
| FMT-SURF-1 | reduced-surface artifact | 32.8 |
| FMT-DISTTGT-1 | distribution_targets.toml | 30.7 |
| FMT-ASK-1 | upstream_asks.toml | 34.4 |
| FMT-DATASRC-1 | Persisted DataSourceRecord, LicenceSet, and MirrorReceipt manifest schema in fforest-core::data_contract | 33.4 |
| FMT-CORPUS-1 | Persisted ValidationCorpusManifest schema with synthetic bit, LicenceSet, and notice_bundle_sha256 | 33.4 |
| FMT-NOTICE-1 | Machine-generated per-export attribution NOTICE bundle for T2OpenAttribution sources | 33.4 |
| FMT-DIALECT-1 | registries/dialects.toml column-to-Qty unit, basis, support, CRS, and timezone contract | 33.4 |
| FMT-MILLEVT-1 | registries/mill_events.toml dated mill opening/closure/curtailment rows with primary-doc sha256 | 33.8 |
| FMT-MILLU-1 | AnalogMillUniverse synthesized mill-universe crossing in fforest-core::data_contract | 33.8 |
| FMT-GATE-1 | registries/gates.toml gate definitions (threshold, pass probabilities, milestone, armed kill) | 36.1 |
| FMT-GATEREC-1 | GateMeasurementRecord ledger entry: definition digest, run index, command, build, verdict | 36.1 |
| FMT-ORACLE-1 | OracleCaptureRecord next to each oracle fixture: oracle, version, digests, command, reviewer | 35.2 |

## Appendix I. Refusal catalogue

A refusal is a typed, non-zero outcome. It carries a stable code, an exit status, the condition that fired it and,
where one exists, a registered fix command. Each refusal teaches the caller what to do next (§29.7).

**Exit codes** are §11.4's (spine §S10); exit 1 is never emitted, and franken_accounting's table is translated at
the bridge (§25.4).

**Code blocks.**
- Each part allocates codes inside its own spine block, and Appendix I consolidates them.
- A retired code keeps its line and points to its replacement; a code is never reused.
- When two parts describe the same condition, the part that owns the subject keeps the code and the other cites it.
- The blocks and sub-blocks are listed under the table. `xtask check-refusals` exits 8 on a duplicate code, exit 1,
  an exit outside the list above, or a code outside its owner's block.

The table below is generated from the part registers.

| Code | Name and condition | Exit | § |
|---|---|---|---|
| FFOREST-REF-101 | ConservationResidual, generic; owner codes fire instead | 8 | 9.5 |
| FFOREST-REF-102 | SupportMismatch | 3 | 9.5 |
| FFOREST-REF-103 | NonAdditiveAggregate | 3 | 9.5 |
| FFOREST-REF-104 | NonIdentifiable; names the separating measurement | 3 | 7.5 |
| FFOREST-REF-105 | BasisMismatch | 3 | 8.6 |
| FFOREST-REF-106 | LogRuleMix | 3 | 8.6 |
| FFOREST-REF-107 | UndeclaredUnitOrBasis | 3 | 8.6 |
| FFOREST-REF-108 | AvailabilityLookahead | 3 | 8.6 |
| FFOREST-REF-109 | UnregisteredConversion | 3 | 8.6 |
| FFOREST-REF-110 | UsageError: parse, verb, flag, argument or id-kind error | 2 | 11.4 |
| FFOREST-REF-111 | MoneyOutOfRange: value beyond FA's scale range | 3 | 8.6 |
| FFOREST-REF-113 | MeasurandFamilyMix | 3 | 7.5 |
| FFOREST-REF-114 | ClaimWorldMismatch | 3 | 7.5 |
| FFOREST-REF-115 | MoneyBasisMismatch | 3 | 8.6 |
| FFOREST-REF-116 | CurrencyWithoutFx | 3 | 8.6 |
| FFOREST-REF-117 | DiscountBasisMismatch | 3 | 8.6 |
| FFOREST-REF-118 | CalendarBoundaryMismatch | 3 | 8.6 |
| FFOREST-REF-119 | LandbaseVersionMismatch | 3 | 9.5 |
| FFOREST-REF-120 | SubFuzzJoin: FuzzedPoint below coarse support | 3 | 9.5 |
| FFOREST-REF-121 | UndeclaredRounding | 3 | 8.6 |
| FFOREST-REF-122 | AbsenceNotEvidence | 3 | 7.5 |
| FFOREST-REF-123 | TailFromMarginals (G-RISK-2) | 3 | 21.7 |
| FFOREST-REF-124 | RightsBundleConflict: incompatible uses stacked (G-CARB-3) | 3 | 22.7 |
| FFOREST-REF-125 | RuleEditionMix: mixed or unregistered edition (G-CARB-2) | 3 | 22.7 |
| FFOREST-REF-126 | Retired: see P2 §9.5 FFOREST-REF-101 ConservationResidual | 8 | 22.7 |
| FFOREST-REF-127 | PlacementOutsideMatchedClass (G-RISK-6) | 3 | 21.7 |
| FFOREST-REF-128 | TripleReconciled (G-CARB-4) | 3 | 22.7 |
| FFOREST-REF-129 | PoolBlockBasisMix: tax block and GAAP pool bases mixed | 3 | 25.5 |
| FFOREST-REF-130 | LandbaseNotConserved | 8 | 13.6 |
| FFOREST-REF-131 | InvalidGeometry | 3 | 13.6 |
| FFOREST-REF-132 | UnregisteredCrs | 3 | 13.6 |
| FFOREST-REF-133 | Retired: SupportFinerThanFuzz → P2 REF-120 (exit 3) or P5B REF-252 | 3 | 13.6 |
| FFOREST-REF-134 | AreaClassMerge | 3 | 13.6 |
| FFOREST-REF-135 | AmendmentBaseStale | 6 | 13.6 |
| FFOREST-REF-136 | TopologyUnknown | 3 | 13.6 |
| FFOREST-REF-137 | Retired: TransferredNotCertifiable → P5B FFOREST-REF-259 | 8 | 13.6 |
| FFOREST-REF-138 | TerrainSubgridMissing | 3 | 13.6 |
| FFOREST-REF-139 | GrammarTooLarge | 2 | 15.6 |
| FFOREST-REF-140 | IllegalActionSequence | 3 | 15.6 |
| FFOREST-REF-141 | RegenerationOmitted | 3 | 15.6 |
| FFOREST-REF-142 | TriggerUnobservable | 3 | 15.6 |
| FFOREST-REF-143 | NoResponseCard | 3 | 15.6 |
| FFOREST-REF-144 | MissingHoldColumn | 3 | 15.6 |
| FFOREST-REF-145 | UndebitedYield | 3 | 15.6 |
| FFOREST-REF-146 | RuleEditionUnknown | 3 | 15.6 |
| FFOREST-REF-147 | CarryUnstated | 2 | 15.6 |
| FFOREST-REF-148 | SharedRowViolation | 3 | 16.6 |
| FFOREST-REF-149 | BoundAbsent | 4 | 16.6 |
| FFOREST-REF-150 | LegalRowSoftened | 3 | 16.6 |
| FFOREST-REF-151 | CertificateStale | 6 | 16.6 |
| FFOREST-REF-152 | InstanceAboveQualifiedScale | 4 | 16.6 |
| FFOREST-REF-153 | SeparabilityVoid | 4 | 16.6 |
| FFOREST-REF-154 | Anticipative | 3 | 16.6 |
| FFOREST-REF-155 | UncheckedFeasibility | 8 | 16.6 |
| FFOREST-REF-156 | ScenarioFamilyUnfrozen | 3 | 16.6 |
| FFOREST-REF-160 | Per-load action under lump-sum, or one stem in two patterns per draw | 3 | 17.11 |
| FFOREST-REF-161 | Offer prerequisite unmet or spec mismatch; expiry is P4 324 / P2 214 | 3 | 17.11 |
| FFOREST-REF-162 | Observation, world draw or unadmitted feed used as an offer | 3 | 17.11 |
| FFOREST-REF-163 | Booking an unbookable route: closed node, or road class before `ready_at` | 3 | 17.11 |
| FFOREST-REF-164 | Retired: see P4 §28.14 FFOREST-REF-313 and 327, P2 §12.5 FFOREST-REF-214 StaleBasis | 6 | 17.11 |
| FFOREST-REF-165 | Lot conservation broken; specialises P2 101 | 8 | 17.11 |
| FFOREST-REF-166 | Gap beyond the hop bound; names the highest-VOI separating measurement | 4 | 17.11 |
| FFOREST-REF-167 | Merchantable volume vanishes | 3 | 17.11 |
| FFOREST-REF-168 | Retired: see P2 §7.5 FFOREST-REF-210 NoClaimInDomain, edge domain.region | 3 | 17.11 |
| FFOREST-REF-169 | Contract terms incomplete | 3 | 17.11 |
| FFOREST-REF-170 | Retired: see P2 §7.5 FFOREST-REF-210 NoClaimInDomain, edge domain.furnish | 3 | 18.11 |
| FFOREST-REF-171 | Capacity triple missing or out of order | 3 | 18.11 |
| FFOREST-REF-172 | Residue double-counted | 3 | 18.11 |
| FFOREST-REF-173 | Fibre balance fails to close; specialises P2 101 | 8 | 18.11 |
| FFOREST-REF-174 | Gain credited beyond the binding stage | 3 | 18.11 |
| FFOREST-REF-175 | Wrong cost basis for the decision | 3 | 18.11 |
| FFOREST-REF-176 | Kiln surface without a GATE-MILL-02 record, or cited for control/energy claims | 3 | 18.11 |
| FFOREST-REF-177 | Idle valued as costless | 3 | 18.11 |
| FFOREST-REF-178 | Timing-sensitive task without a NearRandomWalk condition, refused at freeze | 3 | 19.11 |
| FFOREST-REF-179 | Layer-2/3 price unlabelled or called calibrated | 3 | 19.11 |
| FFOREST-REF-180 | Announced measure applied as implemented | 3 | 19.11 |
| FFOREST-REF-181 | VAL stream (LDAF) used to fit or calibrate | 3 | 19.11 |
| FFOREST-REF-182 | Benchmark as exposure without basis bridge | 3 | 19.11 |
| FFOREST-REF-183 | Unsupported market-power claim | 3 | 19.11 |
| FFOREST-REF-184 | Financial hedge before milestone or without spec | 3 | 19.11 |
| FFOREST-REF-185 | Terminal value double-counted | 3 | 20.10 |
| FFOREST-REF-186 | Identity replay missing or failing | 8 | 20.10 |
| FFOREST-REF-187 | Acquisition or disposition without a reference class | 3 | 20.10 |
| FFOREST-REF-188 | Unmatched comp as point mark | 3 | 20.10 |
| FFOREST-REF-189 | Option value laundered | 3 | 20.10 |
| FFOREST-REF-190 | Finite cash shown as total value | 3 | 20.10 |
| FFOREST-REF-191 | Capital candidate incomplete, or a covenant without a tranche | 3 | 20.10 |
| FFOREST-REF-192 | Superseded parent digest | 6 | 26.10 |
| FFOREST-REF-193 | Mandate-eligible card without estimator | 3 | 26.10 |
| FFOREST-REF-194 | Slate changed without re-freeze | 6 | 26.10 |
| FFOREST-REF-195 | Required alternative or recourse missing | 3 | 26.10 |
| FFOREST-REF-196 | Retired: see P2 §8.6 FFOREST-REF-108 AvailabilityLookahead | 3 | 26.10 |
| FFOREST-REF-197 | Unpinned plan-line tolerance | 3 | 26.10 |
| FFOREST-REF-198 | QoE-flagged item in recurring metric | 3 | 26.10 |
| FFOREST-REF-199 | Task without mandate objective | 3 | 26.10 |
| FFOREST-REF-210 | NoClaimInDomain | 3 | 7.5 |
| FFOREST-REF-211 | NotObservable, only when a verb demands a number | 3 | 7.5 |
| FFOREST-REF-212 | OutsideAoa | 3 | 7.5 |
| FFOREST-REF-213 | CalibrationRequired | 3 | 7.5 |
| FFOREST-REF-214 | StaleBasis | 6 | 12.5 |
| FFOREST-REF-215 | ConflictedSources | 3 | 7.5 |
| FFOREST-REF-216 | RedactedInput | 3 | 7.5 |
| FFOREST-REF-217 | DanglingReference | 6 | 12.5 |
| FFOREST-REF-218 | DigestMismatch | 8 | 12.5 |
| FFOREST-REF-219 | ReplayDivergence | 8 | 12.5 |
| FFOREST-REF-220 | DeterminismClassInsufficient | 3 | 12.5 |
| FFOREST-REF-221 | UnregisteredForecast | 3 | 10.8 |
| FFOREST-REF-222 | RegisteredAfterAvailability | 3 | 10.8 |
| FFOREST-REF-223 | ForecastAmendmentForbidden | 6 | 10.8 |
| FFOREST-REF-224 | BaselineMissing | 3 | 10.8 |
| FFOREST-REF-225 | UnanchoredForGate | 3 | 10.8 |
| FFOREST-REF-226 | LanePowerInsufficient | 3 | 10.8 |
| FFOREST-REF-227 | Retired: ResolutionSnapshotUnpinned → P5B FFOREST-REF-258 | 6 | 10.8 |
| FFOREST-REF-228 | HindcastAsProspective | 3 | 10.8 |
| FFOREST-REF-229 | PooledAuthors | 3 | 10.8 |
| FFOREST-REF-230 | MixedTestRegime | 3 | 10.8 |
| FFOREST-REF-231 | ScoreOutsideLossSpan | 3 | 10.8 |
| FFOREST-REF-232 | HandEnteredCalibration | 3 | 10.8 |
| FFOREST-REF-233 | EnvelopeFlagViolation | 8 | 11.5 |
| FFOREST-REF-234 | DisclosureGradeRefused | 3 | 7.5 |
| FFOREST-REF-235 | MissingPrincipal: record admitted without a Principal | 3 | 12.5 |
| FFOREST-REF-236 | SourceNotIndependent: source shares the assertion's roots | 3 | 7.5 |
| FFOREST-REF-237 | NonExchangeableStrata: conformal strata not exchangeable | 3 | 10.8 |
| FFOREST-REF-238 | WriterFenced: batch below the cell's head epoch | 6 | 12.5 |
| FFOREST-REF-239 | PointForecast: point or zero-width forecast distribution | 3 | 10.8 |
| FFOREST-REF-240 | GateRecordRejected: gate record fails re-validation | 8 | 12.5 |
| FFOREST-REF-251 | BannedSourceT4 (exit 7): T4 paid, TMS-tainted, ODbL, GEE, or SK SFVI source rejected | 7 | 33.6 |
| FFOREST-REF-252 | StatutoryConfidentialityJoin (exit 7): 7 U.S.C. § 2276 FIA de-fuzz, TPO inversion, or NWOS disclosure | 7 | 33.6 |
| FFOREST-REF-253 | MissingAttributionOrTermsHash (exit 7): T2 export without NOTICE or missing terms_sha256 | 7 | 33.6 |
| FFOREST-REF-254 | AbsenceCoercedToZero (exit 3): missing coverage or redacted cell coerced to numeric zero | 3 | 33.6 |
| FFOREST-REF-255 | SinglePixelImputationClaim (exit 3): single 30 m TreeMap pixel treated as observed truth | 3 | 33.6 |
| FFOREST-REF-256 | ModelPriorAsObservation (exit 3): is_observation=false source promoted to Measured claim | 3 | 33.6 |
| FFOREST-REF-257 | FiaEvalidAggregationError (exit 3): FIADB query without EVALID or summing across EVALIDs | 3 | 33.6 |
| FFOREST-REF-258 | SnapshotUnpinned (exit 6): resolution or FiaPairCorpus fit lacks pinned snapshot_sha256 (absorbs retired P2 227, P3A 713) | 6 | 33.6 |
| FFOREST-REF-259 | SyntheticFixtureInRealGate (exit 8): synthetic: true or Transferred Landbase in real gate | 8 | 33.6 |
| FFOREST-REF-260 | UnregisteredDialect (exit 3): inbound file lacks row in registries/dialects.toml | 3 | 33.6 |
| FFOREST-REF-261 | QuarantineRowDrop (exit 8): quarantine dropped rows or violated row-conservation identity; unit/log-rule pooling is P2 105/106 | 8 | 33.6 |
| FFOREST-REF-262 | CrossDomainCalibrationPool (exit 3): calibration pools streams across distinct regions | 3 | 33.6 |
| FFOREST-REF-263 | Retired: UnderpoweredCalibrationClaim → P2 §10.8 FFOREST-REF-226 LanePowerInsufficient | 3 | 33.6 |
| FFOREST-REF-264 | T3BoundaryBreach (exit 7): in-process GPL/TIPSY link or raw copyrighted T3 export | 7 | 33.6 |
| FFOREST-REF-265 | ParcelPiiUnstripped (exit 7): parcel owner name or mailing-address token detected after quarantine | 7 | 33.6 |
| FFOREST-REF-266 | RealEntityAttribution (exit 7): synthetic artifact or AnalogMillUniverse names real company or Nation (absorbs retired P3C 411) | 7 | 33.6 |
| FFOREST-REF-267 | MissingRegisteredArtifact (exit 8): mirrored file or corpus member absent from CAS (blocks stand-in; replaces 551) | 8 | 33.6 |
| FFOREST-REF-268 | ResolverEndpointUnavailable (exit 5): scheduled resolver fetch failed or exceeded retry budget (replaces 554) | 5 | 33.6 |
| FFOREST-REF-269 | RiderConditionUnmet (exit 7): release omits/alters LICENSE:12–62 or targets off distribution_targets.toml (P5A G-RIDER) | 7 | 33.6 |
| FFOREST-REF-270 | VintageRevisionConflict (exit 6): retroactive source revision conflicts with bound OutcomeVintageRule | 6 | 33.6 |
| FFOREST-REF-271 | MillUniverseNotConserved (exit 8): analog capacities miss TPO receipts by > 0.1% or county frame exceeds CBP (§33.8) | 8 | 33.6 |
| FFOREST-REF-301 | MNPI wall | 7 | 28.14 |
| FFOREST-REF-302 | Tenant or fund wall | 7 | 28.14 |
| FFOREST-REF-303 | Basket-side wall | 7 | 28.14 |
| FFOREST-REF-304 | Missing human authority token | 7 | 28.14 |
| FFOREST-REF-305 | Exceeds mandate | 7 | 28.14 |
| FFOREST-REF-306 | Mandate expired or revoked | 7 | 28.14 |
| FFOREST-REF-307 | Signature act reserved for a human | 7 | 28.14 |
| FFOREST-REF-308 | World mismatch or implicit Real | 7 | 28.14 |
| FFOREST-REF-309 | Veto window open | 7 | 28.14 |
| FFOREST-REF-310 | Plan deviation beyond tolerance | 7 | 28.14 |
| FFOREST-REF-311 | Authority separation not proven | 7 | 28.14 |
| FFOREST-REF-312 | Structuring over window | 7 | 28.14 |
| FFOREST-REF-313 | Reservation exceeds line or shared resource | 7 | 28.14 |
| FFOREST-REF-314 | Same occurrence id, changed intent | 6 | 28.14 |
| FFOREST-REF-315 | Resend blocked while send pending | 6 | 28.14 |
| FFOREST-REF-316 | Receipt kind carries no release authority | 7 | 28.14 |
| FFOREST-REF-317 | Authority cannot waive unresolved hard requirement | 7 | 28.14 |
| FFOREST-REF-318 | Separation-of-duties violation | 7 | 28.14 |
| FFOREST-REF-319 | Use restriction | 7 | 28.14 |
| FFOREST-REF-320 | Public-lane authorship barred | 7 | 28.14 |
| FFOREST-REF-321 | Attenuation violation | 7 | 28.14 |
| FFOREST-REF-322 | Verb outside milestone allowlist or world | 2 | 28.14 |
| FFOREST-REF-323 | Untrusted text in a command position | 7 | 28.14 |
| FFOREST-REF-324 | Quote expired before release | 6 | 28.14 |
| FFOREST-REF-325 | Real world closed | 7 | 28.14 |
| FFOREST-REF-326 | Class not mandatable: quote life < veto window | 7 | 28.14 |
| FFOREST-REF-327 | Reservation lease lapsed before release | 6 | 28.14 |
| FFOREST-REF-328 | Unknown send closed without evidence | 7 | 28.14 |
| FFOREST-REF-329 | No outbox in Replay or Shadow | 7 | 28.14 |
| FFOREST-REF-330 | RoleRequired: verb reserved for a named role | 7 | 28.14 |
| FFOREST-REF-331 | Plan line stale: unit obligation epoch moved | 6 | 28.14 |
| FFOREST-REF-401 | CounterfactualNotObservable: asked above its ceiling (G-CARB-1) | 3 | 22.7 |
| FFOREST-REF-402 | ContrastOnly: physics lane asked for an absolute probability (G-RISK-5) | 3 | 21.7 |
| FFOREST-REF-403 | StaleHazardLandscape: product predates the unit's disturbance (G-RISK-4) | 6 | 21.7 |
| FFOREST-REF-404 | Retired: see P2 §7.5 UnbudgetedUnknowns, FFOREST-REF-490 | 3 | 21.7 |
| FFOREST-REF-405 | Retired: see P2 §7.5 FFOREST-REF-122 AbsenceNotEvidence | 3 | 21.7 |
| FFOREST-REF-406 | Retired: see P2 §11.5 NoClaimWording, FFOREST-REF-491 | 3 | 21.7 |
| FFOREST-REF-407 | Retired: see P2 §11.5 NoClaimWording, FFOREST-REF-491 | 3 | 23.5 |
| FFOREST-REF-408 | LegalConstraintPriced (G-OBL-3) | 3 | 23.5 |
| FFOREST-REF-409 | PlanCrossesRequirement: law-bound requirement crossed (G-OBL-3) | 7 | 23.5 |
| FFOREST-REF-410 | SovereignDataWithoutAgreement (G-SOV-1) | 7 | 23.5 |
| FFOREST-REF-411 | Retired: see P5B §33.6 FFOREST-REF-266 RealEntityAttribution | 7 | 23.5 |
| FFOREST-REF-412 | DeterminationRequired: a human-role transition (INV-OBL-2) | 7 | 23.5 |
| FFOREST-REF-413 | RequirementInputUnknown: a requirement input is `unknown` | 3 | 23.5 |
| FFOREST-REF-414 | ContractorQualificationUnverified | 7 | 24.5 |
| FFOREST-REF-417 | Retired: see P2 §8.6 FFOREST-REF-109 UnregisteredConversion | 3 | 24.5 |
| FFOREST-REF-418 | AgentExtractionNotReconciled | 3 | 24.5 |
| FFOREST-REF-419 | Retired: see P2 §7.5 FFOREST-REF-104 NonIdentifiable | 3 | 24.5 |
| FFOREST-REF-420 | MachineCommandRefused | 7 | 24.5 |
| FFOREST-REF-421 | Retired: see P4 §28.14 FFOREST-REF-315 | 6 | 24.5 |
| FFOREST-REF-422 | Retired: see P4 §28.14 FFOREST-REF-314 | 6 | 24.5 |
| FFOREST-REF-490 | UnbudgetedUnknowns: no admissible UU term (G-UU) | 3 | 7.5 |
| FFOREST-REF-491 | NoClaimWording: banned wording (G-NOCLAIM-1) | 3 | 11.5 |
| FFOREST-REF-492 | ClaimAboveCeiling: above the milestone ceiling (P7 G-CEIL-1) | 3 | 11.5 |
| FFOREST-REF-501 | FaBalanceNotAuthoritative: no FA certificate | 3 | 25.5 |
| FFOREST-REF-502 | EvidenceTripleIncomplete | 7 | 25.5 |
| FFOREST-REF-503 | PostingGranularityRefused: per-load or quantity-leg posting | 3 | 25.5 |
| FFOREST-REF-504 | FaUnavailable: FA environment or foundation failure; intent held | 5 | 25.5 |
| FFOREST-REF-505 | FaContractMismatch: pin, signature or reply drift before `Sent` | 8 | 25.5 |
| FFOREST-REF-506 | FaOutcomeUnknown: unproven after `Sent`; reconcile by key | 9 | 25.5 |
| FFOREST-REF-507 | FaRejected: FA refusal, in `cause` | 3, 6 or 7 by FA exit | 25.5 |
| FFOREST-REF-508 | PolicyObjectMissing | 7 | 25.5 |
| FFOREST-REF-509 | UnverifiedTaxRule: `[U]` rule outside Sim | 3 | 25.5 |
| FFOREST-REF-510 | AfterTaxWithoutEntityGraph | 3 | 25.5 |
| FFOREST-REF-511 | UnrealizedProfitNotEliminated | 3 | 25.5 |
| FFOREST-REF-512 | MetricWithoutRulesVersion | 3 | 25.5 |
| FFOREST-REF-513 | ForestryTaxInputIneligible: basis, stock or §631 eligibility fails | 3 | 25.5 |
| FFOREST-REF-514 | RelatedPartyTransferUnevidenced: no index, comparable or authority | 7 | 25.5 |
| FFOREST-REF-515 | SecondRuntimeId | 8 | 30.9 |
| FFOREST-REF-516 | CxOutsideRuntime | 8 | 30.9 |
| FFOREST-REF-517 | FeatureGateInForestry | 8 | 30.9 |
| FFOREST-REF-518 | DependencyRowIncomplete | 8 | 30.9 |
| FFOREST-REF-519 | LiftDrift | 8 | 30.9 |
| FFOREST-REF-520 | SiblingTypeInFormat | 8 | 30.9 |
| FFOREST-REF-521 | Retired: see P5B 269 | 7 | 30.9 |
| FFOREST-REF-522 | ClosureCrossing | 8 | 30.9 |
| FFOREST-REF-523 | NotOnAllowlist | 8 | 31.9 |
| FFOREST-REF-524 | LayerBackEdge | 8 | 31.9 |
| FFOREST-REF-525 | ContractIncomplete | 8 | 31.9 |
| FFOREST-REF-526 | OracleToolUnpinned | 6 | 30.9 |
| FFOREST-REF-527 | RegistryOutsideSubset | 8 | 30.9 |
| FFOREST-REF-530 | CardPinMismatch | 6 | 32.11 |
| FFOREST-REF-531 | CardBasisUnmapped | 3 | 32.11 |
| FFOREST-REF-532 | CardIncompleteForLaw | 3 | 32.11 |
| FFOREST-REF-533 | SurfaceOutsideValidity | 3 | 32.11 |
| FFOREST-REF-534 | SurfaceProvenanceMismatch | 6 | 32.11 |
| FFOREST-REF-535 | WorkerClosureUndeclared | 3 | 32.11 |
| FFOREST-REF-536 | WorkerUnavailable | 5 | 32.11 |
| FFOREST-REF-537 | UpstreamCardNotLanded | 6 | 32.11 |
| FFOREST-REF-538 | SpatialObservationInCard | 3 | 32.11 |
| FFOREST-REF-539 | CardRowMalformed | 8 | 32.11 |
| FFOREST-REF-551 | Retired: MissingRegisteredArtifact → FFOREST-REF-267 | 8 | 33.6 |
| FFOREST-REF-552 | Retired: ArtifactDigestMismatch → P2 §12.5 FFOREST-REF-218 DigestMismatch | 8 | 33.6 |
| FFOREST-REF-553 | OracleLanePreprocessorFailure (exit 5): Month 0–2 external GIS oracle or FVS subprocess failure | 5 | 33.6 |
| FFOREST-REF-554 | Retired: ResolverEndpointUnavailable → FFOREST-REF-268 | 5 | 33.6 |
| FFOREST-REF-560 | Retired: see P3C 505 | 8 | 30.9 |
| FFOREST-REF-561 | Retired: see P3C 505 (exit 8) or 506 | 8 | 30.9 |
| FFOREST-REF-562 | Retired: see P3C 506 | 9 | 30.9 |
| FFOREST-REF-563 | FaLinkRefused | 8 | 30.9 |
| FFOREST-REF-570 | McpCliMismatch | 6 | 30.9 |
| FFOREST-REF-571 | McpEnvelopeLost | 5; 9 after execute | 30.9 |
| FFOREST-REF-601 | Truth access outside the sealer | 7 | 27.18 |
| FFOREST-REF-602 | Request scored before commit | 6 | 27.18 |
| FFOREST-REF-603 | Cluster reuse | 8 | 27.18 |
| FFOREST-REF-604 | Score without family digest | 3 | 27.18 |
| FFOREST-REF-605 | State outside declared domain, no hook | 3 | 27.18 |
| FFOREST-REF-606 | Infeasible action | 3 | 27.18 |
| FFOREST-REF-607 | Requirement edge, Indeterminate | 3 | 27.18 |
| FFOREST-REF-608 | Horizon or sealed-parameter leak | 7 | 27.18 |
| FFOREST-REF-609 | Caller-supplied terminal value | 3 | 27.18 |
| FFOREST-REF-610 | Aggregate result before close | 6 | 27.18 |
| FFOREST-REF-611 | Invalid request | 2 | 27.18 |
| FFOREST-REF-612 | Ineligible candidate | 3 | 27.18 |
| FFOREST-REF-613 | Insufficient power within budget | 3 | 27.18 |
| FFOREST-REF-614 | Spend-ledger reset attempt | 7 | 27.18 |
| FFOREST-REF-615 | Claim exceeds its lane or score | 3 | 27.18 |
| FFOREST-REF-616 | Caller-chosen cluster or seed | 7 | 27.18 |
| FFOREST-REF-617 | BL-7 oracle outside KA worlds | 3 | 27.18 |
| FFOREST-REF-618 | Sealer separation absent | 7 | 27.18 |
| FFOREST-REF-619 | Fixture without held-out lineage | 3 | 27.18 |
| FFOREST-REF-620 | Truth member without admission record | 3 | 27.18 |
| FFOREST-REF-621 | Model parameter not agent-settable | 7 | 27.18 |
| FFOREST-REF-622 | Snapshot/restore in evaluation | 7 | 27.18 |
| FFOREST-REF-623 | Campaign blocked: foil beats reference | 8 | 27.18 |
| FFOREST-REF-624 | Interpreter limit exceeded | 3 | 27.18 |
| FFOREST-REF-625 | Request key reused with a changed digest | 6 | 27.18 |
| FFOREST-REF-626 | Campaign not open or closed | 6 | 27.18 |
| FFOREST-REF-627 | Stale quote: ledger head moved | 6 | 27.18 |
| FFOREST-REF-700 | NoClaimInDomain | 3 | 14.6 |
| FFOREST-REF-701 | GrowthStepResidual | 8 | 14.6 |
| FFOREST-REF-702 | PartialCycleUnsupported | 3 | 14.6 |
| FFOREST-REF-703 | UnpairedContrast | 3 | 14.6 |
| FFOREST-REF-704 | NonIdentifiable, names the separating measurement | 3 | 14.6 |
| FFOREST-REF-705 | UnlabelledBoardFeet | 3 | 14.6 |
| FFOREST-REF-706 | ProjectionIsNotEvidence | 3 | 14.6 |
| FFOREST-REF-707 | Retired: EvalidMix → P5B FFOREST-REF-257 | 3 | 14.6 |
| FFOREST-REF-708 | MechanismAxesDeclared | 3 | 14.6 |
| FFOREST-REF-709 | OracleOutputAsEvidence | 3 | 14.6 |
| FFOREST-REF-710 | DisaggregationMismatch | 8 | 14.6 |
| FFOREST-REF-711 | RollForwardResidual | 3 | 14.6 |
| FFOREST-REF-712 | PreferredFamilyUnsupported | 3 | 14.6 |
| FFOREST-REF-713 | Retired: SnapshotUnpinned → P5B FFOREST-REF-258 | 6 | 14.6 |
| FFOREST-REF-714 | VoiObservationModelMissing | 3 | 14.6 |
| FFOREST-REF-715 | QmcDimensionExceeded | 3 | 14.6 |

Blocks (spine §S10): 100–199 domain law and semantic; 200–299 evidence, data, licence, confidentiality, provenance,
staleness; 300–399 authority, mandate, walls, SoD, release; 400–489 claim limits (risk, carbon, obligations); 490–499
Part II claim-limit guards; 500–599 integration: FA bridge, FrankenSim worker, external oracles, MCP sidecar; 600–699
gym; 700–799 forest state, growth and inventory. Sub-blocks: 201–249 Part II (§7–§12) and 250–299 the P5B data lane
(§33, App. F); 501–514 the P3C FA bridge (§25), 515–549 and 560–599 P5A (substrate, worker, oracles, MCP transport),
and 550–559 P5B, where only 553 is live and the rest are retired.
