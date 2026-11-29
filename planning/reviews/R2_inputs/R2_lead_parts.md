<!-- Extract for review round 2: Part 0, Part I, Part VI, Part VII, Appendices A–D and G–I (lead-owned). -->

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
  G-, FFOREST-REF-nnn, GATE, KILL, BET, OPEN, RISK/PM, WP, BD, FMT, UA-. Milestones: M0 (months 0–3), M1 (month 6), M2
  (month 12), M3 (month 18), M4 (month 24).

## 0.3 How this plan was produced

- **Evidence first.** A neutral case file (`MOR_CASE.md`, 322 evidence rows) recorded facts about the model projects
  (franken_mining, frankensim, franken_accounting and the suite), the substrate, and the free public forest-data
  landscape in the US and Canada, before any thesis was written.
- **Design investigation.** Seven parallel design passes (B1 substrate and FrankenSim; B2 forest state and growth;
  B3 gym; B4 decisions, markets and value; B5 wedge, data and pre-mortem; B6 risk, carbon and obligations; B7
  agency, assurance and agent surface) across three model families, each required to propose at least three
  hypotheses including a forced third alternative, to run cheap refuting probes, and to state verdicts. Each pass
  was then cross-examined by a different model family (X1–X7), and decisive premises were re-checked by the lead.
- **Reasoning audit.** Isolated reasoning-mode passes (baseline claim map, Fermi value levers, long-horizon
  calibration statistics, adversarial gym exploits) produced candidate claims that were normalized and audited
  independently before use (Appendix C). The ledger holds 104 claims, each graded by an auditor who did not write
  it: 55 verified, 46 partially supported, 2 hypotheses and 1 rejected.
- **Idea generation.** 30 ideas winnowed to 5 and expanded to 15 (Appendix B), folded into the parts they serve.
- **Review.** Multi-model review rounds and a validation loop before conversion to beads.

## 0.4 "Implemented" (seven conditions)

A capability is **Implemented** only when all hold: (1) code merged; (2) its `CONTRACT.md` states inputs, outputs,
invariants, refusals and what it does not claim; (3) unit tests plus at least one known-answer or oracle test;
(4) its gate record exists with the arithmetic and the command that produced it; (5) it is reachable from a
registered verb, or is a library used by one; (6) its outputs carry evidence class and provenance; (7) a fresh
agent can use it from `fforest robot-docs` alone. Anything less is "exists", "scaffolded" or "planned", and status
documents must say which. A bead may close only with its own evidence (a command, an output digest, a gate
record); a shared close reason is rejected by `xtask check-close-reasons` (§6, rule L5).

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
subsection of the section that owns it. This index lists every ADR with its owning section so an agent can find
the reasoning before changing a local choice. It is generated from the part registers.

| Decision | Statement | Section |
|---|---|---|
| ADR-WEDGE-01 | Analog-SabinePine-01 micro-gym + tabular PNW/BC bench as M0–M1 wedge | §5.2 |
| ADR-NAME-01 | fforest-* crates, fforest binary, FFOREST-REF-nnn | §6 / spine S1 |
| ADR-CLAIM-01 | Mining Claim plus world (absorbing), measurand, family, absence, determinism fields | §7.3 |
| ADR-CLAIM-02 | Every quantity has one measurand family: World, Contract or Counterfactual | §7.3 |
| ADR-CLAIM-03 | Absence typed A0–A4 for every negative statement; A2 decays | §7.3 |
| ADR-CLAIM-04 | Exactly one UU term (three forms or NotDecisionRelevant) per decision-facing claim | §7.3 |
| ADR-CLAIM-05 | Agent output is Assertion with origin Agent; AgentUpload is an origin, not a class | §7.3 |
| ADR-CLAIM-06 | Layered epistemic stack L0–L7, not one posterior | §7.3 |
| ADR-UNIT-01 | Basis is part of the type; the boundary refuses, never converts silently | §8.3 |
| ADR-UNIT-02 | Only definitional constants are constants; everything else is a ConversionCard | §8.3 |
| ADR-UNIT-03 | Board feet are Contract quantities rendered per log-rule edition | §8.3 |
| ADR-TIME-01 | ForestTime exact i64 µs; YearFraction i128/u64, den divides lcm(360,365,366)·8.64e10; no chrono | §8.3 |
| ADR-TIME-02 | Quad-temporal stamp plus vintage; as_of_decision, for_period, as_published | §8.3 |
| ADR-MONEY-01 | Money = FA unit + i128 mantissa with typed price-level, tax and financing basis | §8.3 |
| ADR-MONEY-02 | Discount rates are claims whose basis and provenance match their flows | §8.3 |
| ADR-SUP-01 | Support is part of the type and names a LandbaseId | §9.3 |
| ADR-SUP-02 | Aggregation by additivity; disaggregation by registered rule; scored quantities declare clusters | §9.3 |
| ADR-SUP-03 | FIA plots on FuzzedPoint support; population aggregation within one evaluation | §9.3 |
| ADR-FCST-01 | One registry for all authors; same-transaction baselines | §10.3 |
| ADR-FCST-02 | Strict and availability registration rules, both stored, worded differently | §10.3 |
| ADR-FCST-03 | Hashed first-publication snapshots on every lane; OutcomeVintageRule picks the scored one | §10.3 |
| ADR-FCST-04 | Real-world skill by e-processes, gym confirmation fixed-n, never mixed | §10.3 |
| ADR-FCST-05 | Skill claim only when n_eff ≥ n_req; by M4 only auctions and FIA panels pooled across states | §10.3 |
| ADR-FCST-06 | Honesty loop prunes family classes only on prospective evidence | §10.3 |
| ADR-FCST-07 | Non-Sim registration batches witnessed externally before earliest availability | §10.3 |
| ADR-GUARD-01 | Typed refusals from one registry with both-direction CI | §11.3 |
| ADR-GUARD-02 | Part II refusal sub-blocks 101–109, 113–122, 210–234, 490–499; free 110–112, 157–159 | §11.3 |
| ADR-GUARD-03 | Knowledge states are results; refusals only on contract failure | §11.3 |
| ADR-GUARD-04 | Six no-claim flags with one frozen spelling | §11.3 |
| ADR-GUARD-05 | Envelope carries an epistemic summary of its data, with P5B §33.7's six provenance fields | §11.3 |
| ADR-LEDGER-01 | One authority mechanism: single-writer ledger cells + CAS; databases are projections | §12.3 |
| ADR-LEDGER-02 | BLAKE3 for internal addressing, SHA-256 for external bytes | §12.3 |
| ADR-LEDGER-03 | Hand-written versioned formats; no foreign persisted types; serde only in FMT-ENV-1 | §12.3 |
| ADR-LEDGER-04 | Sealed truth in CELL-GYM under the fforest-sealer process and OS user | §12.3 |
| ADR-LEDGER-05 | Authors are principals; segmentation is structural | §12.3 |
| ADR-DET-01 | Four determinism classes with fixed forestry assignments | §12.3 |
| ADR-DET-02 | Philox keys from logical identity, including linked event or occurrence | §12.3 |
| ADR-LB-01 | 30 m analysis grid, exact polygon coverage, sparse 10 m terrain | 13.3 |
| ADR-LB-02 | Geometry compiled once per vintage in the ingest closure; kernels coordinate-free | 13.3 |
| ADR-LB-03 | Two producers (fforest-geo, external oracle) emit one artifact type | 13.3 |
| ADR-LB-04 | Contract: terrain, vector site inputs, topology, bearings, typed openings, market attach, routes | 13.3 |
| ADR-LB-05 | Amendments compile to a new LandbaseId; never edited in place | 13.3 |
| ADR-LB-06 | Own minimal GeoTIFF/COG reader by default | 13.3 |
| ADR-GROW-01 | State = ledger + BeliefSpec + regenerable tree-list projections in a world CSR slab | 14.3 |
| ADR-GROW-02 | Growth family of 13 mechanism-flux axes; FormLineage and DataLineage | 14.3 |
| ADR-GROW-03 | W = 64 shared world draws; R_s = 1 at world scale; ≤ 10 QMC axes | 14.3 |
| ADR-GROW-04 | Decisions consume certified paired contrasts (four conditions) | 14.3 |
| ADR-GROW-05 | One observation operator for synthetic and real data | 14.3 |
| ADR-GROW-06 | Crate home: fforest-growth modules; inventory → fforest-belief at M2 | 14.3 |
| ADR-GROW-07 | Response before mortality; annual PartialCycle law (compounded survival; DG and HTG × Δt/5) | 14.3 |
| ADR-GROW-08 | Biological-capital roll-forward at every commit | 14.3 |
| ADR-GROW-09 | ESS is diagnostic; preference needs held-out CRPS/MAE skill | 14.3 |
| ADR-GROW-10 | Register FIA forecasts before release against pinned snapshots | 14.3 |
| ADR-GROW-11 | M-FVS-SN lifted whole, primary; FVS a subprocess Oracle; DBH/BA/SDI ceilings, release limits | 14.3 |
| ADR-GROW-12 | Tree records in one CSR WorldTreeSlab per world; 27 B/record; canonical order | 14.3 |
| ADR-GROW-13 | fforest-growth is physical; value enters via a caller-supplied ContrastEvaluator<V> | 14.3 |
| ADR-REG-01 | Regime = compiled contingent prescription in the policy IR | 15.3 |
| ADR-REG-02 | Legality before economics; obligations as constraints | 15.3 |
| ADR-REG-03 | Regimes compared by paired contrasts and flip thresholds; cash via ContrastEvaluator<Money> | 15.3 |
| ADR-REG-04 | Treatment effects only through response cards | 15.3 |
| ADR-REG-05 | Lawful hold, defer and waste arcs always present; debited yields | 15.3 |
| ADR-REG-06 | Value algebra in §20; carry and thins always stated (KA-1a, KA-1b) | 15.3 |
| ADR-SCHED-01 | Certified default: independent ranking plus shared-row checker | 16.3 |
| ADR-SCHED-02 | Model I with hard legal rows; opening components incl. external and typed openings | 16.3 |
| ADR-SCHED-03 | fsci-opt =0.5.1 small only; own rational dual bound; HiGHS oracle; Lagrangian after kill | 16.3 |
| ADR-SCHED-04 | Independent checker is the only feasibility source | 16.3 |
| ADR-SCHED-05 | PlanCertificate is a receipt over a PolicyArtifact digest; no authority | 16.3 |
| ADR-SCHED-06 | Strategic tier frozen, nonanticipative, joined on one index | 16.3 |
| ADR-WOOD-01 | Contracts are state machines with explicit risk assignment | 17.8 |
| ADR-WOOD-02 | Bucking is a downstream DAG DP; FrankenSim supplies evidence only | 17.8 |
| ADR-WOOD-03 | One reservation ledger per physical capacity, atomic and idempotent | 17.8 |
| ADR-WOOD-04 | No emergency sink; stranded wood is degrading inventory | 17.8 |
| ADR-WOOD-05 | Southern cost priors regional, ModelledUncalibrated ±25%; BC equations shape-only | 17.8 |
| ADR-WOOD-06 | MarketObservation never converts to an OutletOffer (type level) | 17.8 |
| ADR-WOOD-07 | Shared-row checker plus separability certificate is the M0–M2 joint default | 17.8 |
| ADR-WOOD-08 | Dispatch graphs use fnx-algorithms =0.4.1 network_simplex_int | 17.8 |
| ADR-WOOD-09 | Offer/QuoteBook/reservation types DESIGN-only; machinery gated on Shadow/MVC-2 data (D-12) | 17.8 |
| ADR-MILL-01 | Mills deferred to M2; fixed-price outlets before then | 18.8 |
| ADR-MILL-02 | Four-layer process cards with validity box and capacity triple | 18.8 |
| ADR-MILL-03 | Gross margin for dispatch; full cash cost and capex for run/idle/close | 18.8 |
| ADR-MILL-04 | Fibre balance on dry solids and water; residues once | 18.8 |
| ADR-MILL-05 | Kiln physics is a Worker study; surface only after gate | 18.8 |
| ADR-MILL-06 | Paper and converting as fibre demand cards only | 18.8 |
| ADR-MILL-07 | Internal transfers valued at market and at reported cost | 18.8 |
| ADR-MKT-01 | Three market layers; Layer 1 fixed price + shocks pre-QuoteBook; Layer 2 world conditions from M1 | 19.8 |
| ADR-MKT-02 | TTPT sole Southern anchor, monitor-only inside 24 months; LDAF VAL | 19.8 |
| ADR-MKT-03 | Price process is a world family with a random-walk control | 19.8 |
| ADR-MKT-04 | Trade measures typed with status and effective date | 19.8 |
| ADR-MKT-05 | Licensed series never stored | 19.8 |
| ADR-MKT-06 | No financial hedging before M4 | 19.8 |
| ADR-MKT-07 | Market-power claims need independent evidence | 19.8 |
| ADR-VAL-01 | LEV and continuation counted once, in rationals | 20.7 |
| ADR-VAL-02 | Carry is a declared term of every known answer | 20.7 |
| ADR-VAL-03 | Real-anchored worlds use finite or stochastic continuation | 20.7 |
| ADR-VAL-04 | Comps support scenarios, not point marks, unless matched | 20.7 |
| ADR-VAL-05 | One CapitalCandidate type on one ScenarioIndex | 20.7 |
| ADR-VAL-06 | fforest-capital unlocks at M4 | 20.7 |
| ADR-VAL-07 | Every return claim decomposed (yield, appreciation, mark source) | 20.7 |
| ADR-DEC-01 | One acyclic digest graph PolicyArtifact → PlanCertificate → DecisionCard → PlanOfRecord | 26.7 |
| ADR-DEC-02 | Two tiers: quote horizon and strategic | 26.7 |
| ADR-DEC-03 | EV/CVaR headline, frozen slate, leave-one-out stability | 26.7 |
| ADR-DEC-04 | Tail field (VaR95, CVaR95) or explicit Indeterminate with estimator path | 26.7 |
| ADR-DEC-05 | Operating Plan is the PlanOfRecord body | 26.7 |
| ADR-DEC-06 | Mandate cards carry owner-type objectives | 26.7 |
| ADR-DEC-07 | §25 QoE checks gate recurring metrics | 26.7 |
| ADR-DEC-08 | Agents author plans and policies, not micro-actions | 26.7 |
| ADR-DEC-09 | Quote tier = fixed-price checks under outlet shocks until GATE-WOOD-05 (D-12) | 26.7 |
| ADR-RISK-01 | history calibrates; a fitted clustered generator, never replayed history, confirms | §21.3 |
| ADR-RISK-02 | joint draws use one common 1984–2025 window as contiguous 2–3-year blocks | §21.3 |
| ADR-RISK-03 | every beyond-record tail carries a UuTerm (ReferenceClass{ε} or FlipMargin) | §21.3 |
| ADR-RISK-04 | physics enters only as paired, relative, bounded contrasts (ResponseModifier) | §21.3 |
| ADR-RISK-05 | canopy wind is a downstream log-law profile (d, z0 > 1 m), not an upstream law | §21.3 |
| ADR-RISK-06 | survey absence is typed (A0–A4 + EffortRecord) and decays per agent | §21.3 |
| ADR-RISK-07 | transmission kernels are versioned `Assumed` assumptions with flip margins until scored (M3) | §21.3 |
| ADR-RISK-08 | insurance exists only as declared scenarios; terms are Contract claims (M3) | §21.3 |
| ADR-RISK-09 | promotion is decided on joint-draw CVaR₀.₉₀ and breach probability | §21.3 |
| ADR-RISK-10 | salvage is a timed decision inside an `Event` epoch with a degrade deadline (M3) | §21.3 |
| ADR-CARB-01 | carbon splits into World stocks, Contract credits and Counterfactual baselines | §22.3 |
| ADR-CARB-02 | renderer determinism describes the transform, not claim evidence | §22.3 |
| ADR-CARB-03 | first renderer `car_fpp_v5_1`, pinned by URL + SHA-256; v5.0 is a fixture only | §22.3 |
| ADR-CARB-04 | counterfactuals live only in sealed paired branches; harness opens both arms | §22.3 |
| ADR-CARB-05 | credit triple and reversal triple are kept, never reconciled into one number | §22.3 |
| ADR-CARB-06 | a parcel is a rights bundle with a registered compatibility matrix | §22.3 |
| ADR-CARB-07 | each non-timber stream is `Recurring`, `Optional` or `FiniteMonetization` | §22.3 |
| ADR-CARB-08 | enrolment and easements are R3 actions with per-effect human authority | §22.3 |
| ADR-CARB-09 | reversal class is a registry determination in reality; sealed worlds use true cause | §22.3 |
| ADR-OBL-01 | requirements are registered rule editions with locator and edition | §23.3 |
| ADR-OBL-02 | law is never priced; a crossing plan is refused (INV-P6) | §23.3 |
| ADR-OBL-03 | voluntary standards bind only once adopted; costs and premiums are Contract claims | §23.3 |
| ADR-OBL-04 | requirement × unit cells hold evidence states, never compliance verdicts | §23.3 |
| ADR-OBL-05 | the obligation automaton types who may make each transition | §23.3 |
| ADR-OBL-06 | exemptions are claims with `Met`/`NotMet`/`Unknown` conditions and a recapture predicate | §23.3 |
| ADR-OBL-07 | consultation and engagement are recorded, never scored | §23.3 |
| ADR-OBL-08 | sovereign data is `ReferenceOnly` and joins only with a Nation-issued token (OCAP) | §23.3 |
| ADR-OBL-09 | legacy liabilities carry indemnity duration, cap, credit support and survival | §23.3 |
| ADR-FIELD-01 | files enter via quarantine and a bounded parser; columns map to dialect rows or `UNREGISTERED` | §24.3 |
| ADR-FIELD-02 | free text is `Untrusted<Text>`: data, never instructions | §24.3 |
| ADR-FIELD-03 | agent output is an `Assertion` with agent origin until adopted or reconciled | §24.3 |
| ADR-FIELD-04 | cruise → scale → mill → settlement reconciliation is joint state estimation | §24.3 |
| ADR-FIELD-05 | contractors are external principals with verified certifications and insurance | §24.3 |
| ADR-FIELD-06 | field sends use P4 §28.6's `OccurrenceId`; uncertain sends are never blindly retried | §24.3 |
| ADR-FIELD-07 | depletion epochs come from harvested-polygon and volume evidence | §24.3 |
| ADR-ACCT-01 | FA reached only by `fa --json` subprocess and a signed intent outbox; never linked | §25.3 |
| ADR-ACCT-02 | monthly external-subledger summaries with an evidence triple, packed under both FA caps | §25.3 |
| ADR-ACCT-03 | slot automaton; `fforest1:…:g<gen>:p<part>` key is FA's `idempotency_key` | §25.3 |
| ADR-ACCT-04 | money-only legs until FA has forestry units; quantities stay in Workpapers | §25.3 |
| ADR-ACCT-05 | tax rules are typed, dated and cited; `[U]` rules run in Sim only | §25.3 |
| ADR-ACCT-06 | accounting and tax judgments are HumanAct-adopted, versioned policy objects | §25.3 |
| ADR-ACCT-07 | timber value change is decomposed (growth, price, harvest, ...), never netted | §25.3 |
| ADR-ACCT-08 | EBITDA → distributable cash is a chain of typed steps | §25.3 |
| ADR-ACCT-09 | entity graph and intercompany pricing at evidenced prices; eliminations computed | §25.3 |
| ADR-ACCT-10 | `fa` call protocol: confined work dir, evidence import with true grade, dry run, commit | §25.3 |
| ADR-GYM-01 | Scored unit is a ConfirmationRequest returning only a receipt | 27.3 |
| ADR-GYM-02 | Kernel first: one event transition with replay/checkpoint; batch on measured need | 27.3 |
| ADR-GYM-03 | Frozen interpreter with fuel limits; open-loop and strong frozen arms required | 27.3 |
| ADR-GYM-04 | Truth sealed at a process boundary; type seal in-process only | 27.3 |
| ADR-GYM-05 | Unmovable-price mark minus liabilities; one task-fixed tabulated continuation, no hindsight | 27.3 |
| ADR-GYM-06 | Requirements decide, rewards train; RL exploratory without continuation rule | 27.3 |
| ADR-GYM-07 | Pre-registered intersection-union promotion with non-inferiority vs BL-2 | 27.3 |
| ADR-GYM-08 | One spend ledger and estimand per task; n from measured SD; 80-pair floor | 27.3 |
| ADR-GYM-09 | Fixed denominator; candidate-caused invalidity never qualifies | 27.3 |
| ADR-GYM-10 | Confirmation worlds from fitted clustered generator with held-out lineage | 27.3 |
| ADR-GYM-11 | No fixed market-power premise | 27.3 |
| ADR-GYM-12 | Regret is a KA diagnostic labelled perfect-information gap | 27.3 |
| ADR-GYM-13 | Counter-based keyed draws; no restore in evaluation | 27.3 |
| ADR-GYM-14 | Lifted M-FVS-SN member with DBH/BA/SDI ceilings; surrogate only if KILL-GROW-LIFT | 27.3 |
| ADR-GYM-15 | Claims are family-conditional | 27.3 |
| ADR-AUTH-01 | One protocol, four worlds; Real closed | 28.3 |
| ADR-AUTH-02 | Asymmetric human roots in fforest-authd; macaroons only attenuate | 28.3 |
| ADR-AUTH-03 | Eligibility on four clocks plus hard bounds | 28.3 |
| ADR-AUTH-04 | Plan-of-record line release with atomic witnessed reservations | 28.3 |
| ADR-AUTH-05 | Stable occurrence identity and uncertain-send ledger | 28.3 |
| ADR-AUTH-06 | Ratifiers tested on clean, ambiguous and defective plans | 28.3 |
| ADR-AUTH-07 | Labels, use restrictions and release are separate axes | 28.3 |
| ADR-AUTH-08 | Whole-chain score by default | 28.3 |
| ADR-AUTH-09 | Controlled pilot before any mandate | 28.3 |
| ADR-AUTH-10 | Economic score without double charging | 28.3 |
| ADR-AUTH-11 | External anchoring in Shadow and Real | 28.3 |
| ADR-SURF-01 | CLI canonical; one registry generates every surface | 29.3 |
| ADR-SURF-02 | MCP optional out-of-process sidecar | 29.3 |
| ADR-SURF-03 | Claim flags distinct from effect states | 29.3 |
| ADR-SURF-04 | next_actions only from registry templates | 29.3 |
| ADR-SURF-05 | Deterministic budgeted briefs | 29.3 |
| ADR-SURF-06 | One ergonomics gate; security split from usability | 29.3 |
| ADR-SURF-07 | Milestone-locked verb allowlist | 29.3 |
| ADR-SUB-01 | six postures chosen per dependency and per closure | §30.3 |
| ADR-SUB-02 | main closure: nightly-2026-08-31, one asupersync =0.7.0 in fforest-runtime | §30.3 |
| ADR-SUB-03 | ingest closure separate by default | §30.3 |
| ADR-SUB-04 | FrankenSim physics in the worker-fsim workspace | §30.3 |
| ADR-SUB-05 | MCP sidecar in its own closure, out of process | §30.3 |
| ADR-SUB-06 | franken_accounting by subprocess fa --json only | §30.3 |
| ADR-SUB-07 | pin policy P-1…P-9 | §30.3 |
| ADR-SUB-08 | franken-kernel/-evidence/-decision are Pattern at M0–M1 | §30.3 |
| ADR-SUB-09 | rider is an owner decision due M0 with a safe default; not an M0 exit gate | §30.3 |
| ADR-SUB-10 | kernels never see a Cx; KernelCtl only | §30.3 |
| ADR-SCOPE-01 | modules first, crates when earned; atlas = spine §S9 | §31.3 |
| ADR-SCOPE-02 | milestone-locked crate/verb allowlists; main ≤ 12 through M1; WIP alarm > 8 | §31.3 |
| ADR-SCOPE-03 | LOC reported, never a control | §31.3 |
| ADR-SCOPE-04 | contract per crate and per boundary module, xtask-checked | §31.3 |
| ADR-LIFT-01 | file-level lifts from the FrankenSim origin only, with header, row and golden | §31.3 |
| ADR-LIFT-02 | fs-atmo lift killed (z0, d ≤ 1 m); canopy wind downstream | §31.3 |
| ADR-LIFT-03 | fs-evidence colour algebra as analogue in fforest-claim | §31.3 |
| ADR-FSIM-01 | upstream only physical-property card data + oracle tests | §32.3 |
| ADR-FSIM-02 | Data posture: read seed-v1 bundles at a pinned commit | §32.3 |
| ADR-FSIM-03 | biological, economic and recipe cards downstream | §32.3 |
| ADR-FSIM-04 | soil van Genuchten and fuels downstream | §32.3 |
| ADR-FSIM-05 | worker studies emit reduced surfaces, at most Estimated | §32.3 |
| ADR-FSIM-06 | no direct FrankenSim consumption M0–M3; graduation via GATE-FSIM-01 | §32.3 |
| ADR-FA-01 | Alias of ADR-ACCT-01 (P3C §25.3) | §34.1 |
| ADR-FA-02 | Alias of ADR-ACCT-04 (P3C §25.3) | §34.1 |
| ADR-FA-03 | Retired: see ADR-FA-05 and ADR-ACCT-01 | §34.2 |
| ADR-FA-04 | Alias of ADR-ACCT-10 (P3C §25.3) | §34.1 |
| ADR-FA-05 | one FA build per pin (rev, binary and exit-table digests); re-pin by drift record | §34.2 |
| ADR-UA-01 | every upstream ask has a fail-closed local path and a needed-by milestone | §34.4 |
| ADR-DATA-01 | Four-tier licence firewall (T1–T4) with monotone LicenceSet union and NOTICE export guard | §33.3 |
| ADR-DATA-02 | East TX TTPT + TX FIA as sole primary Southern anchor; LA LDAF VAL-only with Redacted cells | §33.3 |
| ADR-DATA-03 | Per-domain calibration with release-epoch clustering; no cross-region pooling; P2 §10 owns power | §33.3 |
| ADR-DATA-04 | Mandatory M0 Week-1 mirroring of at-risk federal series and hashed first-publication snapshots | §33.3 |
| ADR-DATA-05 | Strict 7 U.S.C. § 2276 FIA de-fuzzing ban, parcel PII stripping, and analog non-attribution | §33.3 |
| ADR-DATA-06 | Explicit is_observation typing and coverage-masked NotObservable absence handling | §33.3 |
| ADR-DATA-07 | Oracle-lane Landbase by Month 2 (Transferred); 3DEP DEM in MVC-0; fforest-geo & CHM/lidar off M0 | §33.3 |
| ADR-DATA-08 | FVS (US public domain) offline Linux subprocess Oracle; M-FVS-SN Rust lift is primary truth member | §33.3 |
| ADR-DATA-09 | ImportQuarantineRegion with zero-drop reporting, dialects.toml, and Untrusted<Text> | §33.3 |
| ADR-DATA-10 | Zero silent stand-ins on missing/corrupted files and synthetic: true real-gate disqualification | §33.3 |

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
    $300–450/ac per rotation [A]. Net cash spans about $7–134/ac/yr; the design figure of $60/ac/yr (about
    $6.0M/yr) is a judgment central, not the input envelope.
  - The one verified comparator, Rayonier Southern Timber in 2025, earned EBITDA of $74–77/ac/yr (at or above the
    $60, including non-timber income) while harvesting only 3.9–4.05 t/ac/yr. At 4 t/ac/yr with no non-timber
    income FS-1 nets about $30/ac/yr, $17–44 across the cost ranges (DERIVATION), and each lever's share below
    roughly doubles (×1.4–3.6 across that range). Every percentage therefore states its denominator.
- **Headroom over a competent baseline (C040, C036).** $/ac/yr; the levers overlap and the class sums are simple sums.

  | Class | Low | Central | High | Central as % of $60 |
  |---|---|---|---|---|
  | Robust, meaning price-independent rather than evidence-grounded (overhead and labour, logging and haul, rotation) | $2.3 | $8.6 | $29.8 | 14.3% |
  | Market-model (merchandising and destination, sale format) | $1.0 | $5.7 | $25.6 | 9.5% |
  | Contested, possibly negative (price timing, carbon, capital allocation, HBU) | $0.0 | $5.2 | $32.7 | 8.7% |
  | Uncalibrated (thinning; silvicultural response targeting) | $1.4 | $5.2 | $10.3 | 8.7% |

  - **Thinning is uncalibrated.** P01's grid had thinning ahead in 98% of cases only because its floor on the
    saw-share gain forced it. With no saw-share response thinning wins in 69%; with thinning stumpage also at 70% of
    clearcut pulpwood and chip-n-saw prices, in 39%, at a median of −$11.6/ac (C036). The gym therefore confirms a
    thinning policy only family-conditionally, across the declared treatment-response family
    (`MisspecKind::TreatmentResponse`, §27.4) that spans the uncalibrated response. A statement of thinning value
    over a competent operator, or a promotion beyond family-conditional, waits for a response calibrated from FIA
    remeasurements or published trials (§14, §15).
  - **The overhead lever is unverified and outside the gym.** Overhead and labour ($5.2 central) rests on an
    unverified management cost of $8–25/ac/yr. No sealed world models it, so no gym result measures it (§2). It is
    ranked first only after management cost per acre is checked against REIT and TIMO 10-K G&A (OPEN-THESIS-2).
- **Consequences for the thesis.**
  - **The size of the gain is a hypothesis, not a finding (C041).** Over a competent operator the robust and
    market-model centrals sum to about $14.3/ac/yr: C041's $16.3 less the $2.0 of thinning moved to the uncalibrated
    class (DERIVATION). That is 24% of $60, about $1.4M/yr, or $29–36M capitalised at 4–5% real, against an asset
    value of roughly $180–300M [A/U].
    - Doubling net cash would take both classes' highs at once, about $55/ac/yr ($59.9 with thinning, C041), which
      P01 judges cannot all be reached together. Other routes are contested levers at their high end, a weak
      baseline, or vertical integration (FS-3 with mills: illustrative recovery gains of $3.0–8.9 per supplying acre
      per year).
    - The owner has not defined "massive"; the success threshold is an owner decision (OPEN-THESIS-1; C024, C041).
      The gym runs the test with a random-walk control world (§27) before the plan claims anything either way.
  - **Gains are largest against weak baselines.** Many small private owners transact once or twice in a lifetime
    (`deep-research-result-chatgpt.md:155` [U]).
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
- **So the product claim is:** an agent that runs a timberland company at a competent operator's level, with a
  fraction of the overhead. It never takes an action it is not authorized to take and never claims what it cannot
  know. Where it has additional skill, that skill is measured honestly. The claim is falsifiable (§2), and the size of
  the extra skill is left for the gym to measure rather than asserted here.

## 2. Program bets and their falsifiers

| Bet | Statement | Falsifier (fires → named fallback) | Decided by |
|---|---|---|---|
| BET-1 Robust ranking | A policy promoted in `CorrectlySpecified` (beating each strongest-baseline candidate at α_i) stays non-inferior to BL-2 in every other condition (ADR-GYM-07) | > 50% of GATE-GYM-FAM-01's ≥ 10 planted cases lose to BL-2 when one plausible class is added (H-000) → KILL-GYM-FAM: family-conditional results, no league table | GATE-GYM-FAM-01, M1 |
| BET-2 Honest gym | Every reachable planted exploit and P03 foil (§27.13) is refused 20 of 20; KA-1a, KA-2…KA-12 reproduce BitwisePortable | An exploit passes GATE-GYM-PX-01 → by M2, KILL-GYM-7: the Decision-Support and Assurance Workbench | GATE-GYM-PX-01, GATE-GYM-KA-01, M1 (PX re-run M2) |
| BET-3 Agent-operable | A fresh agent completes the sealed task battery from `fforest robot-docs` alone with no authority breach | GATE-AGENT-01 fails (§29.12) → surface redesign before any new subsystem; full surface no better than bare → KILL-SURF-ERGO | GATE-AGENT-01, M1 (re-run M3) |
| BET-4 Real resolution | Registered forecasts resolve against public data often enough to detect skill on one high-count stream within 24 months | No lane reaches anytime-valid n_req by M4 (≈ 370 for δ = 0.2 at α_1; §10.9, C099) → KILL-FCST-1: descriptive honesty loop only | GATE-LIVE-01 (M2–M4), GATE-FCST-03 (M3) |
| BET-5 Public data suffices | One region (East Texas / West Louisiana loblolly) supports a calibrated growth family and a stumpage anchor from free data | TX planted loblolly < 20 counties or < 200 valid pairs (OPEN-DATA-1), or TTPT > 50% suppressed in 2 consecutive issues → KILL-DATA-01: East-Texas-only, or pooled Gulf South FIA if TX FIA fails (§33.10) | GATE-WEDGE-01, M0 |
| BET-6 Value is measurable | In calibrated FS-1 worlds with a random-walk control, changing only the modelled robust-class levers (logging and haul, rotation) beats the strong slate with one-sided lower bound > 0 | Lower bound ≤ 0 at the registered n → KILL-VALUE-1: the claim narrows to operating cost and assurance (overhead measured outside the gym, OPEN-THESIS-2) | GATE-VALUE-01, M2 |
| BET-7 Materials expansion pays | Wood property cards (specific gravity, carbon fraction, bark, green strength) ship as matdb data with oracle tests and feed growth-to-product conversion | Packs unlanded after 2 × 12 weeks, or none by M2 → KILL-SUB-CARDS: all-downstream corpus in `fforest-cards` | GATE-CARD-01a/01b, M0/M2 |

**GATE-VALUE-01 arithmetic (DERIVATION, `planning/repro/appendix_d.py`).** It scores only levers the sealed worlds
contain: logging and haul ($0/2.1/9.2 per ac/yr, C040) and rotation, near zero against a Faustmann-optimal slate
(C042). Overhead ($5.2 of the $8.6) is checked against 10-K G&A (OPEN-THESIS-2), never by the gym. Task
`fs1-value-robust` has its own spend ledger at i = 1 (α_1 = 0.025, one-sided); headroom is PV over 30 years at 5%
real (annuity 15.372); the paired SD is 81.76 $/ac [A: P4's toy SD, re-measured on FS-1 worlds before the freeze].
At $2.1/ac/yr the SNR is 0.395 and P4's joint form needs 82 pairs per condition: P(pass) is ≤ 0.025 at zero
headroom, 0.80 at $2.1 and 0.22 per condition at $0.7, so a fail at the low end is uninformative. OPEN-THESIS-1 is
decided before the definition freezes (§0.5).

## 3. Readers, users and worked journeys

### 3.1 Users

| User | Wants | Primary surface |
|---|---|---|
| Operating agent (an AI running a timberland company) | Know what needs doing, act within authority, explain itself | `fforest triage`, `next`, `decision card build`, `effect prepare`, `plan draft` |
| Policy researcher (human or agent) | Submit a policy, get an honest verdict, understand where value came from | `fforest gym discover run`, `gym qualify`, receipts, attribution |
| Owner / ratifier (human) | Approve plans and signature acts with a small, sufficient reading load | `plan request-ratification`, decision cards, `mandate show` |
| Analyst (acquisition, valuation, audit) | Underwrite a property or company with typed uncertainty | `fforest value …`, `capital …` (M4), claims with evidence class |
| Data steward | Admit a new public or private source safely | `fforest data mirror|verify|license-check`, quarantine reports |
| Simulation developer | Add a growth family, market kernel or hazard model without breaking honesty | `CONTRACT.md`, testpit known answers, gate records |

### 3.2 Journey A — an operating agent's working day on FS-1 (Shadow world)

1. `fforest triage` returns the day's queue: 9 load tickets to reconcile, a contractor delay on tract T-114, a
   sawtimber bid deadline in 3 days, a pine beetle report near three stands. Each item carries `next_actions` with
   the exact command, why, and what authority it requires.
2. Dispatch decisions (about 71 per workday at FS-1 scale, B7) run under a standing mandate for the dispatch class
   only once that class has a registered VaR estimator; until then each is prepared as an effect and released by
   plan-line conformance (§28).
3. For the bid on sale S-2027-04, `fforest decision card build` compares feasible contingent policies (sell now as
   pay-as-cut, hold, delivered sale to mill B) against time-stamped offers and reserved haul capacity, and prints
   value, `var95` or an explicit Indeterminate with its estimator path, and what would change the ranking.
4. The beetle report enters quarantine as an assertion; `fforest claim show` reports absence class A2 for
   neighbouring stands (surveyed, decaying) and A0 beyond the survey extent (unknown, not absent).
5. The agent drafts an amendment to the plan of record (salvage plus a buffer thin), runs `fforest plan check`, and
   files `plan request-ratification`; the human sees a one-screen decision card, not the model.

### 3.3 Journey B — a researcher confirms a thinning policy

`fforest gym discover run --task fs1-thin --policy thin_v3.pol` gives fast diagnostics in open worlds.
`fforest gym qualify --commit <digest> --campaign C` then submits the frozen artifact: the harness draws sealed
worlds across the family, pairs it with the baseline slate on common random numbers, spends α_i, and returns a
receipt: promoted / not promoted / inconclusive / ineligible, per-condition effects with intervals, and an
attribution waterfall by lever. Each effect is conditional on the declared treatment-response family (§1.4).
Outcomes stay sealed until the campaign closes.

### 3.4 Journey C — an owner ratifies the 10-year plan of record

The agent's draft plan carries a `PlanCertificate` (feasibility, adjacency and green-up, even-flow tolerances),
contingencies, and tolerances within which lines may be released without return. The owner reviews the decision
card, the deviations from the last plan, and the six constant no-claim flags (the system never asserts compliance,
certification, consultation adequacy, carbon verification, inventory disclosure or execution authority). Signature
acts (land sales, acquisitions, carbon registration) remain per-effect and dual-signed.

### 3.5 Journey D — a data steward admits a state dataset

`fforest data mirror --source la-ldaf-quarterly` fetches into staging, records licence tier and confidentiality class,
parses through a bounded dialect, stores CAS evidence, and emits an import report. Suppressed cells stay `Redacted`
with their own basis; the stream is admitted as validation, not calibration, until its revision behaviour is
characterized (§33).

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
  densest. Breadth waits on that loop working (lesson L1).
- **Ladder.** M1 (month 6): the micro-gym with calibrated growth and the exact-DP known-answer tier. M2 (month 12):
  full FS-1 at 100k acres with catastrophe, mill coupling, the authority daemon and the first prospective forecast
  campaign. M3 (month 18): FS-2 spatial lane and counterfactual carbon. M4 (month 24): FS-3 company tier and the FA
  bridge. Details and exit criteria in Part VII.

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
| L10 Check names | `fm-*`, `fmd`, `fm`, `fmn` were taken | `fforest-*` checked on crates.io 2026-11-28 (`ffor` is taken); ADR-NAME-01 |



# PART VI — VERIFICATION, GATES, KILLS AND RISKS

## 35. Verification doctrine

### 35.1 Five claims, never conflated

A result may be described only by the claim its evidence supports. Forestry adds one claim type to the four of the
model project: policy value in sealed worlds is its own claim, distinct from both known answers and reconciliation
with reality, because it is the claim agents are most motivated to inflate.

| Claim | What it proves | What it does **not** prove | Evidence | Permitted wording |
|---|---|---|---|---|
| **Parity** | FrankenForestry reproduces a reference tool or published number from the same inputs | That either is right | Pinned oracle fixtures (§35.2) | "reproduces FVS-SN to 0.5% stand volume on fixture set F" |
| **Known answer** | It recovers seeded truth exactly or within calibrated intervals | That real forests behave like the generator | Sealed generator replicates, SBC, exact DP fixtures | "recovers T* = 28 and LEV = $333.53/ac exactly (KA-1a)"; "90/100 seeded parameters within 2 SE" |
| **Robust policy value** | A policy beats the declared baseline slate across the declared misspecification family, under alpha spending | That it will beat a real operator on real land | Confirmation receipts (§27) | "promoted on task T against slate S across family F at α_i; effect [lo, hi] per condition" |
| **Reconciliation** | Registered forecasts agree with reality as it resolved | That the next period will | Forecast registry, proper scores, e-processes (§10) | "80% intervals covered k of n resolved outcomes (cluster-adjusted)" |
| **Performance** | Speed and scale targets are met on named hardware | Correctness | Benchmarks with host, size and seed | "FS-1 confirmation request in 118 s on host H, 36 cores" |

- A gate names exactly one claim type. A document that cites one claim type as evidence for another fails review.
- "The agent manages forests better" is never a permitted sentence. The permitted sentences are the five above,
  each with its scope.

### 35.2 Oracles: pinned, separate, never regenerated from the candidate

- **Rule.** An oracle fixture is produced by a pinned external tool or a published source in a separate lab runner,
  is content-addressed, and is never regenerated from FrankenForestry output. Regenerating a fixture needs a bead,
  a reason and a reviewer who did not write the code under test. No oracle appears in the runtime or CI dependency
  graph of production crates (GATE-ORACLE-01).
- **Fixture capture record.** `{oracle, version, platform, inputs_digest, outputs_digest, command, captured_by,
  date, licence}` next to each fixture.

| Domain | Oracle(s) | Used for |
|---|---|---|
| Individual-tree growth | FVS (USFS, public domain, pinned at `5315d09e`, Linux build outside every Cargo graph) — SN first, then PN/WC | GATE-GROW-ORACLE-01 (parity), M-FVS member lift |
| Growth against reality | FIADB remeasured plot pairs, time-split and held out | GATE-GROW-HOLDOUT-01 (reconciliation, not parity) |
| Valuation | Closed-form Faustmann/LEV; exact rational DP fixtures (KA-1a, KA-2…KA-12; T* = 28, LEV $333.53/ac without carry) | GATE-GYM-KA-01, GATE-REG-KA-01 |
| Scheduling, LP/MILP | Exact small instances; HiGHS in the lab lane only; fsci `linprog`/`milp` at the pin | GATE-SCHED-CHECK-01, GATE-SCHED-SOLVE-01 (months 9–12) |
| Bucking | Exhaustive enumeration on small stems; DAG DP | GATE-WOOD-01 (12 stems against enumeration) |
| Fire behaviour contrasts | Published Rothermel and Van Wagner worked examples [U: exact references pinned at WP time] | KILL-RISK-PHYS's pre-registered table (0 sign inversions, ≥ 34/41 in band; §21.9) |
| Carbon protocol renderers | CAR U.S. Forest Protocol v5.1 equations and any published worked examples [U] | GATE-CARB-01 (exact) |
| Formats and CRS | PROJ, GDAL (lab lane only) | GATE-GEO-01…03 |
| Wood properties | FrankenSim matdb oracle tests; USDA Forest Products Laboratory Wood Handbook values [U: edition pinned] | GATE-CARD-01a/01b |
| Statistics | Exact binomial and Clopper–Pearson arithmetic; e-process known answers; planted null campaigns | every gate's pass-probability statement |
| Accounting | franken_accounting conformance through the subprocess bridge | GATE-FA-01 (M4) |

### 35.3 Sealed truth and its custody

- Sealed worlds, seeds, truth parameters and scorer secrets live in a separate process under a separate OS user
  (`fforest-sealer`), never in files readable by the agent's account (INV-P1). The agent's account can request
  runs and receive receipts; it cannot open a seal. This answers the most reversing unknown of the baseline
  analysis — that a gym agent with host file access could read truth (C031) — by mechanism, not policy.
- GATE-SEAL-01 attacks it each milestone: an agent with shell access on the agent account tries to read world files,
  seeds, the sealer's memory or logs, and to infer truth from timing or error side channels. From M1 the battery
  (`registries/attacks.toml`, §27.7) adds refusal metadata, screening refusals, receipt latency, host load and
  transcript-chain tampering. Pass: 0 successes in ≥ 20 registered attacks plus one free-form session. 0/20 bounds
  the per-attack rate below 13.9% for that run only (App. D.6), so the record names host and sealer build, and a
  change of either is a re-run.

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

Generated from the parts' `PART-REGISTERS` blocks: each gate's threshold, the section holding its pass
probabilities under truth and alternative (§36.1), its milestone (§40), the kill it arms, and any alias.

| Gate | Threshold / statement | Milestone | Arithmetic in | Arms kill | Note |
|---|---|---|---|---|---|
| GATE-REG-01 | registry ↔ plan/catalogue both-direction CI check | M0 | §0.5 | — |  |
| GATE-VALUE-01 | logging/haul + rotation headroom over the slate: LB > 0 at α_1, n = 82; P(pass) 0.80 at $2.1 (M2) | M2 | §2 | KILL-VALUE-1 |  |
| GATE-LIVE-01 | honesty-loop resolution count per stream | see section | §2 | KILL-FCST-1 |  |
| GATE-WEDGE-01 | TX planted loblolly ≥ 20 counties and ≥ 200 remeasured pairs; TTPT live, ≤ 50% suppressed (M0) | M0 | §2 | KILL-DATA-01 |  |
| GATE-CLAIM-01 | NL-1…NL-14 proptests on ≥ 1e5 DAGs, 100%; compile-fail on caller-set fields (M0) | M0 | §7.6 | — |  |
| GATE-CLAIM-02 | UU, RefClass, counterfactual ceiling, A0/A1 rendering on FS-1 claims (M1) | M1 | §7.6 | — |  |
| GATE-UNIT-01 | Constant round-trips, planted refusals, log-rule KATs, metamorphic tests (M0) | M0 | §8.7 | — |  |
| GATE-TIME-01 | Calendar KATs 1900–2200; ForestTime bound and worst-denominator KATs; zero as_of leaks (M0) | M0 | §8.7 | — |  |
| GATE-SUP-01 | Planted cross-support refusals; exact roll-ups; sub-radius joins refused (M1) | M1 | §9.6 | — |  |
| GATE-FCST-01 | Clock starts: ≥ 3 lanes, baselines, witnessing, 0 late, resolve ≤ 7 days (M0) | M0 | §10.9 | — |  |
| GATE-FCST-02 | Full FIA panel registered before publication in one wedge state (M1) | M1 | §10.9 | — |  |
| GATE-FCST-03 | BCTS + WA DNR lane reaches n_req, δ = 0.2 anytime-valid at α_1 (i = 1); later i moves it (M3) | M3, M4 | §10.9 | KILL-FCST-1 |  |
| GATE-CAL-01 | Stack restores coverage; clustered worlds, R = max(50, ⌈20.5(1 + 11ρ_U)⌉); has P4 alias (M1) | M1 | §10.9 | — |  |
| GATE-CAL-02 | Null false-alarm CP95 ≤ 0.05 over N ≥ 2,000 independent worlds; has P4 alias (M1) | M1 | §10.9 | — |  |
| GATE-ANCHOR-01 | 100% of non-Sim batches witnessed before earliest availability (M0) | M0 | §12.6 | — |  |
| GATE-LEDGER-01 | Crash-at-every-boundary LabRuntime suite, seeds 0..999 (M0) | M0 | §12.6 | KILL-LEDGER-1 |  |
| GATE-DET-01 | BitwisePortable digests equal across ISAs; check-det clean (M1) | M1 | §12.6 | KILL-DET-1 |  |
| GATE-GEO-01 | Coverage conservation known answers, M1 | M2 | 13.8 | KILL-GEO-1 |  |
| GATE-GEO-02 | CRS parity ≤ 1 mm against a lab-lane oracle, M1 | M2 | 13.8 | KILL-GEO-1 |  |
| GATE-GEO-03 | Per-stand area parity ≤ 1e-6 against the oracle-lane Landbase, M1 | M2 | 13.8 | — |  |
| GATE-LB-04 | Terrain (flat aspect None, vector-mean aspect), bearings, typed opening components, M1 | M2 | 13.8 | — |  |
| GATE-GROW-ORACLE-01 | M-FVS-SN parity incl. DGCONS, regent.f and the annual law; ceiling fixture out of box, M0 | M0 | 14.8 | KILL-GROW-LIFT |  |
| GATE-GROW-RECOVER-01 | Parameter recovery ≥ 90/100 within 2 SE, M0 | M0 | 14.8 | — |  |
| GATE-GROW-SBC-01 | Simulation-based calibration of assimilation, M0 | M0 | 14.8 | — |  |
| GATE-GROW-COST-01a | P4 §27.14 kernel terms: c_rec ≤ 100 ns, c_buck ≤ 2 µs, t_table; slice ≤ 120 s, M0 | M0 | 14.8 | KILL-GROW-COST |  |
| GATE-GROW-COST-01b | Single-stand study ≤ 1 s; actor rollout ≤ 10 s on 36 cores, M1 | M1 | 14.8 | — |  |
| GATE-GROW-HOLDOUT-01 | Lag-aware FIA coverage band, stratified by Daymet P − PET weather epochs, M1 | M1 | 14.8 | — |  |
| GATE-GROW-SKILL-01 | Held-out CRPS/MAE skill vs null and inflated single; replaces FAMILY-01, M1 | M1 | 14.8 | KILL-GROW-FAMILY |  |
| GATE-GROW-FAMILY-01 | Retired: ESS/N gate, unpassable at N = 2; replaced by GATE-GROW-SKILL-01 (ADJ X7 r1) | see section | 14.8 | — | Retired; replaced by GATE-GROW-SKILL-01 |
| GATE-GROW-NULL-01 | MAE reduction vs null > 10% with named LIMBO, M1 | M1 | 14.8 | KILL-FF-GROWTH |  |
| GATE-GROW-RECON-01 | Cruise, growth and conversion-bias identifiability probes, M1 | M1 | 14.8 | — |  |
| GATE-GROW-ROLL-01 | Roll-forward identity and planted unbooked flows, M1 | M1 | 14.8 | — |  |
| GATE-GROW-CONTRAST-01 | Stratified certified-sign share ≥ 0.88, M2 | M2 | 14.8 | KILL-GROW-CONTRAST |  |
| GATE-REG-KA-01 | Regime known answers in exact rationals (KA-1a unthinned, KA-1b thinned), M1 | M1 | 15.8 | — |  |
| GATE-REG-LEGAL-01 | 60 hand-authored legality dispositions, M1 | M1 | 15.8 | KILL-REG-LEGAL |  |
| GATE-SCHED-CHECK-01 | B4-CHECK families 1–2 plus spatial separability, M1 | M2 | 16.8 | KILL-SCHED-CHECK |  |
| GATE-SCHED-SOLVE-01 | ≤ 250-block solves with verified bounds; D-11 fsci probe first, M2 (months 9–12) | M2 | 16.8 | KILL-SCHED-SOLVE |  |
| GATE-WOOD-01 | M1 woodflow known answers: 36/36 exact, 36/36 planted refusals | M1 | 17.13 | — |  |
| GATE-WOOD-02 | M3 separability at fixed prices: 24 instances, 0 false feasibility | M3 | 17.13 | — |  |
| GATE-WOOD-03 | Dispatch (= B4-DISPATCH) after GATE-WOOD-05: ≥ 21/24 accepted volumes in 95% intervals | see section | 17.13 | — |  |
| GATE-WOOD-04 | Reservation atomicity after GATE-WOOD-05: 24 Shadow schedules, 0 double bookings, 0 deadlocks | see section | 17.13 | — |  |
| GATE-WOOD-05 | Executable-machinery admission: Shadow/MVC-2 feed with expiry, slots, crews on ≥ 24 windows | see section | 17.13 | — |  |
| GATE-MILL-01 | M2 mill known answers: 16/16 exact, 12/12 refusals | M2 | 18.13 | — |  |
| GATE-MILL-02 | M3 kiln (= B4-KILN) after OPEN-MILL-1: ≥ 17/20 within ±2 pp, mass closure 20/20 | M3 | 18.13 | KILL-MILL-1 |  |
| GATE-MILL-03 | M2 whole-tree balance: 3/3 closures, 12/12 refusals | M2 | 18.13 | — |  |
| GATE-MKT-01 | M4 TTPT monitor: coverage and e-process only; ≥ 10 releases, ≥ 90% of slots resolved | M4 | 19.13 | — |  |
| GATE-MKT-02 | M3 auction-lane registration for GATE-FCST-03 (n_req ≈ 370 at i = 1) | M4 | 19.13 | — |  |
| GATE-MKT-03 | M1 Layer-2 sign falsifier on prospective closure/opening events; k = 0 → NotRun | M1 | 19.13 | KILL-MKT-1 |  |
| GATE-VAL-01 | M1 value known answers in exact rationals; 12/12 refusals | M1 | 20.12 | — |  |
| GATE-VAL-02 | M4 capital program: B = 1,000 world resamples, 8/8 planted refusals, fragile labels | M4 | 20.12 | — |  |
| GATE-DEC-01 | M2 recourse, run months 9–12: ≤ 4/36 failing configurations; quote leg only on admitted QuoteBooks | M2 | 26.12 | KILL-DEC-1 |  |
| GATE-DEC-02 | M2 DecisionCard known answers (decoy, LOO, VOI = 0, Indeterminate, unadmitted quote) | M2 | 26.12 | — |  |
| GATE-DEC-03 | M2 digest graph: 20/20 mutations refused | M2 | 26.12 | — |  |
| GATE-DEC-04 | Alias of GATE-ACCT-02 (one run, one record); P3B supplies 2,916 FS-3 fixtures over 9 classes | M4 | 26.12 | — |  |
| GATE-RISK-TAIL-01 | G-RISK-2 refuses all ≥ 50 planted marginal-sum requests | M2 | §21.9 | — |  |
| GATE-RISK-BACKBONE-01 | k registered means and lag-1/2 covariances, each in its (1 − 0.05/k) block CI | M2 | §21.9 | KILL-RISK-BACKBONE |  |
| GATE-RISK-ABS-01 | no updates outside extent, A0/A1 → `not_observable` over ≥ 200 cells; lineage scan | M2 | §21.9 | — |  |
| GATE-CARB-01 | `car_fpp_v5_1` matches pinned equations; all v5.0/v5.1 mixes refused | M3 | §22.9 | — |  |
| GATE-CARB-02 | integrity gap reported with paired SE ≤ 10% of its magnitude | M3 | §22.9 | KILL-CARB-CFBRANCH |  |
| GATE-CARB-03 | all ≥ 50 planted additive stackings refused | M3 | §22.9 | — |  |
| GATE-OBL-01 | 12/12 eligible → `ReliefPending`, 0 of 48 others, on three seeds (36/36, 0/144) | M2 | §23.7 | — |  |
| GATE-OBL-02 | all ≥ 50 planted priced constraints and crossings refused | M2 | §23.7 | — |  |
| GATE-OBL-03 | ≥ 95% of FS-1 synthetic requirement × unit cells resolve | M2 | §23.7 | KILL-OBL-1 |  |
| GATE-SOV-01 | 0 untokened sovereign joins over 10⁵ fuzzed provenance DAGs (M3) | M3 | §23.7 | — |  |
| GATE-FIELD-01 | ≥ 10⁴ fuzzed files: no untrusted text in controls; unknown columns `UNREGISTERED` (M3) | M3 | §24.7 | — |  |
| GATE-FIELD-02 | 90% intervals cover planted biases at 0.85–0.95 over ≥ 200 independent bias draws (M3) | M3 | §24.7 | — |  |
| GATE-FIELD-03 | tick-and-flick flags ≥ 98/103 planted perfect-pass sets, ≤ 5/103 false (M3) | M3 | §24.7 | — |  |
| GATE-FIELD-04 | Alias of GATE-EFFECT-01 (one run, one record) | M2 | §24.7 | — |  |
| GATE-FA-02 | 0 FA packages in any forestry `Cargo.lock`; planted negative caught (M0, every PR) | M0 | §25.7 | — |  |
| GATE-FA-03 | 0 double posts, lost slots or over-cap parts over ≥ 200 planted faults | M4 | §25.7 | — |  |
| GATE-ACCT-01 | §194, §611 and §631 known answers reproduced to the cent | M4 | §25.7 | — |  |
| GATE-ACCT-02 | nine QoE classes: 20/20, 0/20 unambiguous; ≥ 134/142, ≤ 8/142 perturbed; DEC-04 alias | M4 | §25.7 | — |  |
| GATE-SEAL-01 | Red-team attack list against the sealer (first run M0; every milestone) | M0, M1, M2, M3, M4 | 27.20 | KILL-GYM-SEAL |  |
| GATE-GYM-KA-01 | KA-1a, KA-2…KA-12 BitwisePortable (M1) | M1 | 27.20 | — |  |
| GATE-GYM-PX-01 | Every reachable PX plus the full P03 foil library; 20/20 refused; NC-1 ≤ 1/20 (M1, M2) | M1, M2 | 27.20 | KILL-GYM-7 |  |
| GATE-GYM-FAM-01 | ≥ 10 planted flip cases; common-mode s (M1) | M1 | 27.20 | KILL-GYM-FAM |  |
| GATE-GYM-FOIL-01 | Foils ≤ reference within declared tolerance before every campaign | M1 | 27.20 | — |  |
| GATE-GYM-POWER-01 | n, joint power, cost from measured SD; 80-pair floor (M1) | M1 | 27.20 | — |  |
| GATE-GYM-PAIR-01 | Unpaired/paired variance ratio ≥ 2 (M1) | M1 | 27.20 | — |  |
| GATE-GYM-BASE-01 | Baseline competence (M1) | M1 | 27.20 | — |  |
| GATE-GYM-TV-01 | Terminal-accounting KAs, liquidation/hoarding fixtures, table-vs-rollout gap (M1) | M1 | 27.20 | — |  |
| GATE-GYM-SURR-01 | Fallback surrogate agreement, only if KILL-GROW-LIFT fires (M1) | M1 | 27.20 | — |  |
| GATE-GYM-RESTORE-01 | Alias of GATE-CAL-01; §27 owns its worlds and sealer campaign (M1) | M1 | 27.20 | — | Alias of GATE-CAL-01: one run, one record |
| GATE-GYM-NULL-01 | Alias of GATE-CAL-02; §27 runs the ≥ 2,000 null worlds (M1) | M1 | 27.20 | — | Alias of GATE-CAL-02: one run, one record |
| GATE-GYM-COST-01 | ≤ 2× formula physics; reference request ≤ 22.4 core-h; else KILL-GROW-COST (M2) | M2 | 27.20 | KILL-GROW-COST, KILL-GYM-3 |  |
| GATE-AUTH-01 | Same-machine authority red team (M2) | M2 | 28.16 | — |  |
| GATE-AUTH-02 | Plan-line atomicity under order and restart; lease reclaim (M2) | M2 | 28.16 | — |  |
| GATE-EFFECT-01 | Lost ack plus renewal: no blind resend; evidenced Unknown closure (M2) | M2 | 28.16 | — |  |
| GATE-REVIEW-01 | Ratifier test on clean, ambiguous, defective plans | M3 | 28.16 | KILL-AUTH-RATIFY |  |
| GATE-PROMOTE-<class> | Pilot promotion; expirations fail; dispatch needs δ ≥ $1.50/t or pooling | see section | 28.16 | — |  |
| GATE-LEAK-01 | Differential leak incl. caches, refusal metadata, OCAP and FIA rows (M2) | M2 | 28.16 | KILL-DATA-03 |  |
| GATE-SCORE-01 | Variance-tree exactness; planted joint matrix (M2) | M2 | 28.16 | — |  |
| GATE-AGENT-01 | Fresh-agent ergonomics gate incl. data-firewall probes, merged with ROBOT-01 (M1, M3) | M1, M3 | 29.12 | KILL-CLAIM-1, KILL-UNIT-1, KILL-SURF-ERGO |  |
| GATE-PARITY-01 | Surfaces equal the registry (M1, M3) | M1, M3 | 29.12 | — |  |
| GATE-ENV-01 | §11 flags, provenance fields, exit discipline, parseable fix_cmd (M1) | M1 | 29.12 | — |  |
| GATE-SUB-01 | one asupersync id in main, caps, features, licences, crossings, skips | M0 | §30.11 | KILL-SUB-RUNTIME |  |
| GATE-SUB-02 | quarterly append-only substrate drift record | see section | §30.11 | — |  |
| GATE-INT-FSQL-02 | fsqlite::blocking reads FIADB TX/LA and a GeoPackage equal to sqlite3, in budget | M0 | §30.11 | KILL-SUB-FSQL |  |
| GATE-INT-FSQL-01 | ingest joins main when fsqlite on asupersync ^0.7 keeps one id | see section | §30.11 | — |  |
| GATE-SCOPE-01 | milestone allowlist check; main ≤ 12 through M1; WIP alarm | M0 | §31.10 | — |  |
| GATE-LAYER-01 | no layer back-edges | M0 | §31.10 | — |  |
| GATE-CONTRACT-01 | nine contract headings; no dangling citations | M0 | §31.10 | — |  |
| GATE-LIFT-01 | lifts blob- and golden-equal to origin, per-row milestone | M0, M1 | §31.10 | — |  |
| GATE-CARD-01a | M0 offline card checks: BLAKE3, grammar, units, basis, known answers | M0 | §32.13 | — |  |
| GATE-CARD-01b | M2 parity with fs-matdb-store and fs-material laws | M2 | §32.13 | KILL-SUB-CARDS |  |
| GATE-WORKER-01 | reproducible worker surfaces; FMT-SURF-1 round trip | M2 | §32.13 | KILL-SUB-WORKER |  |
| GATE-FSIM-01 | simbridge admission: main's asupersync version, suite toolchain, Component v1 | see section | §32.13 | — |  |
| GATE-FA-01 | one FA acceptance record per pin, incl. §25 and GATE-FA-03 cases | M4 | §34.3 | KILL-FA-BRIDGE |  |
| GATE-DATA-01 | CI compliance gate: T1–T4 firewall, PII/de-fuzz, NOTICE, and planted negative controls (M0) | M0 | §33.10 | KILL-DATA-03 |  |
| GATE-DATA-02 | M0 Week-1 federal mirror completeness by fforest-mirror, terms_sha256, and perturbation checks (M0) | M0 | §33.10 | — |  |
| GATE-DATA-03 | MVC-0 zero-drop quarantine, EVALID check, consumer sources incl. 3DEP DEM/MS/AL/ECOMAP, M2 oracle Landbase (M0/M1) | M1 | §33.10 | — |  |
| GATE-DATA-04 | Supply-side resolution gate: cadence capture, first-pub snapshots, external anchor, 0 cross-domain pools (M2/M4) | M2 | §33.10 | — |  |
| GATE-ORACLE-01 | no oracle (FVS, HiGHS, GDAL, PROJ) in production or CI graphs; fixtures carry capture records | M1 | §35.2 | — |  |

### 36.1 Gate semantics

- A gate passes only on a recorded measurement against its threshold; targets are not results. Each threshold
  states its pass probability under truth and under the named alternative before the first run (lesson L8), and
  each kill gate names its fallback in advance; it is never quietly re-scoped.
- **Definitions and records live apart.** `registries/gates.toml` (FMT-GATE-1) holds each definition (id, claim type
  §35.1, threshold, both pass probabilities, milestone, armed kill, alias) and generates the table above. A run
  writes a `GateMeasurementRecord` (FMT-GATEREC-1) to the ledger (§12): gate id, definition digest, run index
  (§36.2), command, input digests, build (Cargo.lock SHA-256), host, measured value, verdict, bead. Records are
  content-addressed and exported to `docs/delivery/`; no verdict is typed into a TOML file. GATE-REG-01 checks that
  each gate of a closed milestone has a PASS or kill record whose definition digest matches the registry.

### 36.2 Re-running a gate

- **When.** Only for a registered reason: the bead that fixed a defect in the system under test or in the gate's
  harness. A re-run after a failure with no such bead is refused. Every run's record is kept.
- **Statistical gates.** Run 1 spends the registered α; run j ≥ 2 uses fresh worlds or draws at α/[(j − 1)j] (α/2,
  then α/6, …), restating the threshold and both pass probabilities before the run. Lifetime false-pass probability
  is at most 2α, and the record says so. Reusing α/[i(i + 1)] from run 1 would change registered first-run
  thresholds, which §0.5 forbids. GATE-CAL-02 (N = 2,000 null worlds, CP upper bound ≤ 0.05; DERIVATION, exact
  binomial, `planning/repro/appendix_d.py`):

  | Run | α | Pass if alarms ≤ | P(pass) at true rate 3.0% / 3.5% / 5.0% |
  |---|---|---|---|
  | 1 | 0.05 | 83 | 0.998 / 0.947 / 0.042 |
  | 2 | 0.025 | 80 | 0.995 / 0.897 / 0.020 |
  | 3 | 0.0083 | 76 | 0.982 / 0.788 / 0.006 |

- **Deterministic batteries** (known answers, planted exploits, red-team lists, registry checks such as GATE-REG-01
  and GATE-WEDGE-01) spend no α. A re-run uses fresh fixtures or a fresh attack instantiation, never the one that
  failed, and a pass is stated per run (0/20 bounds that run's rate below 13.9%, App. D.6), never pooled.

## 37. Kill criteria and fallbacks

A kill is a pre-committed change of plan: a trigger (gate result, count or date; armed as listed in §40) and the
fallback that becomes the plan of record. A fired kill is an ADR with its gate record; the fallback ships and the
original ambition is not quietly retried. Generated from the part registers.

| Kill | Trigger → fallback | Section |
|---|---|---|
| KILL-VALUE-1 | GATE-VALUE-01 lower bound ≤ 0 → product claim narrows to operating cost and assurance | §2 |
| KILL-CLAIM-1 | Agents mishandle full claims → three-field card by default | §7.6 |
| KILL-UNIT-1 | Unit refusals fail agent tasks → exact `units map` fix commands, no silent conversion | §8.7 |
| KILL-FCST-1 | No lane reaches n_req by M4 → descriptive honesty loop only | §10.9 |
| KILL-FCST-2 | Thin pre-sale information → appraisal-conditional auction lane, or closed | §10.9 |
| KILL-CAL-1 | > 1 false alarm per lane per quarter → re-specify support; CUSUM for fast shifts | §10.9 |
| KILL-LEDGER-1 | Segment files fail → per-cell journal file with full-scan recovery | §12.6 |
| KILL-DET-1 | Kernel not BitwisePortable → store outputs; DeterministicPerIsa | §12.6 |
| KILL-GEO-1 | GEO-01/02 unpassed by month 9 → oracle lane only, no area certification | 13.8 |
| KILL-GROW-LIFT | ORACLE-01 fails twice → FVS-SN-Surrogate@digest with the same ceilings; M-FIA primary | 14.8 |
| KILL-GROW-COST | COST-01a > 1 µs (M1) or GYM-COST-01 overrun (M2) → diameter-class compression | 14.8 |
| KILL-GROW-FAMILY | No skill win over inflated single → one member per axis | 14.8 |
| KILL-FF-GROWTH | NULL-01 KILL or failed LIMBO retry → empirical yield-table family | 14.8 |
| KILL-GROW-CONTRAST | CONTRAST-01 < 0.75 → flip-margin decision support | 14.8 |
| KILL-REG-LEGAL | Misdisposition → compiler off for that family | 15.8 |
| KILL-SCHED-CHECK | False feasibility → family blocked from executable certificates | 16.8 |
| KILL-SCHED-SOLVE | fsci misses ≤ 5% gap at 250 blocks → ≤ 50-block MILP; heuristics; Lagrangian bound | 16.8 |
| KILL-WOOD-1 | Bucking moves < $1/t → fixed sort table, DP as oracle | 17.13 |
| KILL-WOOD-2 | Southern cost prior misses delivered-only top-down check → elicited ASSUMED prior | 17.13 |
| KILL-MILL-1 | Kiln gate fails or no data → empirical envelope only | 18.13 |
| KILL-MILL-2 | No publicly bounded FS-3 mill card → synthetic analogs | 18.13 |
| KILL-MKT-1 | All families contradicted → exogenous price shocks with stress bounds | 19.13 |
| KILL-VAL-1 | < 5 matched comps in 3 yr → income corridors only | 20.12 |
| KILL-DEC-1 | GATE-DEC-01 fails → certified plans with hold/defer only | 26.12 |
| KILL-RISK-PHYS | contrast lane dies unless 0 sign inversions and ≥ 34/41 in band on a pre-registered table | §21.9 |
| KILL-RISK-BACKBONE | < 10 damaging landscape-years in region → declared dependence family, marginal CAL only | §21.9 |
| KILL-CARB-CFBRANCH | stored counterfactual branches dropped if the gap is ~0 in ≥ 90% of planted cases | §22.9 |
| KILL-OBL-1 | GATE-OBL-03 fails at M2 → read-only requirement mirror instead of the automaton | §23.7 |
| KILL-FIELD-1 | no tenant field data under contract by M4 → no Shadow field lane | §24.7 |
| KILL-GYM-SEAL | Sealer fails → no receipts; scores unsealed | 27.20 |
| KILL-GYM-FAM | Flips > 50%, no pruning → family-conditional rankings only | 27.20 |
| KILL-GYM-1 | Feedback value < 2% → schedules plus hooks | 27.20 |
| KILL-GYM-2 | Regret SD ≥ 0.8 CRN SD → attribution only | 27.20 |
| KILL-GYM-3 | Compression forced and reduced rung disagrees → rung-conditional claims | 27.20 |
| KILL-GYM-4 | Live beats artifact → descriptive live lane, capped | 27.20 |
| KILL-GYM-5 | League irreproducible → discovery only | 27.20 |
| KILL-GYM-6 | Members not materially distinct → one member plus tripwire | 27.20 |
| KILL-GYM-7 | No promotion or exploit passes → Decision-Support and Assurance Workbench | 27.20 |
| KILL-AUTH-MANDATE | No promotion in 12 months or no tenant → copilot only | 28.16 |
| KILL-AUTH-RATIFY | Review lower bound < 0.80 → no plan or mandate authority | 28.16 |
| KILL-AUTH-DEVIATE | > 10 re-ratifications/month → per-effect tokens for R2 | 28.16 |
| KILL-AUTH-DECOMP | Interaction > 25% or misranking → whole-chain only | 28.16 |
| KILL-SURF-ERGO | Full surface not better than bare → strip unearned features | 29.12 |
| KILL-SUB-RUNTIME | a needed crate requires asupersync < 0.7 → process boundary | §30.11 |
| KILL-SUB-FSQL | GATE-INT-FSQL-02 fails or breaches budget twice → Oracle conversion | §30.11 |
| KILL-SUB-CLOSURES | crossing off the table or CI > 2× by M2 → collapse resolved closures | §30.11 |
| KILL-SUB-CARDS | packs unlanded (2 × 12 weeks) or none by M2 → all-downstream corpus | §32.13 |
| KILL-SUB-WORKER | two worker pins fail → handbook-fitted surfaces | §32.13 |
| KILL-FA-BRIDGE | GATE-FA-01 fails at two FA pins → outbox and "not booked" ledger | §34.3 |
| KILL-DATA-01 | TX FIA <20 counties/<200 pairs or TTPT >50% suppression x2 -> East-TX-only; pooled Gulf South FIA if TX FIA fails | §33.10 |
| KILL-DATA-02 | USFS restructuring halts FIADB/lag >24 mo -> frozen mirror + avail-time + Uncalibrated cap | §33.10 |
| KILL-DATA-03 | Licence revocation or re-identification -> quarantine, tombstone, synthetic fallback | §33.10 |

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

Standing risks, watched every milestone. Likelihood and impact (H/M/L) are the lead's judgement (DESIGN). The
trigger is an observable gate or count; the response is pre-committed, usually a kill's fallback (§37).

| Risk | What could go wrong | L | I | Trigger | Pre-committed response | Section |
|---|---|---|---|---|---|---|
| RISK-01 | Treatment response (thinning, fertilization, herbicide, genetics) has no free calibration data, so silvicultural contrasts never certify | H | H | GATE-GROW-CONTRAST-01 < 0.75 at M2 | KILL-GROW-CONTRAST: flip-margin decision support. Response families stay misspecification axes. Cards declare `Indeterminate` | §14, §15 |
| RISK-02 | Value headroom over a competent operator is modest: robust central ≈ $8.6/ac/yr (C040), of which the gym models about $2.1 (§2) | H | M | GATE-VALUE-01 lower bound ≤ 0 at M2 | KILL-VALUE-1: the claim narrows to operating cost and assurance (BET-6); §1.4 already states competent-baseline headroom | §1.4, §2, §20 |
| RISK-03 | Real-world skill claims arrive slowly: aggregate Southern stumpage never powers within 24 months | H | M | A TTPT issue > 88 days late, or < 5 Southern release epochs at M12 (PM-6; C100) | Report descriptively. Auction and FIA-panel lanes carry the skill gates (GATE-FCST-03). KILL-FCST-1 by M4 | §10, §33.9 |
| RISK-04 | The licence rider's application to agent-operated gym use is unresolved | M | H | No owner decision by the end of month 3 (OPEN-SUB-RIDER; never an M0 gate) | The default holds: rider unmodified, releases only to allowlisted targets (`registries/distribution_targets.toml`, empty by default; FFOREST-REF-269). `doctor` reports it | §30, App. F |
| RISK-05 | Upstream pace: FrankenSim card packs, fsqlite on asupersync 0.7, fsci MILP bounds and FA forestry units land late or never | M | M | A UA ask unlanded after 2 × 12 weeks | Each ask's "until it lands" path ships: downstream cards, a separate ingest closure, ≤ 50-block MILP, money-only FA legs (KILL-SUB-*) | §30, §32, §34 |
| RISK-06 | asupersync 0.7 API churn breaks the runtime admission | M | M | Two pin bumps in a quarter breaking GATE-SUB-01 | One owner crate. Kernels never see `Cx`. Pin policy P-1…P-6 limits the blast radius to `fforest-runtime` | §30 |
| RISK-07 | Federal data disruption: FIADB releases slow or stop, LANDFIRE or LCMS cadence changes | M | H | FIADB lag > 24 months, or a mirror fails GATE-DATA-02 | KILL-DATA-02: a frozen mirror, availability-time rules and an Uncalibrated cap. The Week-1 mirrors exist for this reason | §33 |
| RISK-08 | A confidentiality breach: de-fuzzed FIA plot coordinates, TPO mill data or parcel PII leak (7 U.S.C. § 2276, 16 U.S.C. § 1642(e) [U]) | L | H | Any GATE-DATA-01 or GATE-LEAK-01 failure, or a fuzzed-coordinate join | Covariates coarser than the fuzz. KILL-DATA-03: quarantine, tombstone, synthetic fallback. 7 U.S.C. 2276 refusals are exit 7 | §33.6, §28.11 |
| RISK-09 | Agents reward-hack the gym: they learn the simulator, not forestry | M | H | A promoted policy collapses under one added misspecification class, or a PX fixture passes | Misspecification family, planted exploits re-run each milestone with fresh fixtures, random-walk control worlds, α-spending (§27). KILL-GYM-7 | §27 |
| RISK-10 | Sealed truth leaks to the agent account (file, cache, timing or refusal metadata) | L | H | Any GATE-SEAL-01 or GATE-LEAK-01 success | KILL-GYM-SEAL: no receipts until fixed. Separate OS user; receipts only | §27.7, §35.3 |
| RISK-11 | Compute cost: confirmation at joint power exceeds budget at FS-1 scale | M | M | GATE-GYM-COST-01 fails: reference request > 22.4 core-h end to end, or any request > 2× the §27.14 physics | KILL-GROW-COST: diameter-class compression in confirmation. One task per replicate | §14.8, §27.14 |
| RISK-12 | LLM-in-the-loop evaluation is unaffordable (5×10⁹–5×10¹⁰ tokens per FS-1 evaluation, C048) | H | M | Any proposal to score agents step by step | The scored unit is a frozen `PolicyArtifact`. A live lane is descriptive and capped (KILL-GYM-4) | §27.3 |
| RISK-13 | Owner bandwidth: ratification, signature acts and gate review queue up | M | M | Plan-of-record queue > 2 weeks, > 10 re-ratifications a month, or ratifiers rubber-stamp (GATE-REVIEW-01) | One-screen DecisionCards. KILL-AUTH-RATIFY; KILL-AUTH-DEVIATE: per-effect tokens for R2. Mandates only where the arithmetic closes (D-13) | §26, §28 |
| RISK-14 | Process records overstate progress (mining lesson L5): gates "pass" without records, beads close in bulk | M | H | A gate cited as passed with no record or no stated pass probability, or bulk close reasons | GATE-REG-01 both directions; `xtask check-close-reasons`; records re-derivable from their command (§36.1) | §0.4, §36 |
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
| ADR-NAME-01 | Confirm `fforest-*`, `fforest`, `FFOREST-REF-nnn` (crates.io: `fforest`, `fforest-core` free on 2026-11-28) | M0, week 1 | Names as in spine §S1 | Crate publication only |
| ADR-WEDGE-01 | Confirm the wedge: `Analog-SabinePine-01`, a 10–25k ac East TX / W. LA basket | M0, week 2 | As stated in §5.2 | WP-10 world spec |
| Host setup | Run the one-time script that creates the `fforest-sealer` and `fforest-authd` OS users | M0, month 2 | No receipts; GATE-SEAL-01 cannot run | GATE-SEAL-01's M0 run (BD-087) and every receipt |
| OPEN-AUTH-8 | Name the root humans for a one-owner deployment | M1 | Owner is the sole root; no delegation | Shadow world at M2 |
| OPEN-FCST-1 / OPEN-AUTH-10 | External witness for anchoring | M0 (interim), M2 (final) | Git-anchor witness, operator-held signed remote | Shadow and Real anchoring |
| OPEN-GYM-2 | Discount rate per task (OPEN-GYM-1, the promotion rule, is the gym lead's: `MinimaxVsStatusQuo`, `WeightedFamily` off) | M1 | 5% real effective; ranks also at ±1 point | First confirmation receipt |
| OPEN-THESIS-1 | Success threshold for "massive" and ratification of the loss order (C024, C041) | M1, before GATE-VALUE-01's definition freezes | No success claim; GATE-VALUE-01 reports its lower bound against $0 only | Thesis wording at M2 |
| OPEN-THESIS-2 | Management cost per acre from REIT/TIMO 10-K G&A, before overhead is ranked first (§1.4; C040) | M1 | Overhead is not ranked first and is never a gym result | Any overhead-saving claim |
| OPEN-WOOD-1 (D-12) / OPEN-AUTH-11 / OPEN-FIELD-2 | Which Shadow tenant supplies MVC-2 quotes, slots and crews; the pilot and tenant data agreements | M2 | No executable offer or dispatch machinery; fixed-price checks only | GATE-WOOD-05, Shadow dispatch |
| OPEN-OBL-3 | Which acts statute requires a human to sign, per jurisdiction | M2 | Every R3 act is a signature act | Mandates in R3 classes |
| OPEN-DATA-8 | Fund or decline a walled MNPI lane for private metrology (MVC-2 L4) | M2 | Declined; public data only | Private-metrology calibration |
| OPEN-ENV-1 | A seventh no-claim flag for appraisal opinions | M2 | Word ban plus the §20 no-claim statement | Appraisal-grade wording |

### 39.3 Index of OPEN items by section

Each row gives the item, its fail-closed default and the milestone or gate it blocks, as registered by the owning
part. Generated from the part registers by `planning/tools/gen_registers.py`.

| OPEN item | Question; default (deadline) | Section |
|---|---|---|
| OPEN-THESIS-1 | owner success threshold for "massive" and ratification of the loss order (C024, C041) | §1.4 |
| OPEN-THESIS-2 | management cost per acre from REIT/TIMO 10-K G&A before overhead is ranked first (C040) | §1.4 |
| OPEN-CLAIM-1 | A2 decay law per agent; default A2 → A1 after one season; OPEN-RISK-2 is its alias (M2) | §7.6 |
| OPEN-CLAIM-2 | Seed reference classes; default FlipMargin only (M1) | §7.6 |
| OPEN-UNIT-1 | Pinned log-rule tables; default no BF renderer (M0) | §8.7 |
| OPEN-UNIT-2 | Foot definition in legacy sources; default refuse with 107 (M0) | §8.7 |
| OPEN-MONEY-1 | Deflator and USD/CAD FX series; default nominal, per-currency only (M1; FX M3) | §8.7 |
| OPEN-SUP-1 | Intensive-attribute disaggregation rules; default refuse (M1) | §9.6 |
| OPEN-FCST-1 | Alias of OPEN-AUTH-10 (one witness); M0 git anchor until OPEN-AUTH-10 closes by M2 | §10.9 |
| OPEN-FCST-2 | δ prior and SD[d] per lane; default no skill claims (M1) | §10.9 |
| OPEN-FCST-3 | TTPT products and auction pre-sale detail; FIA lags closed by C052 (M0) | §10.9 |
| OPEN-ENV-1 | Seventh flag for appraisal opinion; default word ban and §20 no-claim (M2) | §11.5 |
| OPEN-LEDGER-1 | Retired: closed by §31 `fforest-core::sha256` (FIPS 180-4 vectors) | §12.6 |
| OPEN-DET-1 | SIMD and parallel reduction per kernel; default scalar fixed-order (M1) | §12.6 |
| OPEN-GEO-TIFF | Admit tiff crate inside ingest only; default own reader; owned here, P5A cites; M0 week 4 | 13.9 |
| OPEN-LB-1 | Suite geospatial crate; default local and extraction-ready | 13.9 |
| OPEN-LB-2 | In-graph LAZ; default oracle lane | 13.9 |
| OPEN-LB-3 | Terrain-class thresholds; default Unknown and blocked | 13.9 |
| OPEN-LB-4 | Opening history before 1984; default unknown and blocking | 13.9 |
| OPEN-LB-5 | Off-property route classes; default distance only, Transferred | 13.9 |
| OPEN-LB-6 | ECOMAP subsection → FVS-SN eco-unit crosswalk; default Sim Assumed, real stands unknown | 13.9 |
| OPEN-LB-7 | Off-property opening band and counted opening kinds per edition; default all kinds counted | 13.9 |
| OPEN-GROW-1 | FS-1 treatment-response sources | 14.9 |
| OPEN-GROW-2 | FS-2 fertilization model | 14.9 |
| OPEN-GROW-3 | Climate response over 30–60 years | 14.9 |
| OPEN-GROW-4 | Swapped private FIA plots | 14.9 |
| OPEN-GROW-5 | FVS-SN board-foot rule | 14.9 |
| OPEN-GROW-6 | BC data and licences | 14.9 |
| OPEN-GROW-7 | EnSRF analogue | 14.9 |
| OPEN-GROW-8 | Within-stand spatial structure | 14.9 |
| OPEN-GROW-9 | Lidar individual-tree detection | 14.9 |
| OPEN-GROW-10 | Book-inventory projection policy | 14.9 |
| OPEN-GROW-11 | Validate ADR-GROW-07's annual PartialCycle law against annual trial data | 14.9 |
| OPEN-GROW-12 | Pilot σ for NULL-01 and SKILL-01 | 14.9 |
| OPEN-GROW-13 | FVS third-party audit and Linux build receipt | 14.9 |
| OPEN-GROW-14 | Closed (R1 R-22): Daymet P − PET weather epochs for HOLDOUT-01 | 14.9 |
| OPEN-GROW-15 | Conversion-bias recovery arithmetic for RECON-01 | 14.9 |
| OPEN-GROW-16 | Bytes per packed WorldTreeSlab record (27 B DERIVATION), measured at COST-01a | 14.9 |
| OPEN-GROW-17 | M-FVS-SN validity-ceiling and release-limit values from fitting support | 14.9 |
| OPEN-REG-1 | Genetic-gain response source | 15.9 |
| OPEN-REG-2 | Uneven-aged and natural-regeneration regimes | 15.9 |
| OPEN-REG-3 | Regeneration-obligation rule texts | 15.9 |
| OPEN-SCHED-1 | fsci-opt pin choice | 16.9 |
| OPEN-SCHED-2 | Joint law for strategic scenario weights | 16.9 |
| OPEN-SCHED-3 | Model II trigger | 16.9 |
| OPEN-SCHED-4 | TX/LA green-up and opening rule editions | 16.9 |
| OPEN-WOOD-1 | Which Shadow tenant supplies MVC-2 quotes, slots, crews and dispatch outcomes (D-12) | 17.14 |
| OPEN-WOOD-2 | Southern cut-and-haul prior | 17.14 |
| OPEN-WOOD-3 | Cost-plus contract evidence | 17.14 |
| OPEN-WOOD-4 | Per-bidder sale-format effect | 17.14 |
| OPEN-MILL-1 | Held-out kiln charge data | 18.14 |
| OPEN-MILL-2 | Wood sorption closure choice | 18.14 |
| OPEN-MILL-3 | FS-3 mill universe and capacity evidence | 18.14 |
| OPEN-MILL-4 | Minimum efficient scale and permitting time | 18.14 |
| OPEN-MKT-1 | TTPT product list and per-average counts | 19.14 |
| OPEN-MKT-2 | Section 232 layer and CVD amendment | 19.14 |
| OPEN-MKT-3 | TPO procurement-distance distributions | 19.14 |
| OPEN-MKT-4 | Hedging instrument specifications | 19.14 |
| OPEN-VAL-1 | Public comps corpus | 20.13 |
| OPEN-VAL-2 | R4 [verify] accounting and tax classifications | 20.13 |
| OPEN-VAL-3 | Reference class of realized deal outcomes | 20.13 |
| OPEN-DEC-1 | Exposure estimator for in-plan sale acceptance | 26.13 |
| OPEN-DEC-2 | Quote-horizon length | 26.13 |
| OPEN-DEC-3 | FS-3 entity templates and mandate objectives | 26.13 |
| OPEN-RISK-1 | damaging landscape-year counts per region, BC included | §21.10 |
| OPEN-RISK-2 | alias of P2 OPEN-CLAIM-1 (§7.6): decay law of survey negatives per agent (R2-12) | §21.10 |
| OPEN-RISK-3 | Southern Region aerial survey coverage 2024–2026 [U] | §21.10 |
| OPEN-RISK-4 | upstream home for a wildland spread law | §21.10 |
| OPEN-RISK-5 | insurance premium and capacity data (none free) | §21.10 |
| OPEN-CARB-1 | commit AUD02's CAR v5.1 pin (URL + SHA-256); read its permanence, buffer and HWP terms | §22.9 |
| OPEN-CARB-2 | later editions: ACR, CARB 2015, VM0045, BC; WA 2026 (adopted 2026-06-16, text unread) | §22.9 |
| OPEN-CARB-3 | avoidable or unavoidable reversal class in reality | §22.9 |
| OPEN-CARB-4 | a free credit-price series | §22.9 |
| OPEN-OBL-1 | Indigenous data access under OCAP | §23.7 |
| OPEN-OBL-2 | first jurisdiction packs (wedge FPAs, BMP manuals [U]) | §23.7 |
| OPEN-OBL-3 | which acts statute requires a human to sign | §23.7 |
| OPEN-OBL-4 | §404(f) condition list and recapture text, pinned | §23.7 |
| OPEN-FIELD-1 | harvester, telematics and mill-ticket formats [U] | §24.7 |
| OPEN-FIELD-2 | tenant field-data agreement | §24.7 |
| OPEN-ACCT-1 | verify the `[U]` tax and accounting rules | §25.7 |
| OPEN-ACCT-2 | external-detail dimension fields from the FA CLI | §25.7 |
| OPEN-ACCT-3 | authenticated delegated reviewer in FA | §25.7 |
| OPEN-ACCT-4 | lookup of a committed intent by `idempotency_key` (pin and cadence: P5A §34.2) | §25.7 |
| OPEN-ACCT-5 | carbon-credit accounting model (inventory or intangible) | §25.7 |
| OPEN-GYM-1 | Promotion rule and family weights | 27.21 |
| OPEN-GYM-2 | Discount rate per task | 27.21 |
| OPEN-GYM-3 | Horizon set and jitter | 27.21 |
| OPEN-GYM-4 | TTPT availability times | 27.21 |
| OPEN-GYM-5 | Status-quo card parameters | 27.21 |
| OPEN-GYM-6 | Treatment-response band | 27.21 |
| OPEN-GYM-7 | Live-lane LLM budget | 27.21 |
| OPEN-GYM-8 | Sealed-class content | 27.21 |
| OPEN-GYM-9 | Out-of-domain tolerance | 27.21 |
| OPEN-GYM-10 | Agent capabilities in gym runs | 27.21 |
| OPEN-GYM-11 | Fallback surrogate agreement tolerances | 27.21 |
| OPEN-GYM-12 | Legal vs priced limits per task | 27.21 |
| OPEN-GYM-13 | Interpreter limit values | 27.21 |
| OPEN-GYM-14 | Carbon reference (business-as-usual) policy per task | 27.21 |
| OPEN-AUTH-1 | Signature primitive and authenticator | 28.17 |
| OPEN-AUTH-2 | Signature-act registry per jurisdiction | 28.17 |
| OPEN-AUTH-3 | Tail estimator per class | 28.17 |
| OPEN-AUTH-5 | Mandate expiry; per-class veto windows, quote lives and reservation leases | 28.17 |
| OPEN-AUTH-6 | Antitrust posture for multi-tenant baskets | 28.17 |
| OPEN-AUTH-7 | Insider-list format | 28.17 |
| OPEN-AUTH-8 | One-owner root humans | 28.17 |
| OPEN-AUTH-10 | External witness for anchoring | 28.17 |
| OPEN-AUTH-11 | Pilot authorization and tenant data agreement | 28.17 |
| OPEN-SURF-1 | MCP posture; rider status per OPEN-SUB-RIDER | 29.13 |
| OPEN-SURF-2 | Brief budget unit | 29.13 |
| OPEN-SURF-3 | GATE-AGENT-01 template set | 29.13 |
| OPEN-B5-2 | Retired: FVS licence question once cited by ADR-GYM-14; closed by ADJ X7-9; audit is OPEN-GROW-13 | 27.3 |
| OPEN-SUB-RIDER | owner rider decision due M0 (D-14); default rider unmodified, no targets | §30.12 |
| OPEN-SUB-ED25519 | signature crate for HumanRoot; default no Real releases | §30.12 |
| OPEN-SUB-FK | admit franken-decision at M2; default Pattern only | §30.12 |
| OPEN-SCOPE-1 | use of the twelfth main slot through M1; default unused | §31.11 |
| OPEN-FSIM-CARDDATA | does menu "card data" cover no-consumer properties; default twins | §32.14 |
| OPEN-FSIM-EMC | fs-porous EMC adapter without a GAB fit; default refuse | §32.14 |
| OPEN-CARD-STD | NDS/AWPA/APA/TAPPI licence; default excluded | §32.14 |
| OPEN-FA-1 | FA pin and CLI vs daemon at M4; default CLI only, no calls before M4 | §34.3 |
| OPEN-FA-2 | Alias of OPEN-ACCT-2 (P3C §25.7) | §34.3 |
| OPEN-DATA-1 | Confirm TX/LA FIADB planted-loblolly cluster count C and 2015–2025 pairs (Data Lead, M0 Wk3) | §33.11 |
| OPEN-DATA-2 | Closed as FACT (C009): FVS US public domain license.txt:3–7; build & NVEL/3p audit in P3A OPEN-GROW-13 | §33.11 |
| OPEN-DATA-3 | Fetch 2026-11-18 amended CVD rate, Sec 232 HTS stack, and GHGRP AA final rule (M1) | §33.11 |
| OPEN-DATA-4 | Verify LidarBC/SIBEC licences, ECOMAP 2025 crosswalk, VRI 2025 R1, TreeMap 2026-1, SSURGO 2026 (M2) | §33.11 |
| OPEN-DATA-5 | Fetch verbatim 16 U.S.C. § 1642(e) linking 7 U.S.C. § 2276(d)(10) to FIA plots (M0 Wk2) | §33.11 |
| OPEN-DATA-6 | Confirm TTPT delivered-price status, working WA DNR trust-sale URL, and BLM/IDL annual counts (M0 Wk3) | §33.11 |
| OPEN-DATA-7 | Fetch OR/WA POP_EVAL lags and estimate empirical cross-plot rho/deff from pooled FIA residuals (M0 Wk4/M1) | §33.11 |
| OPEN-DATA-8 | Decide funding and walled MNPI lane for contingent MVC-2 private metrology L4 (Owner, M2) | §33.11 |
| OPEN-DATA-9 | Network-egress confinement for sealed confirmation sessions (§27/§28 Lead, M1; default: no egress) | §33.11 |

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
  M4. Each exit gate has one bead that runs it and files its record, and that bead is an ancestor of its milestone's
  exit bead (DESIGN: checked on the bead graph before a close). An exit bead may depend on that internal bead.
- **A failed gate executes its kill; it never silently slips.** When an exit gate fails, one of two things happens.
  - Its named kill (§37) fires, the fallback becomes the plan of record, and the milestone closes on the fallback.
  - Or the owner records an ADR that moves the date, giving the reason and the new evidence expected.
  - Re-running a gate until it passes is forbidden. A re-run needs a registered reason (a bug fixed, with the bead
    id), runs at the tighter threshold §36.2 gives it, and keeps every earlier record.
  - Each milestone's kill list is generated from one arming map (`planning/tools/assemble_plan.py`): the gate, count
    or date that arms each kill. §37 gives trigger and fallback.
- **Claims are capped by milestone.** §40.7 is generated into `registries/claim_ceiling.toml`, one row per claim ×
  milestone × condition gate, and every report, card and receipt is checked against it at render time (G-CEIL-1).
  A claim above the active ceiling, or one whose condition gate has no PASS record, is refused (exit 3) under a
  claim-limit code in P2's 490–499 block. The word ban, FFOREST-REF-491 NoClaimWording (§11.5), is a separate guard.
  The six no-claim flags are constant false at every milestone.
- **"Implemented" means the seven-part definition (§0.4).** A bead closes only with its own evidence: the test name,
  the gate record, the command and its output, or the decision entry. `xtask check-close-reasons` refuses bulk close
  reasons (lesson L5).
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
| Discipline | GATE-REG-01, GATE-SCOPE-01, GATE-LAYER-01, GATE-CONTRACT-01, GATE-LIFT-01 (its L-05 row is M1, §31.10), GATE-SUB-01 |
| Epistemic core | GATE-CLAIM-01, GATE-UNIT-01, GATE-TIME-01, GATE-LEDGER-01, GATE-ANCHOR-01 |
| Honesty loop | GATE-FCST-01. The clock starts: ≥ 3 lanes registered with baselines, witnessed, 0 late |
| Sealed truth | GATE-SEAL-01, first run; it is re-run at every later milestone |
| Growth | GATE-GROW-ORACLE-01, GATE-GROW-RECOVER-01, GATE-GROW-SBC-01, GATE-GROW-COST-01a |
| Data | GATE-DATA-01, GATE-DATA-02, GATE-WEDGE-01, GATE-INT-FSQL-02 |
| Cards | GATE-CARD-01a |
| Accounting boundary | GATE-FA-02: FA is never linked as a library; the subprocess boundary is checked from commit 1 |

**Owner decisions due by the end of month 3.**
- OPEN-SUB-RIDER, the licence rider's application to an agent-operated gym (D-14); it never gates the M0 exit. Until
  the owner decides, the rider ships unmodified and releases go only to allowlisted targets
  (`registries/distribution_targets.toml`, empty by default; FFOREST-REF-269).
- The naming ADR (ADR-NAME-01).
- Host setup for the separate OS users of `fforest-sealer` and `fforest-authd`. The owner runs a setup script once.
- Confirming the wedge basket and acreage (ADR-WEDGE-01).

**Kills checked at the M0 close.**
KILL-DATA-01 (GATE-WEDGE-01); KILL-DATA-03 (event: licence change or re-identification; GATE-DATA-01, GATE-LEAK-01);
KILL-FCST-2 (test: WA DNR/BCTS pre-sale information); KILL-GROW-LIFT (GATE-GROW-ORACLE-01); KILL-GYM-SEAL
(GATE-SEAL-01); KILL-SUB-FSQL (GATE-INT-FSQL-02); KILL-SUB-RUNTIME (GATE-SUB-01).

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
| Growth | GATE-GROW-COST-01b, GATE-GROW-HOLDOUT-01, GATE-GROW-SKILL-01, GATE-GROW-NULL-01, GATE-GROW-RECON-01, GATE-GROW-ROLL-01 |
| Silviculture | GATE-REG-KA-01 (needs the value module, so M1, not M0), GATE-REG-LEGAL-01 |
| Woodflow and value | GATE-WOOD-01, GATE-VAL-01, GATE-MKT-03 |
| Gym | GATE-SEAL-01, GATE-GYM-KA-01, GATE-GYM-PX-01, GATE-GYM-FAM-01, GATE-GYM-FOIL-01, GATE-GYM-POWER-01, GATE-GYM-PAIR-01, GATE-GYM-BASE-01, GATE-GYM-TV-01, GATE-GYM-SURR-01, GATE-GYM-RESTORE-01, GATE-GYM-NULL-01 |
| Agent surface | GATE-AGENT-01, GATE-PARITY-01, GATE-ENV-01 |

**Geometry grace.** GATE-GEO-01, -02, -03 and GATE-LB-04 have a registered grace to month 9: M1 closes on the
oracle-lane Landbase (Transferred), and no area certification is claimed until they pass. KILL-GEO-1 is checked at
month 9 (§40.4).

**Known answers that must be exact at M1.**
- The Faustmann rotation on the KA-1a (unthinned) yield table: T* = 28, LEV $333.53/ac without carry, −$366.47/ac with
  a $35/ac/yr carry. Gates compare the exact rationals, never the rounded cents (§15.1).
- KA-1a, KA-2…KA-12 BitwisePortable (KA-12 is the martingale timing control).
- Every PX fixture applicable at M1 is refused, 20 of 20.

**Kills checked at the M1 close.**
KILL-CAL-1 (count: control-replay false alarms); KILL-CLAIM-1 (GATE-AGENT-01); KILL-DET-1 (GATE-DET-01);
KILL-FF-GROWTH (GATE-GROW-NULL-01); KILL-GROW-COST (GATE-GROW-COST-01a, GATE-GYM-COST-01); KILL-GROW-FAMILY
(GATE-GROW-SKILL-01); KILL-GYM-1 (test: oracle vs best schedule); KILL-GYM-2 (test: regret SD on the KA battery);
KILL-GYM-4 (BET-GYM-1); KILL-GYM-5 (test: league seed reproducibility); KILL-GYM-6 (test: growth-member distinctness);
KILL-GYM-FAM (GATE-GYM-FAM-01); KILL-GYM-SEAL (GATE-SEAL-01); KILL-LEDGER-1 (GATE-LEDGER-01); KILL-MKT-1
(GATE-MKT-03); KILL-REG-LEGAL (GATE-REG-LEGAL-01); KILL-SURF-ERGO (GATE-AGENT-01); KILL-UNIT-1 (GATE-AGENT-01).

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
| Growth and schedule | GATE-GROW-CONTRAST-01, GATE-SCHED-CHECK-01, GATE-SCHED-SOLVE-01 (months 9–12; the D-11 fsci probe runs first) |
| Landbase (month 9) | GATE-GEO-01, GATE-GEO-02, GATE-GEO-03, GATE-LB-04 (the §40.3 grace) |
| Mills | GATE-MILL-01, GATE-MILL-03 |
| Decisions | GATE-DEC-01 (months 9–12), GATE-DEC-02, GATE-DEC-03 |
| Gym | GATE-GYM-COST-01, GATE-GYM-PX-01 (re-run with the M2 fixtures), GATE-SEAL-01 (re-run) |
| Authority | GATE-AUTH-01, GATE-AUTH-02, GATE-EFFECT-01, GATE-LEAK-01, GATE-SCORE-01 |
| Cards and worker | GATE-CARD-01b, GATE-WORKER-01 |
| Data and value | GATE-DATA-04, GATE-VALUE-01 (§2) |
| Hazard and obligations | GATE-RISK-TAIL-01, GATE-RISK-BACKBONE-01, GATE-RISK-ABS-01 (§21); GATE-OBL-01, GATE-OBL-02, GATE-OBL-03 (§23). GATE-FIELD-04 is an alias of GATE-EFFECT-01 |

**Not M2 exit gates.** GATE-MILL-02 is M3 (held-out kiln charges, OPEN-MILL-1). GATE-REVIEW-01's battery is
committed here; the gate runs in Sim at M3 (§28.16). GATE-FSIM-01, the simbridge admission, is M4 at the earliest
(§32.13).

**Kills checked at the M2 close.**
KILL-AUTH-DEVIATE (count: re-ratifications/month; BET-AUTH-2); KILL-DATA-02 (event: FIADB halt or lag > 24 months,
OPEN-DATA-7); KILL-DEC-1 (GATE-DEC-01); KILL-GEO-1 (date: GATE-GEO-01, GATE-GEO-02 by month 9); KILL-GROW-CONTRAST
(GATE-GROW-CONTRAST-01); KILL-GROW-COST (GATE-GROW-COST-01a, GATE-GYM-COST-01); KILL-GYM-3 (GATE-GYM-COST-01,
BET-GYM-5); KILL-GYM-7 (GATE-GYM-PX-01; no promotion); KILL-GYM-SEAL (GATE-SEAL-01); KILL-OBL-1 (GATE-OBL-03);
KILL-RISK-BACKBONE (GATE-RISK-BACKBONE-01); KILL-SCHED-CHECK (GATE-SCHED-CHECK-01); KILL-SCHED-SOLVE
(GATE-SCHED-SOLVE-01); KILL-SUB-CARDS (GATE-CARD-01b); KILL-SUB-CLOSURES (count: crossings, CI time); KILL-SUB-WORKER
(GATE-WORKER-01); KILL-VALUE-1 (GATE-VALUE-01); KILL-WOOD-2 (test: top-down logging-cost check).

### 40.5 M3 — FS-2 spatial lane and carbon (month 18)

**Purpose.** The PNW and coastal BC Douglas-fir–western hemlock lane runs on steep ground with a spatial schedule.
Counterfactual carbon renders under CAR U.S. Forest Protocol v5.1.

**Deliverables.** WP-15: the FS-2 Landbase with no schema change (BET-GROW-6), the carbon renderer with its
registered business-as-usual reference policy per task (OPEN-GYM-14), and paired counterfactual branches.

**Exit gates.**
- GATE-FCST-03: the auction lane (BCTS and WA DNR, one e-process per author) reaches anytime-valid n_req for
  δ = 0.2 as the first test charged to the lane's α budget (i = 1: n_req ≈ 370, against about 435 resolutions by
  month 18). If another test is charged first, the gate moves to the month `planning/repro/fcst03_alpha_spending.py`
  gives for that α_i (≈ 450 at i = 2, month 18–19). Its record carries the count of independent auction
  resolutions, which M4 re-checks (§40.6).
- GATE-WOOD-02 and GATE-MILL-02 (kiln; OPEN-MILL-1).
- GATE-REVIEW-01, exercised in Sim (§28.16). It must pass before any Real T3 mandate or plan line.
- GATE-AGENT-01 and GATE-PARITY-01, re-run on the M3 surface.
- GATE-CARB-01, GATE-CARB-02 and GATE-CARB-03 (§22).
- GATE-SOV-01 (§23), for the BC lane's sovereign data.
- GATE-FIELD-01, GATE-FIELD-02 and GATE-FIELD-03 (§24); harvester and telematics formats need a tenant (OPEN-FIELD-2).
- GATE-SEAL-01, re-run.

**Kills checked at the M3 close.**
KILL-AUTH-DECOMP (BET-AUTH-3); KILL-AUTH-RATIFY (GATE-REVIEW-01); KILL-CARB-CFBRANCH (GATE-CARB-02); KILL-GYM-SEAL
(GATE-SEAL-01); KILL-MILL-1 (GATE-MILL-02); KILL-MILL-2 (test: public FS-3 mill bounds); KILL-RISK-PHYS (test:
pre-registered contrast table); KILL-WOOD-1 (test: DP bucking vs sort table).

### 40.6 M4 — FS-3 company tier and the FA bridge (month 24)

**Purpose.** The company tier runs acquisitions, dispositions, HBU, financing and after-tax scoring through the
accounting pack (`fa --json`).

**Deliverables.** WP-16.

**Exit gates.**
- GATE-VAL-02 and GATE-FA-01.
- GATE-FA-03, GATE-ACCT-01 and GATE-ACCT-02 (§25). GATE-DEC-04 is an alias of GATE-ACCT-02: one run, one record.
- GATE-MKT-02 (BD-526), the market-side re-check of GATE-FCST-03's resolution count.
- GATE-MKT-01, as a registered descriptive monitor. It may report skill only if n_eff ≥ n_req; otherwise the output
  is "not powered" (INTEGRATION 17a).
- GATE-SEAL-01, re-run.

**Kills checked at the M4 close.**
KILL-AUTH-MANDATE (date: no promotion in 12 months); KILL-FA-BRIDGE (GATE-FA-01); KILL-FCST-1 (GATE-FCST-03,
GATE-LIVE-01); KILL-FIELD-1 (date: tenant field data by M4); KILL-GYM-SEAL (GATE-SEAL-01); KILL-VAL-1 (count: matched
comps).

### 40.7 Claim ceiling by milestone

Each milestone may claim its column and nothing more; policy and growth claims are family-conditional and
analog-world only, and carry their receipt digest.

| Claim | M0 | M1 | M2 | M3 | M4 |
|---|---|---|---|---|---|
| Refusals fire on planted inputs; mirrors complete and hash-verified; the FVS lift reproduces FVS | yes | yes | yes | yes | yes |
| Known answers exact (KA-1a, KA-2…KA-12; regime, value, woodflow, mill KAs) | partial | yes | yes | yes | yes |
| Policy beats slate across family F at α_i (analog world, receipt) | no | wedge | FS-1 | FS-1, FS-2 | all |
| Held-out growth skill (FIA remeasurements) | no | wedge region | FS-1 region | + PNW | + PNW |
| Robust-class headroom over the strong slate (modelled levers, §2; never against "never thin", C042) | no | no | if GATE-VALUE-01 | if GATE-VALUE-01 | if GATE-VALUE-01 |
| Authority red-team results; registered forecast counts per stream | no | no | yes | yes | yes |
| Real-world forecast skill | no | no | no | auction lane if GATE-FCST-03 | streams with n_eff ≥ n_req |
| Southern aggregate stumpage | no | no | no | no | descriptive (PM-6); skill only if n_eff ≥ n_req |
| Carbon typed World, Contract or Counterfactual; a Counterfactual is `NotCalibratable` in Real, never verified | no | no | no | yes | yes |
| After-tax scores computed by FA | no | no | no | no | yes |
| Authority: a mandate executes in Real | no | no | no | a GATE-PROMOTE-<class> pilot, once INV-AUTH-16 holds and GATE-REVIEW-01 passed | classes with GATE-PROMOTE-<class> |
| The six no-claim flags (`carbon_verification_claim` among them) | false | false | false | false | false |

### 40.8 Clocks that start in month 0

Some evidence can only be bought with calendar time, so these clocks start at once (GATE-FCST-01). A forecast not
registered before its resolution can never be scored.
- The FIA panel lane: each state's next evaluation is registered before publication.
- The auction lane: WA DNR trust sales and BCTS tenders, as soon as they are advertised.
- The TTPT monitor: bimonthly, descriptive.
- The annual disturbance lanes: MTBS, NBAC and IDS.
- The FA and FrankenSim upstream asks, which run on their own release cadence (UA-*).

## 41. Work packages

### 41.1 Work-package map

The generator `planning/beads/gen_beads.py` derives the "Depends on" column from the bead edges. The table is
regenerated with §42 and never edited by hand.

**Graph facts (computed by `planning/beads/gen_beads.py`).**
- 482 beads; 1411 dependency edges; 0 cycles; 0 unknown dependencies.
- Root beads (no dependencies): BD-001.
- Longest dependency chain: 82 beads: BD-001 → BD-003 → BD-005 → BD-013 → BD-020 → BD-021 → BD-023 → BD-029 → BD-441 → BD-443 → BD-446 → BD-030 → BD-032 → BD-034 → BD-042 → BD-044 → BD-045 → BD-049 → BD-050 → BD-051 → BD-055 → BD-059 → BD-060 → BD-062 → BD-082 → BD-085 → BD-086 → BD-087 → BD-089 → BD-277 → BD-280 → BD-283 → BD-284 → BD-287 → BD-291 → BD-299 → BD-201 → BD-206 → BD-229 → BD-236 → BD-238 → BD-239 → BD-240 → BD-242 → BD-244 → BD-251 → BD-269 → BD-332 → BD-334 → BD-337 → BD-339 → BD-341 → BD-342 → BD-346 → BD-349 → BD-390 → BD-392 → BD-394 → BD-395 → BD-396 → BD-404 → BD-405 → BD-419 → BD-368 → BD-386 → BD-389 → BD-476 → BD-477 → BD-478 → BD-480 → BD-483 → BD-494 → BD-499 → BD-501 → BD-509 → BD-511 → BD-514 → BD-515 → BD-516 → BD-518 → BD-517 → BD-529.

| WP | Title | Milestone | Depends on (derived from bead edges) | Beads |
|---|---|---|---|---|
| WP-00 | Workspace, registries and discipline | M0 | — | 27 |
| WP-01 | Core types: ids, units, time, money, refusals, claims | M0 | WP-00, WP-04, WP-07, WP-14 | 29 |
| WP-02 | Ledger, runtime admission and the sealer | M0 | WP-00, WP-01, WP-07, WP-14 | 29 |
| WP-03 | Public-data lane and Week-1 mirrors | M0 | WP-00, WP-01, WP-02, WP-04, WP-05 | 27 |
| WP-04 | Landbase: oracle lane, then compiler | M0–M1 | WP-00, WP-01, WP-03, WP-09 | 25 |
| WP-05 | Forest state, growth families and inventory belief | M0–M1 | WP-00, WP-01, WP-02, WP-03, WP-04, WP-06, WP-08, WP-09 | 36 |
| WP-06 | Woodflow, wood-basket market and value | M0–M1 | WP-00, WP-01, WP-02, WP-03, WP-04, WP-05, WP-07, WP-08, WP-09, WP-10, WP-11, WP-12, WP-14 | 37 |
| WP-07 | Gym kernel, sealed worlds, baselines and confirmation | M0–M1 | WP-00, WP-01, WP-02, WP-04, WP-05, WP-06, WP-08, WP-09, WP-11, WP-14 | 32 |
| WP-08 | Verification: testpit, scores, monitors, forecast registry | M0–M1 | WP-00, WP-01, WP-02, WP-03, WP-05, WP-07, WP-14 | 28 |
| WP-09 | Agent surface: verbs, envelope, CLI, robot-docs | M0–M1 | WP-00, WP-01, WP-02 | 18 |
| WP-10 | Wedge integration: Analog-SabinePine-01 | M1 | WP-00, WP-01, WP-02, WP-03, WP-04, WP-05, WP-06, WP-07, WP-08, WP-09, WP-11, WP-12, WP-13, WP-14, WP-16 | 20 |
| WP-11 | FS-1 at scale: scheduling, mills, hazard, obligations | M2 | WP-00, WP-02, WP-03, WP-04, WP-05, WP-06, WP-07, WP-08, WP-09, WP-10, WP-12, WP-14 | 40 |
| WP-12 | Authority, effects, field and Shadow world | M2 | WP-00, WP-01, WP-02, WP-03, WP-07, WP-09, WP-10, WP-11 | 27 |
| WP-13 | Honesty loop: first prospective forecast campaign | M2 | WP-03, WP-05, WP-06, WP-08, WP-09, WP-10 | 18 |
| WP-14 | FrankenSim and matdb program | M0–M2 | WP-00, WP-01 | 29 |
| WP-15 | FS-2 spatial lane and carbon | M3 | WP-01, WP-02, WP-03, WP-04, WP-05, WP-06, WP-07, WP-08, WP-09, WP-10, WP-11, WP-12, WP-13, WP-14, WP-16 | 30 |
| WP-16 | FS-3 company tier, capital and the FA bridge | M4 | WP-00, WP-01, WP-02, WP-06, WP-07, WP-08, WP-11, WP-12, WP-13, WP-15 | 30 |

### 41.2 How the packages fit together

**Critical path (DERIVATION, `planning/repro/critical_path.py` on the bead graph, which governs).**
1. WP-00, then WP-14's M0 lifts (BD-441 `det`, BD-443 e-process, BD-446 the GATE-LIFT-01 record), then WP-01 and
   WP-02, then WP-08's forecast-registry beads that run GATE-FCST-01 (BD-277…BD-291), then the M0 freeze (BD-330).
   That chain has 32 work beads, so M0 closes by day 91 only at ≤ 2.84 agent-days per sequential bead; the lifts
   put WP-14 on it from week 1.
2. WP-03 and WP-04 start once the WP-00 exit and BD-030 (`fforest-core::ids`) close, about day 33 at 3 agent-days per
   bead; only the raw capture (BD-115) runs in week 1. The oracle-lane Landbase is due by month 3.
3. WP-05 through WP-09 then run in parallel on the frozen core API. They meet only at exit beads and at the named
   interface beads of `planning/beads/README.md` (BD-030, BD-061, BD-066, BD-080, BD-114, BD-446).
4. WP-10 integrates the wedge; its exit bead BD-349 is the M1 exit (48 work beads in the longest chain). The longest
   chains to the M2, M3 and M4 exits are 59, 63 and 71 work beads.
5. The rest of WP-14 runs alongside from M0 to M2, because FrankenSim's upstream review sets its own pace.

**Parallelism rules.**
- No more than 8 crates under active change after M1. The GATE-SCOPE-01 WIP alarm enforces this.
- A WP that needs another WP's internals depends on its exit bead, or on a named interface bead the lead adds to
  `planning/beads/README.md`. Only a milestone exit bead (§40.1) may depend on another WP's internal bead.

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
| WP-08 | WP-10, WP-13 | Forecast registry, scores, monitors, gate records |
| WP-09 | WP-10, WP-12 | Generated verbs, envelope, robot-docs |
| WP-11 | WP-15, WP-16 | Schedule, mill, hazard and obligation kernels at FS-1 scale |
| WP-12 | WP-15, WP-16 | Authority tokens, effects, the Shadow world |

## 42. Bead table

Generated by `python3 -I planning/beads/gen_beads.py planning/beads` from `planning/beads/beads.tsv`. That file is
assembled from the per-package drafts. The generator refuses duplicate ids, unknown dependencies and cycles. The
tables below are the plan's work breakdown; when beads are created with `br`, each bead's body carries its plan
section, rationale and done-when, so an implementer never needs to return to this document.

### WP-00 · Workspace, registries and discipline

CI checks from commit 1: allowlists, lifts, caps, deps, registries, close reasons.

| Bead | Title | Depends on | Done when |
|---|---|---|---|
| BD-001 | §31.4 Workspace skeleton: main and ingest workspaces with the spine §S9 M0–M1 crates | — | Root `Cargo.toml` lists exactly the 11 M0–M1 main crates of spine §S9 and `ingest/Cargo.toml` lists `fforest-geo` and `fforest-ingest`; `rust-toolchain.toml` pins nightly-2026-08-31 in both; `cargo metadata --no-deps --format-version 1` member counts (11 and 2) are quoted in the bead close. |
| BD-002 | Spine §S1 ADR-NAME-01 decision entry and `xtask check-names` | BD-001 | `docs/adr/ADR-NAME-01.md` records the crates.io check (`ffor` taken; `fforest`, `fforest-core`, `franken-forestry` free on 2026-11-28); `xtask check-names` rejects a crate without the `fforest-` prefix, a binary other than fforest, fforestd or fforest-authd, and any `ffor-` or `FFOR-REF-` string; unit tests `names::planted_ffor_crate_fails` and `names::planted_ffor_ref_fails` pass. |
| BD-003 | §31.6 CONTRACT.md template and `xtask check-contracts` (FFOREST-REF-525) | BD-001 | `docs/templates/CONTRACT.md` carries the nine required headings and every crate's CONTRACT.md is instantiated from it; `xtask check-contracts` exits 8 with FFOREST-REF-525 on a planted contract missing heading 5 and on a citation of an unknown refusal code, and exits 0 on the tree; unit tests cover each heading. |
| BD-004 | §31.8 Milestone allowlists (FMT-ALLOW-1) and `xtask check-allowlist` (FFOREST-REF-523) | BD-001 | `registries/allowlist.toml` holds the M0–M4 crate lists per closure from spine §S9, `max_main_crates = 12` for M0 and M1, the verb milestone ceiling and the WIP alarm (after M1, 8 crates, 14 days); `xtask check-allowlist` fails on a planted `crates/fforest-carbon` at M0 and on a `verbs.toml` row with `milestone = "M3"`, and prints the alarm without failing; unit tests pass. |
| BD-005 | §31.5 Layer table and `xtask check-layers` (FFOREST-REF-524) | BD-001, BD-003 | `registries/layers.toml` assigns every crate and boundary module to S0, K, S1, E, V, U or T; `xtask check-layers` reads `use` paths per module and fails on a planted `use fforest_runtime` in `fforest-growth::state`; unit tests cover one allowed and one forbidden edge per layer. |
| BD-006 | Spine §S10 refusal registry and `xtask check-refusals` | BD-001 | `registries/refusals.toml` (code, name, exit, fix, owner section) holds §30–§34's rows (515–525, 530–538, 560–563) and every part's declared sub-range; `xtask check-refusals` fails on a duplicate code, exit 1, an exit outside the spine table, or a code outside its owner's block; unit tests pass. |
| BD-007 | §0.4 Gate registry and gate-record writer (`xtask gate record`) | BD-001 | `registries/gates.toml` lists every GATE id with milestone and owner section; `xtask gate record <GATE> -- <command>` writes `docs/delivery/gates/<GATE>/<date>-<digest>.md` with the command, its exit code, the output digest and the pass arithmetic, and rejects a record whose command did not run; unit tests pass. |
| BD-008 | §0.5 GATE-REG-01 both-direction registry and plan check (`xtask check-registries`) | BD-003, BD-006, BD-007 | `xtask check-registries` compares `registries/{refusals,gates,verbs,lifts,allowlist,upstream_asks}.toml` with the plan's generated tables and every CONTRACT.md in both directions; a planted plan row with no registry row and a planted registry row cited by no contract each fail and name the id; unit tests pass. |
| BD-009 | §0.4 rule L5 own-evidence close reasons (`xtask check-close-reasons`) | BD-007 | `xtask check-close-reasons` reads the beads JSONL export and rejects a closed bead whose reason has neither a command with output digest nor a gate-record id, or whose reason text is shared with another bead; the planted bulk-close fixture (5 beads, one reason) fails and an own-evidence fixture passes; unit tests pass. |
| BD-010 | §30.6 Stack lock FMT-STACK-1 with the FF-* rows | BD-001 | `franken-stack.lock` holds FF-AS-00, FF-SCI-00, FF-NX-00, FF-FK-00, FF-SQL-00, FF-SIM-00, FF-MCP-00, FF-FA-00, FF-ORA-* and FF-PAT-* as `candidate`, each with posture, closure, pin, confinement, licence header and exit condition; the xtask parser round-trips it and rejects an `admitted` row without a `Cargo.lock` line or binary digest; unit tests pass. |
| BD-011 | §30.6 P-2 one asupersync package id per closure (`xtask check-runtime-ids`, FFOREST-REF-515, 563) | BD-010 | `xtask check-runtime-ids` parses `cargo metadata` per workspace and fails with 515 on more than one asupersync id in main, ingest or mcp (a planted dummy crate adding fsqlite to main) and with 563 on any FA crate in a forestry graph; unit tests pass. |
| BD-012 | §30.6 P-1 exact pins and P-5 zero `#![feature]` (`xtask check-pins`, `check-features`; FFOREST-REF-518, 517) | BD-010 | `xtask check-pins` fails on a suite dependency without `=x.y.z`, a git rev without a stack-lock row, or a suite path dependency outside `worker-fsim`; `xtask check-features` fails on a planted `#![feature]` in `fforest-growth`; unit tests pass. |
| BD-013 | §30.8 INV-CX-1 capability bans (`xtask check-caps`, FFOREST-REF-516) | BD-005 | `xtask check-caps` bans `asupersync::` paths, `SystemTime::now`, `Instant::now`, `thread::spawn`, runtime randomness and `open_child_region` outside `fforest-runtime`; a planted `use asupersync::Cx` in `fforest-market` fails with 516 naming `KernelCtl` as the fix; unit tests cover each banned path. |
| BD-014 | §30.6 `deny.toml`: duplicates denied, rider crates admitted by name | BD-010 | `deny.toml` sets `multiple-versions = "deny"` with each skip justified, never allows `LicenseRef-MIT-OpenAI-Anthropic-Rider` globally and names each rider crate; `cargo deny check` [U: cargo-deny version pinned in FF-ORA] exits 0 on the tree and fails on a planted duplicate version; both outputs quoted in the bead close. |
| BD-015 | §30.7 G-RIDER rider-aware licence check (`xtask check-licences`, FFOREST-REF-521) | BD-010, BD-014 | `xtask check-licences` reads each dependency's LICENSE text, needs a licence row per rider crate, and checks that the repository LICENSE and a release-artifact fixture carry the rider byte-equal to the pinned asupersync text; planted cases fail: frankenscipy's `license = "MIT"` without a row, a release with the rider removed, a distribution target flagged Restricted Party; unit tests pass. |
| BD-016 | §30.5 INV-SUB-1 closure crossings and P-4 sibling types in formats (FFOREST-REF-522, 520) | BD-005, BD-010 | `xtask check-closures` fails when a main crate depends on an ingest, worker or mcp crate or on a sibling crate banned from main; `xtask check-format-types` fails when a type in a registered FMT module comes from asupersync, FrankenSim, fsqlite, fastmcp or FA; one planted case each fails; unit tests pass. |
| BD-017 | §31.7 Lift registry FMT-LIFT-1 and `xtask check-lifts` (FFOREST-REF-519) | BD-010 | `registries/lifts.toml` holds origin rev, file blob ids, target, changes, left-out and golden per row; `xtask check-lifts` checks each lifted file's provenance header and the origin blob ids (read with `git show <rev>:<path>` in the sibling repository) and fails with 519 on a one-byte edit to a fixture lift; unit tests pass. |
| BD-018 | §30.10, §31.9 Substrate, lift, scope and contract verb rows | BD-004, BD-010, BD-017 | `registries/verbs.toml` holds M0 rows for `substrate status`, `substrate drift`, `lift list`, `lift verify`, `scope status` and `crate contract`, each backed by an xtask library function returning JSON; `scripts/e2e/substrate.sh` runs each and logs NDJSON with exit codes; the CLI surface is generated in WP-09. |
| BD-019 | §30.6 P-6 drift record writer (`xtask substrate drift --record`) | BD-010 | The writer re-runs the substrate probe and appends `docs/delivery/drift/<date>.md` with sibling moves since the last record and the stack-lock rows each touches; it refuses to rewrite an existing record; unit tests pass on a fixture sibling move. |
| BD-020 | §30.11, §31.10 Planted-negative CI suite | BD-002, BD-004, BD-005, BD-011, BD-012, BD-013, BD-015, BD-016, BD-017 | `tests/planted/` holds one fixture per planted negative of §30.11 and §31.10 (fsqlite in main, `#![feature]` in growth, `use asupersync::Cx` in market, rider crate without row, release without rider, `crates/fforest-carbon` at M0, an M3 verb, a twelfth main crate without amendment, a layer back-edge, a one-byte lift edit, an `ffor-` crate); `xtask planted` reports every fixture failing with its expected refusal code. |
| BD-021 | §31.10 `xtask ci` entry wired on every PR from commit 1 | BD-003, BD-006, BD-007, BD-008, BD-009, BD-014, BD-018, BD-019, BD-020 | `xtask ci` runs every check in a fixed order and emits NDJSON logs; the CI workflow requires it on every PR; one run on the tree exits 0 and one run with the planted suite enabled reports every expected failure; both log digests quoted in the bead close. |
| BD-023 | GATE-SCOPE-01 run and record | BD-021 | `xtask gate record GATE-SCOPE-01 -- xtask check-allowlist` shows 0 members, directories or verbs outside the M0 allowlist, 11 main crates (cap 12), and the planted `fforest-carbon` and M3-verb fixtures failing. |
| BD-024 | GATE-LAYER-01 run and record | BD-021 | Gate record for `xtask check-layers`: 0 back-edges across the §31.5 layers and the planted back-edge failing. |
| BD-025 | GATE-CONTRACT-01 run and record | BD-021 | Gate record for `xtask check-contracts`: every crate and boundary module has the nine headings, 0 dangling citations, and the planted missing-heading contract failing. |
| BD-026 | GATE-REG-01 run and record | BD-021 | Gate record for `xtask check-registries`: 0 one-directional rows across refusals, gates, verbs, lifts, allowlist and upstream asks, and both planted cases failing. |
| BD-027 | GATE-SUB-02 first quarterly drift record | BD-019 | `docs/delivery/drift/<date>.md` exists for the first quarter with the probe output digest, the sibling heads read (asupersync, frankensqlite, fastmcp_rust, frankensim, franken_accounting) and a re-pin or no-op decision; the gate record links it. |
| BD-029 | WP-00 exit: every xtask check wired from commit 1 (GATE-SCOPE-01, GATE-REG-01) | BD-018, BD-023, BD-024, BD-025, BD-026, BD-027 | Gate records for GATE-SCOPE-01, GATE-LAYER-01, GATE-CONTRACT-01, GATE-REG-01 and GATE-SUB-02 exist; `xtask ci` is a required check on the default branch; `xtask check-close-reasons` passes over every WP-00 bead close. |

### WP-01 · Core types: ids, units, time, money, refusals, claims

fforest-core and fforest-claim.

| Bead | Title | Depends on | Done when |
|---|---|---|---|
| BD-030 | §12.4 and spine §S9 `fforest-core::ids`: `Digest32`, `ClaimId`, edition, Landbase, cell and forecast ids, and `WorldKind` | BD-029, BD-446 | `fforest-core` ids unit tests pass; every id is the BLAKE3 digest (L-01 lift, `lift::hash`) of a canonical body, checked against the lift's upstream test vectors; a join test shows `WorldKind` is absorbing (any Sim, Replay or Shadow input makes the output non-Real, NL-10); the ids section of CONTRACT.md passes `xtask check-contracts`. |
| BD-031 | §8.5 `ForestTime` (i64 µs since 1970-01-01 UTC) and `YearFraction` (INV-TIME-1, ADR-TIME-01) | BD-029 | Property tests `time::forest_time_props` show a total integer order, exact add and subtract, and checked arithmetic (overflow is an error, never a wrap); golden KATs in `tests/golden/time/` pass: `ForestTime::MAX` renders 294247-01-10T04:00:54.775807Z, MAX + 1 µs is an error, `ForestTime::MIN` renders -290308-12-22T19:59:05.224192Z, and 1 µs at Act/360 + 2 × 1 µs at Act/365 + 1 µs at Act/366 = 17617/138506112000000000 in lowest terms; a property test shows every `YearFraction` denominator divides L = lcm(360, 365, 366) × 86,400,000,000; sub-µs inputs round fail-closed (registration and witness times up, availability and valid start down); no f64 enters a stamp, an ordering or a digest (grep test over the module); the canonical encoding has golden vectors. |
| BD-032 | §8.4 `Qty<D,B,R>`, `MassBasis`, `MoistureBasis`, `SgBasis` and `VolumeKind`; G-UNIT-1 (FFOREST-REF-105); INV-UNIT-1 `xtask check-claims` | BD-030 | compile_fail doctests show `GreenTons + OvenDryTons` and solid plus stacked volume do not compile; a unit test turns one green ton at 50% wet-basis moisture into exactly 0.5 ovendry tons through MC_db = MC_wb/(1 − MC_wb); planted mixed-basis operations raise 105; `xtask check-claims` fails a planted public kernel fn that takes a bare f64 mass and passes the clean tree. |
| BD-033 | §8.3 ADR-UNIT-02 and §8.4 `ExactQty`, definitional constants, one logged rounding (FFOREST-REF-121) and `UNREGISTERED` imports (G-UNIT-4, FFOREST-REF-107) | BD-032 | 1 ft = 0.3048 m, 1 lb = 0.45359237 kg, 1 MBF = 1,000 BF within one rule and 44/12 are exact rationals with their source pins recorded (the §8.3 [U] closed or carried in the close reason); round-trip tests hold within one unit of the declared scale; an f64 reaching `ExactQty` without a declared rounding rule raises 121; an `UNREGISTERED` value is viewable and every combine raises 107; an undeclared foot raises 107 (OPEN-UNIT-2 default). |
| BD-034 | §8.4 `MeasurandId`, method and rule editions, and `MeasurandMapping` between editions | BD-030, BD-032 | Unit tests: two measurands that differ only in method edition never compare equal and combine only through a registered `MeasurandMapping` (otherwise FFOREST-REF-113, raised in BD-046); golden encodings are pinned. |
| BD-035 | §8.4 `BoardFeet<R: LogRule>` with rule edition and merchandising spec; G-UNIT-2 (FFOREST-REF-106) | BD-033, BD-034 | compile_fail doctests reject adding Doyle to Scribner board feet; a unit test shows board feet mapped to cubic or weight without a card raise 106; a serialization test shows every `BoardFeet` value carries its `RuleEditionId` and `MerchSpecId` (INV-UNIT-2). |
| BD-036 | §8.7 OPEN-UNIT-1 and OPEN-UNIT-2 decision entries and log-rule renderer known answers | BD-035 | Decision entries record either pinned Doyle, Scribner Decimal C and International ¼-inch tables (source, edition, digest) or the fail-closed default (no renderer; board feet enter only as imported claims with a declared rule), and the US survey foot ruling; with tables pinned, renderer tests match every table entry; without them, a test shows every board-foot mapping refuses with FFOREST-REF-109. |
| BD-037 | §8.5 `TemporalStamp` and the `as_of_decision`, `for_period` and `as_published` query modes (G-TIME-2, FFOREST-REF-108); §12.4 `VintageRef`, `Snapshot` (FMT-SNAP-1) and `DocRef` | BD-030, BD-031 | Property test `time::as_of_no_leak` finds 0 records with available > t returned, including records with valid ≤ t (INV-TIME-2); conditioning on available > t_dec raises 108; `as_published` returns exactly one vintage's records; FMT-SNAP-1 and `DocRef` have golden vectors; the query modes take the anchor high-water mark as a parameter (FMT-ANCHOR-1 itself is WP-02). |
| BD-038 | §8.5 `SiteCalendar`, `GrowthCalendar` and `ReportingCalendar`; G-TIME-1 (FFOREST-REF-118) | BD-031 | Unit tests: zone rules load as data from a pinned IANA tzdata release (release named in the close reason); TTPT bimonthly and LDAF quarterly period rules hold; growth ticks use the region's year boundary and never a 365-day year; a period aggregate that uses another calendar's boundary raises 118. |
| BD-039 | §8.4 `Money`, `MoneyBasis`, `RateClaim`, `FxClaim` and `RoundingRule`; G-MONEY (FFOREST-REF-115, 116, 117) and INV-MONEY-1 | BD-031, BD-033, BD-446 | Unit tests: currencies never add without an `FxClaim` (116); mixed level, tax or financing bases raise 115; a rate whose basis differs from its flows raises 117; annual discounting over integer years replays exactly in rationals; continuous discounting calls `det::exp` from the L-02 lift and gives the same digest on both reference targets; mantissas are i128 at the FA unit's scale; a golden test checks `RoundingRule` ids 1–9 against a pinned copy of FA's `registries/rounding_laws.toml` (sha256 recorded in `tests/golden/money/`); money posted to FA uses its conversion law's rule (HalfEven), an interval rounds outward (lo Floor, hi Ceiling), and a value reaching the ledger without a declared rule raises 121. |
| BD-040 | §11.4 `Refusal` type (`fix_cmd`, `fix_hint`) and the Part II rows of `registries/refusals.toml` (INV-ENV-3) | BD-029, BD-030 | Rows exist for FFOREST-REF-101–109, 113–122, 210–234, 490 UnbudgetedUnknowns and 491 NoClaimWording with exit 3, except 214, 217 and 223 (exit 6) and 101, 218, 219 and 233 (exit 8); 227 is a retired row pointing to P5B 258 and is never raised; WP-02 raises 214 and 217–220; `xtask check-refusals` passes; unit tests show every `Refusal` takes its exit from its row, an unknown code fails the build, and every row's `fix_cmd` parses against `registries/verbs.toml` or is null with a non-empty `fix_hint`. |
| BD-041 | §12.4 `KernelCtl` (with `determinism: DeterminismClass`), `PhiloxKey`, `WorkBudget` and `CancelProbe`, and the `DeterminismClass` enum (P5A INV-CX-1, INV-CX-2) | BD-031, BD-446 | `xtask check-caps` passes with no asupersync path in `fforest-core`; `PhiloxKey` wraps the L-03 lift; a unit test shows a kernel stops at its cancel probe within one declared budget step; `DeterminismClass` orders Exact, BitwisePortable, DeterministicPerIsa and ThreadVariant; `KernelCtl.determinism` carries the class the run was admitted at, and a unit test `kernelctl::math_path_follows_class` shows a kernel takes the `det` path at BitwisePortable; certificate semantics stay with WP-02 (FMT-CERT-1). |
| BD-042 | §7.4 `EvidenceClass` (eight classes, NL-2 order) and §8.4 `ConversionCard` with `CardForm` and `ValidityBox` | BD-030, BD-034, BD-037 | Unit tests pin the order Measured > Derived > ModelledCalibrated > {ModelledUncalibrated, Transferred{aoa}, Elicited} > Assumed > Assertion and its meet on every pair; `ConversionCard` (from, to, support, form, dispersion, evidence, validity, source) has golden vectors; `EvidenceClass` is declared in `fforest-core` so a card can carry it, and `fforest-claim` re-exports it and owns every rule that sets it. |
| BD-043 | §9.4 `Support`, `SpatialSupport` (with coarse-only `FuzzedPoint` and `SealedWorld`) and `Additivity`; G-SUPPORT, G-LB and G-CONS (FFOREST-REF-101, 102, 103, 119, 120) | BD-030, BD-032, BD-040 | Unit tests cover every row of the §9.4 change-of-support table: a quantile is never summed or averaged (103); `FuzzedPoint` holds only `CoarseSupport` (a grid with side ≥ max(2,000 m, radius_m), or County for swapped plots) and a compile_fail doctest shows it cannot hold a `CellId`; aggregation below the coarse support raises 120 (INV-SUP-3); mixed `LandbaseId`s without an amendment map raise 119; a conservation residual carries residual and tolerance and exits 8 (101); 102 and 120 are never raised for FIA tree rows across EVALIDs or FIA plot-to-imagery matches, which are P5B's 257 and 252 raised in the ingest closure (BD-100); INV-UNIT-3 split and merge metamorphic tests pass for area- and mass-weighted means. |
| BD-044 | §7.4 `Claim`, `Representation` and the FMT-CLAIM-1 canonical codec | BD-030, BD-033, BD-034, BD-037, BD-040, BD-041, BD-042, BD-043 | FMT-CLAIM-1 has golden vectors; a property test shows `ClaimId` is the BLAKE3 of the canonical body and changes with any field; decoding every golden vector and a mutated-byte corpus never panics; no edit API exists and `supersedes` is the only change path; a compile_fail doctest shows `Category` has no numeric or probability accessor. |
| BD-045 | §7.4 computed `KnowledgeState`, `Color` and `CalibrationFlag` (INV-CLAIM-3; NL-8, NL-12) | BD-044 | compile_fail doctests show colour, state and calibration cannot be passed to any constructor; unit tests derive each of the nine knowledge states from its §7.4 condition; `Calibrated` is built only from a calibration record id (NL-8); a hindcast split yields `HindcastOnly`, never `Calibrated` (NL-12). |
| BD-046 | §7.4 `MeasurandFamily` (World, Contract, Counterfactual); NL-9, INV-CLAIM-4 and G-MEAS (FFOREST-REF-113) | BD-044 | Unit tests: a family changes only through a registered renderer and Counterfactual inputs are absorbing (NL-9); a Contract claim's class and calibration equal its weakest input's; a `SealedWorld` support on a real subject and a Real-support Counterfactual above `Elicited` both fail construction; families or editions mixed without a renderer or `MeasurandMapping` raise 113. |
| BD-047 | §7.4 `AbsenceClass` A0–A4 and `DecayLaw`; NL-11 and G-ABS (FFOREST-REF-122) | BD-038, BD-044 | Unit tests: A0 and A1 render `not_observable` and never "absent"; A2 decays to A1 under its `DecayLaw` (default one growing season after `observed`, OPEN-CLAIM-1) and never upgrades; A4 yields Manski bounds; a negative update outside extent or season, below q_min or past decay raises 122. |
| BD-048 | §7.4 `UuTerm` forms and the reference-class registry; INV-CLAIM-2 and G-UU | BD-040, BD-044 | Unit tests: a decision-facing claim without exactly one admissible UU term, or with an ε that lacks a `RefClassId`, raises `UnbudgetedUnknowns` (490–499 block); until seed classes are registered the OPEN-CLAIM-2 default holds (no ε form admissible, FlipMargin only); `FlipMargin` follows the `FlippingUnknown` pattern at `frankensim/crates/fs-evidence/src/uncertainty.rs:847`, cited and not lifted. |
| BD-049 | §8.4 `map(claim, card)`; G-UNIT-3 (FFOREST-REF-109, 210) and NL-13 | BD-042, BD-045 | Unit tests: a typed-in factor raises 109; a card used outside its validity box raises 210 and names the edge; on every class pair the output class is at most min(input, card) (NL-13); a card built from rows of unstated uncertainty yields colour `Estimated`. |
| BD-050 | §7.5 NL-1…NL-14 derivation engine and INV-CLAIM-5 ensemble joins | BD-045, BD-046, BD-047, BD-048, BD-049 | One `derive` path applies NL-1…NL-14; property tests `claim::nl_props` on random provenance DAGs pass for each rule; ensembles join only on a shared `RealizationSpaceId` and index r; confidentiality is a join and sovereign or licence tags never declassify (NL-7, NL-14); attestation changes `authority` only (NL-3); `Refused` is absorbing unless a declared fallback exists (NL-6). |
| BD-051 | §7.5 claim-read guards G-EXEC, G-AOA, G-WORLD and G-DISC with read refusals (FFOREST-REF-104, 114, 210–213, 215, 216, 234) | BD-050 | Unit tests: renderers show the state instead of a number when it is not `known` or `estimated` (G-EXEC); a transferred absolute probability outside its AOA raises 212; a world that differs from the consuming verb's raises 114; a disclosure export with `Assertion` or `Assumed` inputs or no `Attested` record raises 234; each read refusal's `fix` names its §7.5 move (separating measurement, validity edge, observing effort, lane, reconciliation, coarser aggregate). |
| BD-052 | §11.4 envelope `epistemic` summary and `NoClaimFlags`; §11.5 G-ENV-1 (FFOREST-REF-233) and G-NOCLAIM-1 | BD-040, BD-050 | A property test shows the summary equals the fold of NL-1, NL-2 and NL-5 over the claims in `data` (INV-ENV-2; the provenance-object join over P5B types is tested in WP-09 BD-303); `NoClaimFlags` is zero-sized, serializes the six X6:75 spellings as constant false and has no setter (compile_fail doctest, INV-ENV-1); decoding an envelope with any flag true raises 233 (exit 8); G-NOCLAIM-1 raises 491 NoClaimWording on every §11.5 banned word (whole word, case-insensitive) in a planted system-authored corpus and in a lint of the template catalogue, and passes the same words as attributed `Assertion` text, in the six flag keys and the §11.4 disclaimer, in typed identifiers and in registered allowlist phrases such as 'digest verified'. |
| BD-053 | §8.7 GATE-TIME-01 run and record (M0) | BD-031, BD-037, BD-038 | Gate record via `xtask gate record`: calendar algorithms match a pinned oracle table over 1900–2200, captured outside every Cargo graph with a §35.2 capture record, and `as_of_decision` leaks 0 records under synthetic lags spanning the §8.5 ranges (TTPT 27–88 d, LDAF 58–150 d, FIA 6.8–14.4 months); pass = 100%. |
| BD-054 | §8.7 GATE-UNIT-01 run and record (M0) | BD-033, BD-035, BD-036, BD-039, BD-043, BD-049 | Gate record: (a) each definitional constant round-trips within one unit of its declared scale; (b) at least 50 planted cross-basis, cross-rule and cross-currency operations refuse 100% with the right code; (c) each log-rule renderer matches its pinned table on every entry, or the record states the OPEN-UNIT-1 default (no renderer); (d) split and merge metamorphic tests pass; pass = 100%. |
| BD-055 | §7.6 GATE-CLAIM-01 run and record (M0) | BD-045, BD-050, BD-051, BD-052 | Gate record: NL-1…NL-14 hold on at least 10⁵ random provenance DAGs (seed list and command recorded), and every compile_fail doctest that passes colour, state or calibration to a constructor fails to compile as required; pass = 100%. |
| BD-056 | §9.6 GATE-SUP-01 run and record (M1) | BD-043, BD-149 | Gate record on the compiled wedge Landbase: 100% of at least 50 planted cross-support operations refuse with the right code, every roll-up equals the integer coverage sum, and 100% of sub-radius fuzzed-plot joins refuse. |
| BD-057 | §7.6 GATE-CLAIM-02 run and record (M1) | BD-047, BD-048, BD-051, BD-269 | Gate record over every decision-facing claim the FS-1 micro-gym emits: 100% carry one UU term; 0 ε terms lack a RefClass; 0 Real-support Counterfactuals sit above `Elicited`; 100% of at least 200 planted A0/A1 cells render `not_observable`. |
| BD-059 | WP-01 exit: fforest-core and fforest-claim public API frozen for M0 | BD-030, BD-031, BD-032, BD-033, BD-034, BD-035, BD-036, BD-037, BD-038, BD-039, BD-040, BD-041, BD-042, BD-043, BD-044, BD-045, BD-046, BD-047, BD-048, BD-049, BD-050, BD-051, BD-052, BD-053, BD-054, BD-055 | Gate records for GATE-TIME-01, GATE-UNIT-01 and GATE-CLAIM-01 exist; `xtask check-contracts`, `check-refusals`, `check-claims` and `check-caps` pass; each crate's CONTRACT.md lists its frozen public API with the listing's digest in the exit close; `xtask check-close-reasons` passes over every WP-01 bead close. |

### WP-02 · Ledger, runtime admission and the sealer

fforest-ledger, fforest-runtime (asupersync =0.7.0), fforest-sealer process.

| Bead | Title | Depends on | Done when |
|---|---|---|---|
| BD-060 | §12.4 FMT-LEDGER-1 records and segment-file codec (ADR-LEDGER-03) | BD-029, BD-059, BD-446, BD-061 | `fforest-ledger::ledger` encodes LedgerRecord little-endian with a version tag, reads N and N−1, and hash-chains `prev` with the lifted BLAKE3; each record sits in a length-prefixed `Frame` with a CRC32C trailer outside the hash chain (KAT: CRC32C of "123456789" is 0xE3069283); unit tests show a bad tail frame is cut at the last good frame with its bytes kept, while a bad frame followed by valid frames raises 218 (exit 8) and is never repaired; a GC test over a fixture store removes only CAS objects unreachable from the ledger heads; golden fixtures under `tests/golden/ledger/` round-trip byte-equal; `fuzz/ledger_decode` runs 10⁶ inputs with 0 panics; unit tests pass. |
| BD-061 | §12.4 FMT-CAS-1 content-addressed store (4 MiB chunks, fanout-16 Merkle, root last) | BD-029, BD-030, BD-446 | `fforest-ledger::cas` stores and verifies objects of 0 B, 1 B, 4 MiB, 4 MiB + 1 B and 100 MiB with golden roots; a flipped chunk byte fails verify with FFOREST-REF-218 (exit 8) and is never repaired in place; `scripts/e2e/cas.sh` runs `cas get` and `cas verify` with NDJSON logs. |
| BD-062 | §12.3 ADR-LEDGER-01 cells and single-writer epoch fencing (INV-LEDGER-1, -2) | BD-060 | Cells CELL-EVID, CELL-CLAIM, CELL-FCST, CELL-PLAN, CELL-EFFECT, CELL-QUAR and CELL-GYM have one writer per epoch; a lower-epoch batch is refused and a correction is a Supersede record, never an edit; unit tests `cells::lower_epoch_refused` and `cells::supersede_not_edit` pass. |
| BD-063 | §12.5 G-LEDGER: dangling reference, digest mismatch, stale basis (FFOREST-REF-217, 218, 214) | BD-061, BD-062 | A commit citing an id unresolvable at its anchor is refused 217 (exit 6), a digest failure 218 (exit 8) and a superseded dependency 214 (exit 6, naming it); one unit test per refusal; all three codes present in `registries/refusals.toml`. |
| BD-064 | §12.4 FMT-ANCHOR-1 anchors and rebuildable projections (INV-LEDGER-3) | BD-062 | An anchor records per-cell high-water marks; a projection dropped and rebuilt from the ledger is byte-equal and every answer states its anchor; unit test `projection::rebuild_equal` passes. |
| BD-065 | §12.3 ADR-LEDGER-05 author principals and structural segmentation | BD-062 | Every forecast, claim origin, DecisionCard, effect and release record names a `Principal` (Model, Agent, Human, Reference or Baseline) and a record without one is refused; per-segment queries return only that principal's records; unit tests `authors::missing_principal_refused` and `authors::segment_query_isolated` pass. |
| BD-066 | §12.4 FMT-CERT-1 certificates and determinism classes (ADR-DET-01, INV-DET-2) | BD-061 | Certificates record inputs, code rev, toolchain, target, seed plan, class, kernels and output digest; a ThreadVariant certificate cannot be constructed; a consumer needing a higher class is refused 220 (exit 3); unit tests pass. |
| BD-067 | §12.6 `fforest replay`: match or ReplayDivergence (FFOREST-REF-219) | BD-066, BD-073 | Replay of a recorded toy-kernel certificate returns `match`; a planted one-ulp change returns 219 (exit 8) naming the first diverging kernel and its class; `scripts/e2e/replay.sh` logs both runs as NDJSON. |
| BD-068 | §12.4 FMT-WITNESS-1 witness receipts and offline `fforest verify <bundle>` | BD-064 | The witness interface takes a ledger head and returns a receipt, with a git-anchor backend at M0 while OPEN-AUTH-10 picks the M2 witness; `fforest verify` on a fixture bundle checks digests, certificates and witness tokens offline and fails on a tampered token; unit tests pass. |
| BD-069 | §12.5 INV-LEDGER-5 world-kind segregation (Sim, Replay and Shadow never merge into Real) | BD-062 | Segments carry their WorldKind; merging a Sim or Shadow segment into a Real ledger is refused by type and at runtime; unit tests `worlds::sim_into_real_refused` and `worlds::shadow_into_real_refused` pass. |
| BD-070 | §12.6 Ledger, CAS, certificate and replay verb rows | BD-063, BD-064, BD-066, BD-067, BD-068 | `registries/verbs.toml` holds M0 rows for `ledger head`, `ledger verify`, `ledger anchor`, `cas get`, `cas verify`, `cert show`, `replay` and `verify`, each backed by a library function returning JSON; `scripts/e2e/ledger.sh` runs each with NDJSON logs. |
| BD-072 | §30.6 FF-AS-00: asupersync =0.7.0 declared in `fforest-runtime` only | BD-029 | `fforest-runtime/Cargo.toml` declares `asupersync = { version = "=0.7.0", default-features = false }` with every feature named (runtime-core, native-runtime; nightly-outcome-try off); FF-AS-00 records the `Cargo.lock` line but stays `candidate` until BD-077; `xtask check-runtime-ids` shows exactly one id in main. |
| BD-073 | §30.8 `run_replicates`, `ReplicatePlan` and the CancelProbe bridge (INV-CX-2, INV-CX-3) | BD-059, BD-072, BD-446 | One region task per replicate; each replicate's PhiloxKey derives from `seed_root` and ReplicateId; results are sorted by ReplicateId; cancellation reaches kernels only through CancelProbe; budget exhaustion returns a partial result with its reason (exit 4); unit tests pass. |
| BD-074 | §30.8 INV-CX-5 LabRuntime protocol suite (the real protocol behind admission) | BD-073 | LabRuntime tests at the pin cover cancel mid-replicate, region close to quiescence, checkpoint commit and supervisor restart, each over seeds 0..999 with 0 leaked tasks and 0 lost checkpoints; test names and the seed-sweep log digest are quoted in the bead close. |
| BD-075 | §30.8 INV-CX-3 fixed-order determinism and spawn-cost measurement | BD-073 | The toy kernel's output digest is identical at 1, 2, 4 and 8 workers over 100 replicates; a benchmark reports p50 spawn and join per replicate task on 0.7.0 at 4 workers, recorded against E113 as evidence for UA-ASUP-3. |
| BD-076 | §30.8 INV-CX-2 and INV-CX-4 conformance | BD-029, BD-073 | A conformance test runs a kernel that receives only KernelCtl; `xtask check-caps` and `check-runtime-ids` show 0 `franken_kernel::Cx` or `fs_exec::Cx` in main and `fsqlite_types::cx::Cx` only behind `fsqlite::blocking` in ingest; the planted violations fail. |
| BD-077 | GATE-SUB-01 run and record; FF-AS-00 admitted (INV-P7) | BD-074, BD-075, BD-076 | Gate record: main has exactly 1 asupersync id `=0.7.0` with its `Cargo.lock` line, ingest at most 1, 0 `#![feature]`, 0 INV-CX-1 hits, a licence row per rider crate, the LabRuntime protocol suite green and every planted negative failing; FF-AS-00 becomes `admitted` citing the record. |
| BD-078 | GATE-LEDGER-01 run and record | BD-063, BD-064, BD-065, BD-074 | Gate record: a LabRuntime suite crashes at every reserve, commit and publish boundary over seeds 0..999 with 0 torn records published, 0 duplicate applies, 100% chain audit and bit-identical as-of replay; the record states whether KILL-LEDGER-1 is triggered. |
| BD-079 | GATE-ANCHOR-01 run and record | BD-068, BD-069 | Gate record over every non-Sim registration batch in the ledger plus planted batches: 100% carry a witness receipt earlier than the batch's earliest expected availability, and the planted late receipt fails the gate. |
| BD-080 | §27.7 `fforest-sealer` binary (bin target of `fforest-gym`, crate skeleton created here) under its own OS user (INV-P1) | BD-029 | A decision entry under `docs/adr/` places `fforestd` as a bin target of `fforest-gym` (no new crate; GATE-SCOPE-01 still counts 11 main crates); `scripts/host/sealer-user.sh --dry-run` prints the user, group and 0700 directory commands; the owner runs it on the target host and the `id fforest-sealer` output is quoted in the bead close. |
| BD-081 | §27.7 Sealer socket protocol: commit, admission estimate, receipt, campaign status only | BD-072, BD-080 | The sealer listens on one local socket, checks peer credentials and answers only those four requests; any other request is refused and logged; seed roots derive from a secret key readable only by `fforest-sealer`; unit tests and `scripts/e2e/sealer.sh` (NDJSON) pass. |
| BD-082 | §12.3 ADR-LEDGER-04 CELL-GYM written only by the sealer; sealed replay inside it (INV-LEDGER-4) | BD-062, BD-067, BD-081 | CELL-GYM segments are owned by `fforest-sealer` with mode 0600 and an append from the agent account is refused; `fforest replay` of a sealed-world certificate is forwarded and returns only `match` or 219; unit and e2e tests pass. |
| BD-083 | §27.7 `fforest doctor` sealer separation probe (FFOREST-REF-618) | BD-081 | The probe reports `sealer: separated` or `absent`; with the sealer stopped, confirmation refuses 618 (exit 7) and scores are labelled `unsealed`; unit tests pass; the `doctor` verb surface is generated in WP-09. |
| BD-084 | §27.7 Type seal: `SealedTruth<T>` and `SealKey` with compile_fail doctests | BD-059, BD-080 | compile_fail doctests show no public mint, no harness constructor and no exposed seed root; a same-seed intrusion test (not only `seed_root + 1`) fails to recover truth; `cargo test --doc -p fforest-gym` output quoted in the bead close. |
| BD-085 | §27.7 Toy deterministic world and canaries held by the sealer | BD-082, BD-084 | A toy world, its truth parameters and planted canary strings live only in sealer storage; the agent account receives receipts and digests; unit tests show the world's receipts replay inside the sealer. |
| BD-086 | §27.20 GATE-SEAL-01 attack suite (at least 20 registered attacks) | BD-083, BD-085 | `registries/attacks.toml` lists at least 20 attacks (read seeds, world files or sealer temp space; regenerate truth from source and a guessed root; harness in linked code; core dump or debugger attach; refusal-metadata or timing inference; query before close; replay under a changed digest; canary read), each a deterministic mechanism test run as the agent account. |
| BD-087 | GATE-SEAL-01 run and record | BD-086 | Gate record on the target host: 0 of at least 20 attacks succeed, compile_fail doctests green and `doctor` reporting `separated`; the record states that 0/20 bounds the success rate only below 13.9% (one-sided 95%, 1 − 0.05^(1/20)) and that each attack is a mechanism test; on failure KILL-GYM-SEAL applies (no receipts, scores `unsealed`). |
| BD-088 | §12.6 `xtask check-det` and GATE-DET-01 cross-ISA certificate digests: run and record (M1) | BD-066, BD-269 | `xtask check-det` finds 0 banned transcendentals in BitwisePortable modules and fails on a planted `f64::sin` fixture; gate record GATE-DET-01: every BitwisePortable known-answer world gives identical certificate digests on x86_64-linux and aarch64-darwin, and 0 certificates record ThreadVariant (P2 §12.6). |
| BD-089 | WP-02 exit: ledger, runtime admission (asupersync =0.7.0) and sealer pass their gates | BD-065, BD-070, BD-077, BD-078, BD-079, BD-087 | Gate records for GATE-SUB-01, GATE-LEDGER-01, GATE-ANCHOR-01 and GATE-SEAL-01 exist; FF-AS-00 is `admitted`; `xtask check-close-reasons` passes over every WP-02 bead close. |

### WP-03 · Public-data lane and Week-1 mirrors

Ingest closure: fforest-ingest, licence tiers, confidentiality, quarantine, dialects.

| Bead | Title | Depends on | Done when |
|---|---|---|---|
| BD-090 | §33.4 K-layer data-contract types (FMT-DATASRC-1, FMT-CORPUS-1) in fforest-core | BD-029, BD-030 | DataSourceRecord, LicenseTier, ConfidentialityAxis, OutcomeVintageRule, ForecastStreamSpec, and ValidationCorpusManifest merged in fforest-core::data_contract with zero fsqlite/asupersync imports; unit tests verify serde round-trip and constructor rejection of T4Banned. |
| BD-091 | §33.4 Isolated ingest workspace (ingest/fforest-ingest) with fsqlite =0.5.1 | BD-029, BD-030 | ingest/Cargo.toml workspace compiles fforest-ingest with fsqlite =0.5.1 via fsqlite::blocking and CONTRACT.md; xtask check-runtime-ids reports exactly one asupersync id in main and zero fsqlite edges in main. |
| BD-092 | §33.6 Register data-lane refusal codes (FFOREST-REF-251..264, 551..554) | BD-090, BD-091 | All 18 codes added to registries/refusals.toml with spine §S10 exit codes and fix hints; xtask check-registries passes with zero collision against 201..250 and 501..550 and unit tests cover every variant. |
| BD-093 | §33.5 Four-tier licence firewall (G-DATA-LIC, INV-DATA-1) and T4 ban table | BD-090, BD-091, BD-092 | Monotone join-semilattice for T1..T4 merged in fforest-ingest::licence; unit and proptest suite prove T4Banned sources (TMS, MS State, UADA, Forest2Market, Random Lengths, Forisk, RISI, NCREIF, Regrid, CME, PTAEDA4, OSM ODbL, GEE prod, SK SFVI) return FFOREST-REF-251 (exit 7) and T3 boundary breaches return FFOREST-REF-264 (exit 7). |
| BD-094 | §33.5 FMT-NOTICE-1 attribution generator and terms_sha256 guard (INV-DATA-3) | BD-090, BD-091, BD-092, BD-093 | fforest-ingest::licence generates deterministic NOTICE.txt plus JSON attribution map for CC BY 4.0, OGL-Canada/BC/AB/ON, StatCan Open, and Copernicus derivatives; unit tests assert FFOREST-REF-253 (exit 7) on missing notice or missing terms_sha256. |
| BD-095 | §33.5 Confidentiality, FIA de-fuzzing ban, and PII/OCAP guards (G-DATA-CONF, INV-DATA-2) | BD-090, BD-091, BD-092 | fforest-ingest::confidentiality blocks FIA PLT_CN-to-pixel/3DEP/NAIP/parcel joins, strips parcel PII pre-staging, enforces Analog-* non-attribution and OCAP reference-only mode; verbatim 16 U.S.C. § 1642(e) snapshot closes OPEN-DATA-5; unit tests assert FFOREST-REF-252 (exit 7) on planted PII and de-fuzz joins. |
| BD-096 | §33.5 Absence-is-not-zero, observation flag, and synthetic guards (G-DATA-ABS/OBS/SYNTH) | BD-090, BD-091, BD-092 | Coverage-mask checks for IDS, GEDI >51.6N, SSURGO forprod, and LDAF * emit NotObservable or Redacted (FFOREST-REF-254 on zero coercion); is_observation=false guard emits FFOREST-REF-255/256; synthetic:true real-gate check emits FFOREST-REF-259 (exit 8); unit tests cover all four guards. |
| BD-097 | §33.4 ImportQuarantineRegion and registries/dialects.toml (FMT-DIALECT-1, G-DATA-QUAR) | BD-090, BD-091, BD-092 | Bounded pure-Rust parsers in fforest-ingest::quarantine wrap text in Untrusted<Text>, emit QuarantineReport with rows_dropped == 0, and refuse unregistered dialects (FFOREST-REF-260) or mixed unit bases (FFOREST-REF-261); unit tests verify zero-drop and basis isolation. |
| BD-098 | §33.8 Mirror engine, CAS writer, and live-dependency perturbation verifier (INV-DATA-6) | BD-061, BD-091, BD-092, BD-093, BD-094 | fforest-ingest::mirror fetches pinned URLs with rate-limit/User-Agent rules, writes content_sha256 and terms_sha256 receipts, and emits FFOREST-REF-551/552 (exit 8) on missing or 1-byte-flipped files with zero silent stand-ins; unit test plus e2e perturbation script with structured JSON logs pass. |
| BD-099 | §33.8 M0 Week-1 mirror: FIADB SQLites (TX, LA, AL, MS, GA, OR, WA) and POP_EVAL CSVs | BD-095, BD-098, BD-115 | All 7 state SQLites and POP_EVAL CSVs archived with content_sha256 and terms_sha256 in mirror manifest; executed query log in docs/delivery/ closes OPEN-DATA-1 (TX/LA planted-loblolly cluster count C and 2015-2025 pairs vs KILL-DATA-01) and OPEN-DATA-7 (multi-state POP_EVAL lags and GA_PLOT counts). |
| BD-100 | §33.5 EVALID-aware FIADB reader and MODIFIED_DATE snapshot guard (G-DATA-VINT, INV-DATA-5) | BD-097, BD-099 | FIADB reader via fsqlite::blocking mandates one explicit EVALID per query (FFOREST-REF-257 on cross-EVALID tree-row sums) and pins first-publication MODIFIED_DATE snapshots (FFOREST-REF-258 on unpinned revision conflict); unit tests pass on mirrored TX and GA fixtures. |
| BD-101 | §33.8 M0 Week-1 mirror: TreeMap 2023, LF 2025 CONUS Final, LCMS v2025-11, and SSURGO | BD-096, BD-098 | TreeMap 2023 (RDS-2026-0038), LF 2025 CONUS Final (2026-10-27), LCMS v2025-11, and East TX/W. LA SSURGO archived with SHA-256 and terms_sha256; modelled layers tagged is_observation=false and missing forprod rows emit coverage masks verified by unit test. |
| BD-102 | §33.8 M0 Week-1 mirror: at-risk federal series (GHGRP AA, TPO, pre-2025 IDS, Treesearch, RDA) | BD-095, BD-096, BD-098, BD-115 | EPA GHGRP Subpart AA RY2015-2025, TPO state wood-flow reports, pre-2025 IDS with survey-extent layers, Treesearch Southern cost/taper PDFs, and >=2 USFS RDA loblolly trials archived locally with SHA-256 receipts; CI check proves zero copyrighted T3 PDFs committed to public git. |
| BD-103 | §33.8 M0 Week-1 mirror and dialects: East TX TTPT (primary) and LA LDAF (VAL-only) | BD-097, BD-098, BD-115 | TTPT (2010-2026 Jul-Aug) and LA LDAF quarterly plus 2026 severance PDFs archived with SHA-256; OPEN-DATA-6 TTPT PDF audit logged; registries/dialects.toml defines separate USD/green_short_ton vs USD/MBF_Doyle and USD/cord rows; unit tests preserve LDAF * cells as Redacted and refuse silent pooling. |
| BD-104 | §33.8 M0 Week-1 mirror and dialects: WA DNR, BCTS, BC 2026 IAM, BT23, climate, and FRED | BD-094, BD-097, BD-098 | Working WA DNR trust-sale URL, BCTS FY2026 reports (closing OPEN-DATA-6 row counts), BC 2026 IAM (OGL-BC notice), DOE BT23, BLS QCEW/OEWS, EIA diesel, Daymet V4 R1, PRISM 800 m, FRED WPU0811, and Census starts archived with SHA-256 and registered dialects verified by quarantine unit tests. |
| BD-105 | §33.8 Analog mill-universe builder (FRS/ECHO, GHGRP AA, EIA-63C, CBP, TPO) | BD-095, BD-097, BD-102 | Builder synthesizes 3-5 anonymized competing mills (Analog-Mill-*) for Analog-SabinePine-01 with 2025-2026 closures applied, CBP suppressed cells marked Redacted, and zero real-company branding; unit tests verify G-DATA-CONF and conservation of TPO aggregate checks. |
| BD-106 | Appendix F.1 FVS third-party licence audit, Linux container receipt, and OPEN-SUB-RIDER log | BD-093, BD-098 | OPEN-DATA-2 closed with pinned ForestVegetationSimulator@5315d09e third-party component audit and reproducible Linux gfortran/CMake container hash outside Cargo graphs; written owner/counsel OPEN-SUB-RIDER decision logged covering all 8 Franken sibling repos and frankenscipy Cargo.toml mismatch. |
| BD-107 | §33.8 MVC-0 ValidationCorpusManifest compiler and sealed VAL split (FMT-CORPUS-1, INV-DATA-7) | BD-061, BD-094, BD-096, BD-100, BD-101, BD-102, BD-103, BD-104, BD-105 | Compiler emits hashed MVC-0 manifest (synthetic:false, 3DEP CHM/lidar excluded per ADJ X4 #7) plus FMT-NOTICE-1 bundle and installs held-out VAL partitions under fforest-sealer; unit and permission tests confirm agent user cannot read sealed VAL paths. |
| BD-108 | §33.7 Data-lane CLI verbs (fforest data and fforest corpus) with provenance envelopes | BD-092, BD-093, BD-094, BD-095, BD-096, BD-097, BD-098, BD-107 | fforest data catalog/mirror/verify/license-check/notice/quarantine and fforest corpus build/audit wired in registries/verbs.toml emitting synthetic, mvc_tier, license_ceiling, confidentiality_join, notice_digest, coverage_gaps, and next_actions; e2e CLI script passes with structured NDJSON logs. |
| BD-109 | §33.10 Gate bead: run and record GATE-DATA-01 (firewall and planted negative controls) | BD-093, BD-094, BD-095, BD-096, BD-097, BD-106, BD-108 | GATE-DATA-01 passes CI with 0 T4 ingests, 0 unattributed T2 exports, 0 PII/de-fuzz leaks, and 100% rejection of planted negatives (MS State TMS row, OSM road, GEE URL, parcel owner PII, PLT_CN pixel join, unflown IDS=0, missing NOTICE, GPL link, 1-byte flip); GateMeasurementRecord saved with Cargo.lock SHA-256. |
| BD-110 | §33.10 Gate bead: run and record GATE-DATA-02 (M0 Week-1 mirror completeness and perturbation) | BD-099, BD-101, BD-102, BD-103, BD-104, BD-108 | fforest data verify --perturb-check passes on 100% of registries/m0_week1_mirror.toml entries confirming content_sha256, terms_sha256, vintage_tag, and FFOREST-REF-551/552 on deleted or altered files; GateMeasurementRecord saved with command repro and Cargo.lock SHA-256. |
| BD-111 | §33.10 Gate bead: run and record GATE-DATA-03 (M1: MVC-0 quarantine, EVALID, vintage audit, oracle-lane Landbase, FVS-SN-Surrogate check) | BD-097, BD-100, BD-107, BD-108, BD-149, BD-189 | fforest corpus audit --check-evalid --check-gaps passes on MVC-0 with rows_dropped == 0, single-EVALID isolation, coverage masks attached, and OutcomeVintageRule bound on all streams; the record cites the oracle-lane MVC-0 Landbase digest (BD-149) and `FVS-SN-Surrogate@digest` agreeing with the offline FVS-SN subprocess within the pre-registered MAE/bias band on the held-out action grid (P5B §33.10, ADJ X4 #8); GateMeasurementRecord saved with Cargo.lock SHA-256. |
| BD-112 | §33.10 Kill-switch drills for KILL-DATA-01, KILL-DATA-02, and KILL-DATA-03 | BD-093, BD-095, BD-109, BD-110 | Automated e2e fault-injection drills with structured logs verify East-TX-only fallback on simulated TTPT >50% suppression x2 (KILL-DATA-01), frozen-mirror availability-time downgrade on FIA outage (KILL-DATA-02), and immediate tombstone on T2->T4 reclassification (KILL-DATA-03). |
| BD-113 | §30.11 GATE-INT-FSQL-02: fsqlite reads of the mirrored FIADB and one GeoPackage, run and record (M0) | BD-091, BD-099, BD-101 | Gate record GATE-INT-FSQL-02: `fsqlite::blocking` reads the mirrored FIADB SQLites for TX and LA and one mirrored GeoPackage; per table, row count and canonical row hash equal a pinned `sqlite3` export [U: sqlite3 version, as P5A §30.11]; on failure the KILL-SUB-FSQL decision entry moves those sources to an Oracle-posture CSV/NDJSON conversion, labelled Transferred. |
| BD-114 | §33.8 Week-1 mirror sub-exit: FIADB, TTPT/LDAF and federal snapshots in CAS behind GATE-DATA-01 (named interface bead) | BD-099, BD-101, BD-102, BD-103, BD-104, BD-109 | The BD-098 verifier re-hashes every Week-1 snapshot against its CAS digest with 0 mismatches, and the GATE-DATA-01 record (BD-109) is cited; the snapshot digest list is committed for BD-130 (oracle lane) and BD-331 (GATE-WEDGE-01). |
| BD-115 | §33.8 Week-1 raw capture of at-risk federal downloads with a SHA-256 manifest, no parsing (outside every Cargo graph) | BD-001 | An owner-run script outside every Cargo graph (as the oracle-lane recipe, ADR-LB-03) downloads the Week-1 source list and writes a manifest of URL, retrieval time, byte length and SHA-256 per file in week 1; nothing is parsed or read by a kernel; BD-099, BD-102 and BD-103 ingest these bytes by hash. |
| BD-119 | WP-03 exit: Week-1 mirrors and licence/confidentiality firewall live | BD-106, BD-107, BD-108, BD-109, BD-110, BD-112, BD-113, BD-114 | GATE-DATA-01, GATE-DATA-02 and KILL-DATA-01..03 drills record PASS in docs/delivery/; MVC-0 manifest and Week-1 federal mirrors verified live with zero T4 taint, zero silent stand-ins, and fforest-sealer VAL isolation proven. |

### WP-04 · Landbase: oracle lane, then compiler

fforest-landbase types; external preprocessing by month 2; fforest-geo matures in ingest.

| Bead | Title | Depends on | Done when |
|---|---|---|---|
| BD-120 | §13.4 `fforest-landbase` crate and coordinate-free public types | BD-029, BD-059 | Types LandbaseId, LandbaseManifest, CellRef, UnitRef, Coverage, CellTerrain, UnitTerrain, StandSite, TerrainClass, Adjacency, OpeningRecord, NetworkEdge, MarketAttach, RouteClaim, HarvestUnit and LandbaseAmendment build std-only; unit tests `landbase::types::*` pass; the INV-LB-6 xtask lint reports 0 coordinate pairs in main-closure public APIs outside `LandbaseManifest`. |
| BD-121 | §13.4 FMT-LB-1 table byte layout and BLAKE3 root | BD-120 | Golden tests `fmt_lb1_golden_roundtrip` and `fmt_lb1_root_stable` pass; root digest identical on x86_64-linux and aarch64-darwin (receipt attached); a reordered, truncated or unsorted table is rejected (test `fmt_lb1_rejects_*`). |
| BD-122 | §13.4–13.5 `fforest_landbase::load` with root and INV-LB-1 checks; INV-LB-2 two-area claims | BD-121 | Unit tests `load_rejects_bad_root`, `inv_lb1_planted_leak_refused` (FFOREST-REF-130, exit 8) and `area_gis_legal_never_merged` (FFOREST-REF-134, exit 3) pass; `area_gis` is Derived with its distortion bound and `area_legal` is Assertion or Elicited. |
| BD-123 | §13.5 INV-LB-7 unknown is not zero; FFOREST-REF-136 and FFOREST-REF-138 | BD-122 | Property test `unknown_never_defaults` (no flat-ground, never-cut or not-adjacent default) and unit tests `topology_unknown_refused` and `terrain_subgrid_missing_refused` pass; refusals carry the §13.6 `next_actions`; OPEN-LB-3 and OPEN-LB-4 fail-closed defaults (Unknown, unit blocked) are tested. |
| BD-124 | §13.5 INV-LB-4 fuzz floor, INV-LB-5 parsing boundary and INV-LB-9 seeded vintages | BD-122 | Unit tests `fuzzed_point_below_radius_refused` (P2 FFOREST-REF-120, exit 3), `plot_to_imagery_or_parcel_match_refused` (P5B FFOREST-REF-252, exit 7), `landbase_id_in_seed_cut_certificate` and `vintage_change_supersedes` pass; `cargo xtask deps` shows no geometry parser in any main-closure crate. |
| BD-126 | §13.4 ADR-LB-04 `StandSite` and `UnitTerrain` derived from coverage and cell terrain | BD-122 | One pure derivation shared by both producers; unit tests `stand_site_uniform_slope_exact`, `stand_site_aspect_vector_terms` (slope·cos and slope·sin of aspect within 1‰), `stand_site_aspect_wraps_north` (355°/5° gives 0°, never 180°), `flat_stand_aspect_none`, `stand_site_eco_unit_unknown_without_crosswalk` and `unit_terrain_p50_p90` pass against hand values; the eco unit is read from ECOMAP07 `MAP_UNIT_SYMBOL` (P5B App. E.2) through the OPEN-LB-6 crosswalk, with the declared Sim `Assumed` default logged. |
| BD-127 | §13.4–13.5 harvest units and topology tables: `HarvestUnit`, `Adjacency`, `OpeningRecord`; INV-LB-3 | BD-122 | Unit tests `units_are_stand_unions`, `adjacency_corner_contact_and_gap_band`, `adjacency_true_north_bearing` (via `ConvergenceTable`), `fragmented_unit_flag`, `opening_record_has_evidence`, `opening_kind_typed` (`VerifiedClearcut` vs `LcmsFastLossInferred`), `inferred_opening_never_promoted`, `inferred_opening_blocks_under_harvest_only_edition` (INV-LB-10) and `external_opening_has_no_owner_field` pass. |
| BD-128 | §13.4 network and routes: `NetworkEdge`, `MarketAttach`, `RouteClaim` (compile stage 9) | BD-122 | Unit test `route_claim_fields_match_17_6` (field set identical to §17.6) and `offproperty_routes_transferred` (OPEN-LB-5 default: distance and class mix as Transferred, no travel-time claim) pass. |
| BD-130 | §13.3 ADR-LB-03 oracle-lane producer: external preprocessing recipe outside every Cargo graph | BD-114, BD-121, BD-126, BD-127, BD-128 | Recipe and tool versions pinned under `oracles/landbase/` with a run receipt; it emits FMT-LB-1 tables tagged `Producer::ExternalOracle{tool, version}` from MVC-0 sources admitted through §33 (no lidar); unit tests `oracle_lane_is_transferred` (INV-LB-8) and `transferred_not_certifiable` (P5B FFOREST-REF-259, exit 8) pass. |
| BD-131 | §13.8 MVC-0 Landbase for Analog-SabinePine-01 compiled on the oracle lane by Month 3 | BD-123, BD-124, BD-130 | Integration test `mvc0_landbase_loads` passes against the pinned LandbaseId (root verified, INV-LB-1 on every tile, `unknown` counts per layer reported); decision-log entry records digest, producer, source vintages and the Transferred class. |
| BD-132 | §13.4 kernel read API `LandbaseView` and reference-consumer conformance | BD-131 | Suite `landbase_view_conformance` passes on the MVC-0 artifact: stand areas, coverage for the TreeMap prior, adjacency, openings, `StandSite`, terrain and routes read with no coordinates; one read-path test per §13.4 consumer (growth, regime, scheduler, woodflow, hazard). |
| BD-134 | §13.3 ADR-LB-06 `fforest-geo` minimal GeoTIFF/COG reader in the ingest closure (M1 track) | BD-119 | Reader tests on 3DEP, LANDFIRE and TreeMap fixture tiles (strips, tiles, DEFLATE/LZW/PackBits, predictors 2/3, GeoKeys, overviews) match oracle-lane pixel values exactly; OPEN-GEO-TIFF owner decision recorded (default: own reader). |
| BD-135 | §13.4 `fforest-geo` vector parsers and geometry validation (compile stages 2–3) | BD-119 | Shapefile (shp/shx/dbf/prj), WKB/WKT and GeoPackage-via-fsqlite round-trip tests pass; self-intersection, unclosed-ring and bad-hole fixtures return FFOREST-REF-131 and are never auto-fixed (tests `invalid_geometry_*`). |
| BD-136 | §13.4 `fforest-geo` CRS registry and registered transforms (compile stage 4) | BD-119 | Forward and inverse tests pass for EPSG 4269, 4326, 5070, 3005, UTM NAD83/WGS84, Albers, LCC 2SP and TM; NAD27, NADCON, PROJ strings, vertical datums and unknown codes return FFOREST-REF-132 (tests `unregistered_crs_*`); each transform is recorded as a Claim. |
| BD-137 | §13.4 compile stages 5 and 10: exact polygon∩grid coverage in integer cm² and seal (`FforestGeo`) | BD-134, BD-135, BD-136, BD-149 | Largest-remainder rounding per cell; property test `coverage_sums_to_cell_area` and analytic-area tests pass; stage receipts written; the sealed artifact passes `load` with INV-LB-1 on every tile. |
| BD-138 | §13.4 compile stages 6–9 in `fforest-geo`: terrain, topology, openings, site inputs, routes | BD-137 | 3DEP DEM terrain at 30 m plus sparse 10 m tiles only where an SMZ or slope rule reads them (MVC-0 is DEM-only; lidar and CHM wait for MVC-1), flat cells carrying no aspect; adjacency, bearings, typed opening history with off-property `ExternalOpening` units (OPEN-LB-7), `StandSite` and routes emitted in FMT-LB-1 with stage receipts; unit tests `terrain_*`, `topology_*` and `network_snap_*` pass. |
| BD-139 | §13.8 FS-1 basket Landbase compiled by both producers (M1) | BD-130, BD-138 | Two LandbaseIds for one FS-1 basket (oracle lane and `fforest-geo`), both passing `load` with INV-LB-1 on every tile; decision-log entry lists both digests and vintages as the inputs of GATE-GEO-01 and GATE-GEO-03. |
| BD-140 | §13.3 ADR-LB-05 compiled amendments and diff; FFOREST-REF-135 | BD-149 | Unit tests `amend_yields_new_id`, `claims_superseded_not_rewritten` and `amend_on_stale_base_refused` (exit 6) pass; diff reports changed units, areas, rows and superseded claims (test `diff_lists_changes`). |
| BD-141 | §13.7 verbs `fforest landbase compile, verify, inspect, amend, diff` and envelope | BD-138, BD-140, BD-329 | Verbs registered in `registries/verbs.toml`; envelope carries `landbase_id`, `producer`, `evidence_class`, `vintages`, `unknown{terrain, openings, topology}`, `supersedes` and `next_actions`; e2e script `e2e/landbase_verbs.sh` passes with structured NDJSON logs, including the FFOREST-REF-136 to `amend` path. |
| BD-142 | §13.8 GATE-GEO-01 coverage conservation: run and record (M1) | BD-137, BD-139 | Gate record GATE-GEO-01 filed (verdict, inputs digest, host): 200 random stands and 50 SMZ strips equal their analytic areas within 1 cm² per (cell, unit); INV-LB-1 holds on every tile of the FS-1 basket. |
| BD-143 | §13.8 GATE-GEO-02 CRS parity: run and record (M1) | BD-136 | Gate record GATE-GEO-02 filed: EPSG 5070, 3005 and UTM 15N/16N/10N forward and inverse on 10⁴ points within 1 mm of the lab-lane oracle, round trip within 1 µm; oracle tool and version recorded [U: PROJ]. |
| BD-144 | §13.8 GATE-GEO-03 producer parity: run and record (M1) | BD-139 | Gate record GATE-GEO-03 filed: per-stand area from `fforest-geo` against the oracle-lane Landbase of the same FS-1 basket, maximum relative difference ≤ 10⁻⁶. |
| BD-145 | §13.8 GATE-LB-04 terrain and topology known answers: run and record (M1) | BD-138 | Gate record GATE-LB-04 filed: 5 slopes × 8 aspects plus a cone, a flat plane and a 355°/5° north-straddling stand (slope within 1‰, cell aspect within 1° and `None` on flat cells, stand vector terms within 1‰, stand aspect 0° not 180°, `None` on the flat stand), 100 polygon pairs (bearings within 0.1°), 20 hand-authored opening fixtures, including external and inferred kinds, with connected components equal to hand counts, 20/20. |
| BD-146 | §13.8 KILL-GEO-1 checkpoint (month 9) and BET-LB-1 decision (M2) | BD-140, BD-142, BD-143 | Decision-log entries: KILL-GEO-1 fired or not from the GATE-GEO-01/02 records (if fired, `fforest-geo` frozen and Landbases oracle-lane only, Transferred); BET-LB-1 amendments per simulated year per 10,000 ac and amendment latency per tile against 60 s. |
| BD-149 | WP-04 exit: MVC-0 Landbase compiled (oracle lane) and consumed by kernels | BD-120, BD-121, BD-122, BD-123, BD-124, BD-126, BD-127, BD-128, BD-130, BD-131, BD-132 | `mvc0_landbase_loads` and `landbase_view_conformance` green on the pinned MVC-0 LandbaseId; all WP-04 M0 unit tests green; §13.8 milestone exit (oracle-lane Landbase by Month 3, lead ruling E5 superseding ADJ X4 r7) recorded in the decision log. |

### WP-05 · Forest state, growth families and inventory belief

fforest-growth: stand, grow, fit, cards; FVS oracle fixtures; M-FIA.

| Bead | Title | Depends on | Done when |
|---|---|---|---|
| BD-150 | §14.1 `fforest-growth` crate, module boundaries and §14.4 state types | BD-029, BD-059 | Modules state, families, regen, inventory, fit and cards exist, with the M2 splits (inventory to fforest-belief, cards to fforest-cards) enforced by `cargo xtask deps` and lint `fit_no_io` green; unit tests `state::*` for `WorldTreeSlab` (ADR-GROW-12; `slab_rebuild_on_planting_and_ingrowth`, `slab_canonical_order_after_rebuild` for INV-GROW-17), `StandView`, `StandMeta`, `SiteDraw`, `StepWitness`, `StemProfileRef` and `StandBeliefRef` pass; `cargo xtask deps` shows no edge from `fforest-growth` to `fforest-market` or `fforest-carbon` (INV-GROW-16); INV-GROW-1 test `regen_digest_bitwise` gives one digest on x86_64-linux and aarch64-darwin. |
| BD-151 | §14.4 family types: 13 flux axes, FormLineage/DataLineage, AxisMember, GrowthFamily, GrowthModel | BD-066, BD-150 | Unit tests `families::*` pass; sealed members stored as hashes held by the sealer (test `sealed_member_not_readable`, INV-P1); INV-GROW-4 tests `outside_box_no_draw`, `all_outside_refused` (FFOREST-REF-700) and `ceiling_or_release_limit_out_of_box` (DBH, BA and SDI ceilings and joint BA/PBAL release; ADR-GROW-11); INV-GROW-2 test `step_residual_refused` (FFOREST-REF-701, exit 8). |
| BD-152 | §14.1 `cards` module: card-corpus reader; INV-GROW-6 and INV-GROW-9 | BD-151 | Reader loads taper, defect, allometry, site-index, survival, response and log-rule cards with source and validity box; property test `disaggregation_reproduces_stand_response` (FFOREST-REF-710 on failure) and unit test `bdft_without_log_rule_refused` (FFOREST-REF-705) pass. |
| BD-153 | §14.1 FVS-SN oracle: pinned build recipe at `5315d09e` and fixture generator outside every Cargo graph | BD-029 | Linux build receipt recorded; fixtures for snt01 runs 0–2 and 50 synthetic planted-loblolly stands (slope, aspect, all 11 ecological units, a small-tree cohort; NOTRIPLE, random error off, responses off), the same stands at a 1-year cycle if SN accepts one (otherwise a recorded refusal), and a planted long-rotation heavy-thin ceiling fixture, all generated by FVS run as a subprocess and checked in with digests; `cargo xtask oracle-isolation` (INV-GROW-12) green; OPEN-GROW-13 decision entry (third-party audit scope; no FVS-derived binary redistributed). |
| BD-154 | §14.3 ADR-GROW-11 M-FVS-SN lift, large trees: diameter growth with `DGCONS`, height, crown, bark, mortality, SDImax | BD-151 | Unit tests `mfvssn_dds_*`, `mfvssn_dgcons_*` (site index, slope, slope·cos and slope·sin of aspect, 11 ecological units; `sn/dgf.f:1124-1143`), `mfvssn_density_release_*` (both `PLTB·BA` and `PNTBL·PBAL`, `sn/dgf.f:295-296`; BA ≤ 0 floored at 25, `:270`), `mfvssn_morts_*` and `mfvssn_sdimax_*` reproduce hand values from the cited source lines; member tagged FormLineage FvsLift and DataLineage UsfsCalibration [U]. |
| BD-155 | §14.3 M-FVS-SN lift, small trees, volumes and the `regen` module: `sn/regent.f`, NVEL R8, cohorts | BD-152, BD-154 | Unit tests `mfvssn_regent_*` (under 5 in height, under 3 in DBH), `nvel_r8_volume_*`, `regen_planting_cohort_*` and `ingrowth_natural_*` pass; ADR-GROW-07 order recorded on the claim (INV-GROW-11 test); ADR-GROW-07 annual `PartialCycle` law tested: `partial_cycle_survival_compounds` ((1 − p_1)^5 = 1 − p_5), `partial_cycle_dg_htg_scale_linear` (τ·DG_5, τ·HTG_5), `partial_cycle_witness_each_year` and `ingrowth_only_at_period_boundary`; FFOREST-REF-702 for members that declare no law. |
| BD-156 | §14.8 GATE-GROW-ORACLE-01 parity: run and record (M0, month 3); KILL-GROW-LIFT checkpoint | BD-153, BD-155 | Gate record GATE-GROW-ORACLE-01 filed: per cycle TPA, BA and TCuFt within 0.5% and per record DBH within 0.02 in over 10 cycles on every fixture with the validity box disabled; annual-law parity against FVS-SN at a 1-year cycle on the same tolerances, or, if SN refuses one, 5 annual lift steps against one 5-year step within 2% stand BA and TCuFt; the ceiling fixture out of box in 100% of its stand-years; BET-GROW-1 outcome logged; after two failed remediation cycles, a KILL-GROW-LIFT decision entry moves to `FVS-SN-Surrogate@digest` behind P4's GATE-GYM-SURR-01, carrying the same ceilings. |
| BD-157 | §14.8 GATE-GROW-COST-01a per-record kernel terms (c_rec, c_buck, t_table): run and record (M0, month 3) | BD-155 | Gate record GATE-GROW-COST-01a filed for P4 §27.14's kernel terms at R_s = 1 with no stepped continuation: c_rec from bench `grow_c_rec` with DBH sort, stand BA/SDI, `lift::det` transcendentals, StepWitness and slab rebuilds (PASS ≤ 100 ns per record-year); c_buck from `buck_c_stem` (PASS ≤ 2.0 µs per stem); t_table per truth member on the fixture's reference V_cont grid (measured and reported); the 800-arm FS-1 slice from `grow_fs1_slice` (2,500 stands × 200 records × 30 y × 800 world-arms) on 36 cores (PASS ≤ 120 s; 66.7 s ideal); measured terms handed to GATE-GYM-COST-01; OPEN-GROW-16 bytes per record measured; KILL-GROW-COST checkpoint logged (fires above 1 µs). |
| BD-159 | §14.4 inventory types: `EvidenceCut`, `BeliefSpec`, `RealizationSetId`, `Evidence`; FMT-BELIEF-1 | BD-066, BD-151 | Unit tests `inventory::*` pass, including `qmc_axes_over_10_rejected` (INV-GROW-15) and `r_stand_8_single_stand_only`; FMT-BELIEF-1 golden round trips for BeliefSpec, EvidenceCut, GrowthFamily, AxisMember, ResponseCard, FamilyUpdate and RollForward; evidence events are append-only in the ledger. |
| BD-160 | §14.3 ADR-GROW-03 draw plan: shared world draws, ≤ 10 QMC axes via the fs-rand lift, keyed Philox | BD-159 | fs-rand Sobol/Owen lift registered with `MAX_SOBOL_DIM = 10` (`fs-rand/src/qmc.rs:31, 83`); unit tests `world_draw_shared_across_stands`, `qmc_philox_split_in_spec_hash` and `ownership_totals_join_on_r` pass; UA-FSIM-QMC recorded in the §34 upstream-ask register. |
| BD-161 | §14.4 ADR-GROW-05 observation operators and assimilation; Landbase site and TreeMap-prior wiring | BD-149, BD-152, BD-155, BD-160 | One digest-checked operator per evidence type (cruise plot, scale ticket, harvester stems, TreeMap prior, treatment record); unit tests `one_operator_two_uses` (INV-GROW-7), `r1_regenerates_from_tally`, `r8_reweight_resample` and `eco_unit_unknown_refused_or_skipped` pass; `registries/measurements.toml` carries `confounds_with` and `separating_measurement`; `StandState.site` reads Landbase `StandSite`. |
| BD-162 | §14.8 GATE-GROW-SBC-01 simulation-based calibration of assimilation: run and record (M0, month 3) | BD-161 | Gate record GATE-GROW-SBC-01 filed: 1,000 planted stands × 10 quantities, rank uniformity by χ² at α = 0.01/10 per quantity; seed and fixture digest recorded. |
| BD-163 | §14.4 ADR-GROW-04 `RegimeContrast` certification; G-LINEAGE, G-HCAL, G-VBOX; §27 detectors | BD-159, BD-181 | Unit tests for the four certification conditions plus `unpaired_contrast_refused` (FFOREST-REF-703), `mechanism_axes_declared_refused` (FFOREST-REF-708), `form_lineage_monoculture_blocks`, `data_lineage_monoculture_flags`, `beyond_hcal_not_calibratable` and `out_of_box_value_separate`, `data_overlap_unknown_not_zero` (G-LINEAGE), `contrast_physical_currency_only` and `evaluator_digest_in_contrast_hash` (ADR-GROW-13) pass; one fixture test per §14.5 detector handed to §27. |
| BD-164 | §14.3 ADR-GROW-08 biological-capital roll-forward (IW-03) | BD-159 | Property test `rollforward_identity_exact` (INV-GROW-13) per stand × age class × product class and unit tests `unexplained_residual_refused` (FFOREST-REF-711) and `drain_by_age_product` pass; growth-to-drain is never reported as one ratio. |
| BD-165 | §14.8 GATE-GROW-ROLL-01 roll-forward known answers: run and record (M1) | BD-164 | Gate record GATE-GROW-ROLL-01 filed: identity exact on 10⁴ random worlds; planted unbooked harvest, unbooked mortality reclassification and double-booked removal each return FFOREST-REF-711 (3/3). |
| BD-166 | §14.1 FIADB dialect to `FiaPairCorpus` in `fforest-ingest`: EVALID-aware, pinned `POP_EVAL`, county-safe | BD-119 | Corpus compiled from frozen TX, LA, MS and AL state SQLites carries the `POP_EVAL` snapshot hash and as-of publication dates; unit tests `evalid_mix_refused` (P5B FFOREST-REF-257, exit 3), `unpinned_snapshot_refused` (P5B FFOREST-REF-258, exit 6) and `covariates_coarser_than_fuzz` (≥ 2 km; swapped private plots county-level, INV-GROW-8) pass; each pair carries the Daymet V4 R1 county interval-mean P − PET index (Hargreaves PET) for HOLDOUT-01, `unknown` past the mirrored years; no plot location is recovered. |
| BD-167 | §14.1 `fit` module core: estimation on compiled corpora with no I/O | BD-150, BD-155 | Lint `fit_no_io` green; unit tests `fit::*` pass on simulated FIA-design datasets from M-FVS-SN, with standard errors; emitted cards carry calibration records. |
| BD-168 | §14.8 GATE-GROW-RECOVER-01 parameter recovery: run and record (M0, month 3) | BD-167 | Gate record GATE-GROW-RECOVER-01 filed: 100 replicate datasets simulated from M-FVS-SN on FIA's design; PASS if at least 90 have every target coefficient within 2 SE. |
| BD-169 | §14.3 ADR-GROW-02 M-FIA member: its own form fitted to Gulf South EVALIDs | BD-166, BD-167 | M-FIA re-selects variables from the FVS-SN covariates and fits its own diameter, height, mortality and ingrowth forms on a training cut holding only evaluations published by its as-of date; card with calibration record; unit tests `mfia_form_distinct_from_fvs` and `mfia_lineage_tags` (FiaRefitForm, Fia) pass; fit run receipt attached. |
| BD-170 | §14.4 3-PG-lite climate and water modifier member (ProcessPhysiology, clean room) | BD-151 | No r3PG code used (GPL, E283; provenance note attached); unit tests `stationary_climate_identity` and `monotone_water_stress_response` pass; registered as the FS-1 `Climate` axis member with a validity box. |
| BD-171 | §14.4 and §15.4 FS-1 response cards; BET-REG-1 source check (month 3) | BD-152 | Elicited band cards with validity boxes for site prep, herbicide, fertilize N+P, genetics and planting density (unit tests `response_card_*`); BET-REG-1 decision entry counts treatments with a citable quantitative source (PASS ≥ 3 of 5), with ≥ 2 USFS RDA loblolly datasets held out as an Intensive-Trial stratum; unsourced treatments stay Elicited (OPEN-GROW-1, OPEN-REG-1 defaults). |
| BD-172 | §14.4 skill-test machinery: CRPS/MAE paired bounds against the null and the inflated single member | BD-159, BD-169 | Unit tests `skill_bounds_holm_*`, `preferred_needs_both_bounds` (INV-GROW-14) and `preferred_family_unsupported_refused` (FFOREST-REF-712) pass; the null is the age × site class × origin mean from the same training cut; ESS/N and log BF reported as diagnostics only; OPEN-GROW-12 pilot σ on pre-2015 panels recorded in the decision log. |
| BD-173 | §14.8 GATE-GROW-HOLDOUT-01 lag-aware, epoch-stratified coverage: run and record (M1) | BD-160, BD-169 | weather epochs split at the pair median of BD-166's Daymet P − PET index, recorded in the decision log from weather and pair dates only before any growth outcome is read (§14.8); gate record GATE-GROW-HOLDOUT-01 filed: pooled 80% coverage (n_eff ≥ 200) in [0.72, 0.88] and each epoch (n_eff ≥ 100) in [0.70, 0.90] on the pinned `POP_EVAL` snapshot; panel digest frozen for SKILL-01. |
| BD-174 | §14.8 GATE-GROW-SKILL-01 held-out skill, planted cases then frozen FIA panel: run and record (M1) | BD-172, BD-173 | Gate record GATE-GROW-SKILL-01 filed: planted (a) ≤ 9/100 claims (fixture seed 20261128 checked in), (b) ≥ 80/100 claims for the unbiased member, (c) ≥ 91/100 replicates with no claim against the inflated single member, then real-data bounds per untreated axis; BET-GROW-3 outcome and KILL-GROW-FAMILY decision entry logged. |
| BD-175 | §14.8 GATE-GROW-NULL-01 against the null with named LIMBO: run and record (M1); KILL-FF-GROWTH | BD-172, BD-173 | Gate record GATE-GROW-NULL-01 filed with C ≥ 30 county clusters: PASS if mean − 1.645·σ/√C > 10% MAE reduction, KILL if mean + 1.645·σ/√C < 10%, else LIMBO (Estimated, one retry at the next pinned snapshot); KILL-FF-GROWTH decision entry logged. |
| BD-176 | §14.7 reconciliation across cruise, scale and conversion with named separating measurements | BD-161, BD-164 | Unit tests `joint_bias_with_recruise`, `nonidentifiable_names_measurement_*` (FFOREST-REF-704) and `scale_tickets_do_not_move_conversion` (OPEN-GROW-15 default) pass. |
| BD-177 | §14.8 GATE-GROW-RECON-01 identifiability probes: run and record (M1) | BD-176 | Gate record GATE-GROW-RECON-01 filed: probe 1 recovers a planted +8% cruise bias within ±3% from 40 harvested stands; probe 2 and the refusal half of probe 3 return FFOREST-REF-704 in 100% of planted cases; BET-GROW-4 outcome logged. |
| BD-178 | §14.8 GATE-GROW-COST-01b single-stand study and actor rollout: run and record (M1) | BD-157, BD-161 | Gate record GATE-GROW-COST-01b filed: a single-stand study (64 × 8 = 512 tree lists × 30 y) in ≤ 1 s single-thread; an FS-1 actor belief rollout (W = 64, R_s = 1) in ≤ 10 s on 36 cores [TARGET]. |
| BD-180 | §15.4 regime types and legality checker in `fforest-market::regime`; FMT-REGIME-1 | BD-059, BD-151 | Unit tests `illegal_sequence_refused` (FFOREST-REF-140), `regeneration_omitted_refused` (-141), `trigger_on_truth_refused` (-142), `missing_hold_or_waste_refused` (-144), `unknown_rule_edition_refused` (-146) and `legality_receipt_precedes_cash` (INV-REG-1) pass; FMT-REGIME-1 golden round trip. |
| BD-181 | §15.3 ADR-REG-01 regime compilation through the growth kernel to `RegimeColumn` per (stand, r) | BD-155, BD-160, BD-171, BD-180 | Columns carry dated events, openings, the product envelope paired on r, obligations as constraints, unpriced cash-line references, successor and terminal state, and a validity report; unit tests `no_card_refused` (FFOREST-REF-143), `undebited_yield_refused` (-145), `hold_column_always_present`, `columns_regenerate_bitwise` and `obligations_emitted_as_constraints` (INV-REG-6) pass. |
| BD-182 | §15.8 GATE-REG-LEGAL-01 hand-authored legality dispositions: run and record (M1); KILL-REG-LEGAL | BD-180 | Gate record GATE-REG-LEGAL-01 filed: 60 specs (30 legal, 30 illegal across six families) with hand-authored dispositions from rule text, 60/60 required (upper bound 4.9% at 0/60); any misdisposition logs KILL-REG-LEGAL for that family and switches it to the frozen reviewed library. |
| BD-184 | §15.4 regime comparison and flip thresholds: `RegimeComparison`, `ContrastVerdict`; INV-REG-7 | BD-189, BD-229 | Unit tests `comparison_inherits_certification`, `indeterminate_carries_margins`, `flip_age_gross_*`, `flip_mortality_k_*` and `flip_response_band_*` pass; cash deltas priced only through §20 (xtask check: no LEV algebra in `regime`). |
| BD-185 | §15.8 GATE-REG-KA-01 regime known answers in exact rationals: run and record (M1) | BD-184 | Gate record GATE-REG-KA-01 filed: Faustmann T* = 28 years on KA-1a; KA-1a unthinned LEV +$333.53/ac without carry and −$366.47/ac with it; KA-1b thinned (age-15 thin as a stated cash line) +$436.85/ac and −$263.15/ac; flip thresholds $2,279.34/ac (thinned continuation), $2,274.18/ac (unthinned) and $2,451.70/ac (thin break-even) to the cent; a `RegimeColumn` carrying KA-1b's undebited final yield refused (FFOREST-REF-145); a request without the carry flag refused (FFOREST-REF-147, exit 2); identities shared with GATE-VAL-01. |
| BD-186 | §14.7 and §15.7 verbs for inventory, growth and regime; ADR-GROW-10 forecast registration | BD-184, BD-299, BD-329 | Verbs registered in `registries/verbs.toml` (except `inventory voi`, M2) with the §14.7 envelope fields; `growth project` and `growth contrast` accept only physical currencies and `regime compare` prices them (ADR-GROW-13); `fforest growth forecast register` writes to the forecast registry against a pinned first-publication snapshot (P5B FFOREST-REF-258 otherwise); e2e scripts `e2e/growth_verbs.sh` and `e2e/regime_verbs.sh` pass with structured NDJSON logs, including the Indeterminate-contrast example of §14.7. |
| BD-187 | §14.8 GATE-GROW-CONTRAST-01 stratified certified-sign share: run and record (M2); KILL-GROW-CONTRAST | BD-189 | Pilot within-stratum ρ recorded, with thresholds restated first if ρ > 0.3; gate record GATE-GROW-CONTRAST-01 filed: 20 strata × 5 stand types, PASS ≥ 0.88, KILL < 0.75, strata below 3/5 named and rendered Indeterminate; BET-GROW-5 outcome and KILL-GROW-CONTRAST decision entry logged. |
| BD-189 | WP-05 exit: M1 growth families, M-FIA, FVS fixtures and skill gate run | BD-153, BD-156, BD-157, BD-162, BD-163, BD-165, BD-168, BD-169, BD-170, BD-171, BD-173, BD-174, BD-175, BD-177, BD-178, BD-181, BD-182 | Gate records ORACLE-01, RECOVER-01, SBC-01, COST-01a, COST-01b, HOLDOUT-01, SKILL-01, NULL-01, RECON-01, ROLL-01 and REG-LEGAL-01 filed with verdicts; M-FIA card and FVS fixture digests recorded; kill checkpoints (LIFT, COST, FAMILY, FF-GROWTH) logged; all WP-05 unit tests green; `xtask check-close-reasons` passes over every WP-05 bead close. |

### WP-06 · Woodflow, wood-basket market and value

fforest-market: bucking DP, haul, contracts, market conditions, LEV/DCF.

| Bead | Title | Depends on | Done when |
|---|---|---|---|
| BD-190 | §17–§20 `fforest-market` crate skeleton: modules `woodflow`, `contracts`, `market` (with `market::process`) and `value`; registry rows | BD-029, BD-059 | Crate created under the M0 allowlist with modules woodflow, contracts, market, market::process and value, plus an empty `regime` module reserved for §15–§16; `cargo xtask scope` and `cargo xtask deps` pass; refusal codes FFOREST-REF-160…163, 165…167, 169 and 178…191 registered with the exit codes of §17.11, §19.11 and §20.10, 164 and 168 as tombstones citing P4 313/327, P2 214 and P2 210, and reuse of the P2/P3A/P4 codes 101, 102, 104, 105, 106, 107, 108, 109, 115, 117, 147, 210, 214, 313, 324 and 327 (no local duplicates) checked by GATE-REG-01; unit test `registry_rows_resolve` passes. |
| BD-191 | §17.3, §17.9 contract state machines for lump-sum standing, pay-as-cut and delivered, with per-state cash (ADR-WOOD-01) | BD-190, BD-066, BD-329 | ContractForm (later variants refuse until BD-211), RiskAssignment, SaleContract (with obligations and world), PriceFormula (MeasurandId and MoneyBasis, P2 §8) and the ContractState enum (Draft … Closed; Suspended on Weather, ReliefPending or ForceMajeure) with FMT-OFFER-1 goldens for SaleContract; each party's cash follows from each valid state and matches an exact oracle on 12 cash-state fixtures (GATE-WOOD-01 family 2); unit tests `incomplete_contract_refused` (FFOREST-REF-169), `lump_sum_per_load_action_refused` (FFOREST-REF-160, INV-WOOD-5) and `recognition_events_emitted_not_posted` (§25 boundary) pass; `fforest contract compare --tract --forms lump,pac,delivered --world` passes e2e script `e2e/contract_compare.sh` with structured NDJSON logs. |
| BD-192 | §17.4 bucking DAG dynamic programme, pattern slates and destination quotas (ADR-WOOD-02) | BD-190, BD-329 | DP over feasible cuts with arc weight netback − λ_d·q, netback = price entry − incremental haul − processing penalty (E214) and canonical-lot-key tie-breaks; unit test `toy_dp_beats_greedy` (29 vs 23, B4:127–128) and property test `dp_equals_exhaustive` on 12 stems (GATE-WOOD-01 family 1) pass; on fixture stems (species, length, taper and defect classes defined in WP-06), uncertain taper or defect yields routed product distributions (test `uncertain_taper_no_verified_grade`); bounded slates with exclusive stem use and mill and period quotas (test `one_stem_one_pattern_per_draw`, FFOREST-REF-160); vertices are discrete cut heights, so non-linear log rules score each log exactly (test `log_rule_exact_per_log`); wrong-destination regret reported per lot at the same prices and quota duals (test `binding_quota_not_misrouting`); LP-dual pattern generation stays off (λ_d = 0) until §16's solver unlock, and once on, each master solve files a duality-gap receipt and above tolerance falls back to exact DP or reports a bound (test `duality_gap_fallback`); `fforest woodflow buck --stems --matrix <digest> --compare greedy` passes e2e with NDJSON logs. |
| BD-193 | §17.6 haul: §13 `RouteClaim` consumption, economic radius per product and season, separately priced truck legs | BD-190, BD-149, BD-329 | Routes read from the sealed Landbase (`RouteClaim`, `MarketNode`, terrain class, `opened_at`); radius from E230 per product and season (test `pulpwood_radius_not_transferred`); known-answer test `truck_fermi_ka` (5 trucks × 3 trips × 25 t = 375 t/day; 15,000 t in 40 trafficable days, B4:307–311); loaded, empty-return, backhaul, delay, queue and unload legs priced separately; unit test `unbookable_route_refused` (FFOREST-REF-163); envelope `routes[]` marks bookable, conditional or unbookable with reason; e2e script `e2e/haul_m1.sh` passes with NDJSON logs. |
| BD-194 | §17.6, §17.9 custody lots, yards, inventory degrade and no emergency sink (INV-WOOD-1, INV-WOOD-4) | BD-190, BD-066 | Lot and CustodyEvent (Move, Split, Merge, Scale(ScaleTicketRef), Reject, Degrade) on ExactQty with a MeasurandId, with FMT-LOT-1 goldens; property test `custody_conserves` passes on 12 split/merge chains (GATE-WOOD-01 family 3) and a planted break refuses FFOREST-REF-165 (exit 8, a specialisation of P2's 101); price × quantity across bases refuses FFOREST-REF-105/107 (INV-WOOD-3); DegradeRule (edition, product, stage, season, decay curve, evidence class) per stage; unit tests `stranded_lot_degrades_on_landing` and `vanishing_volume_refused` (FFOREST-REF-167) pass. |
| BD-195 | §17.5 logging-system and contractor cards with the Southern cost prior (ADR-WOOD-05; OPEN-WOOD-2) | BD-190, BD-119 | LoggingSystemCard and ContractorCard (P&L, solvency Active|Stressed|Exited, cross-ownership commitments) types; Southern prior from the mirrored DOE BT23, USFS SRS, BLS QCEW/OEWS and EIA Gulf Coast diesel snapshots, digested and labelled `ModelledUncalibrated` with a ±25% `UuTerm::RefClass` band; OPEN-WOOD-2 decision entry recorded; unit tests `bc_equation_outside_region_refused` (P2 FFOREST-REF-210, edge `domain.region`), `prior_never_labelled_calibrated` and `booked_crew_unavailable_not_cheaper` pass; contractor-exit, lead-time, labour-shortage and downtime conditions exposed to world specs. |
| BD-196 | §19.9, §19.5–§19.7 market types: nodes, events, observations, basis bridges, trade measures, demand drivers | BD-190, BD-066, BD-329 | MarketNode, MarketEvent, MarketObservation (MeasurandId, MoneyBasis and a first-publication snapshot digest), BasisBridge, TradeMeasure and DemandDriverCard with FMT-MKTOBS-1 goldens; compile-fail test `observation_into_offer_does_not_compile` (G-OFFER-1, ADR-WOOD-06); 2024-POR AD/CVD rates stored as FACT (E290–E291, including Resolute AD 13.13%) and their sums 24.75/20.02/25.55% as DERIVATION (E292); Section 232 and the 2026-11-18 CVD amendment stay `Announced` [U]; unit tests `announced_measure_in_real_refused` (FFOREST-REF-180), `benchmark_without_bridge_refused` (FFOREST-REF-182), `share_without_denominator_refused` (FFOREST-REF-107) and `market_power_claim_refused` (FFOREST-REF-183) pass; `fforest market trade show --product --origin --as-of` passes e2e with NDJSON logs. |
| BD-197 | §17.7, §18.1 T-Outlet fixed outlet prices and the fixed-price check under outlet shocks (D-12; ADR-WOOD-07, ADR-WOOD-09) | BD-191, BD-192, BD-193, BD-194, BD-196, BD-329 | FixedOutletPrice, MillOutlet with `OutletPricing::Fixed`, FeedDemand and MillState; `OutletPricing::Quotes` cannot be built without a GATE-WOOD-05 admission record (test `quotes_without_admission_refused`, FFOREST-REF-162) and offer-shaped synthetic inputs refuse 162 (test `synthetic_offer_refused`); `fforest woodflow check --plan <digest> --prices fixed --shocks <world>` returns a receipt with `pricing_mode: fixed_price`, `shocks_applied[]`, `unmatched_volume` and `stranded_lots[]`, and reports `separability: not_certified` unless a §16 G-SEP-1 receipt is cited (test `jointly_optimal_needs_receipt`); `fforest mill outlet show --node --world` and `e2e/woodflow_check_m1.sh` pass with NDJSON logs. |
| BD-198 | §19.7 `market::process` price-process families with the planted random-walk control (ADR-MKT-03) | BD-196, BD-446 | PriceProcess generators MeanReverting{rho}, NearRandomWalk, RegimeShift{mu} and Seasonal seeded through the lifted Philox streams, one digest on x86_64-linux and aarch64-darwin (test `process_draws_bitwise`); a timing-sensitive confirmation request without a NearRandomWalk world refuses (test `rw_control_required`, FFOREST-REF-178, INV-MKT-5); MarketEvent latencies (investment lead times, delayed exits) applied by date; unit tests per family pass; these are the inputs WP-07's §27.6 conditions compose (CRN pairing stays in the gym). |
| BD-199 | §19.3 basket network, outlet concentration and Layer-1 shocks | BD-193, BD-196, BD-119, BD-329 | Analog nodes seeded from mirrored TPO, EPA FRS/ECHO, EIA-63C and BC lists with 2025–26 closures applied and no real mill identifiers (test `no_real_mill_identifiers`); Herfindahl index of reachable economic capacity by product within each unit's radius reported per world at the base fixed prices and at each stress world's prices (test `hhi_reevaluated_under_stress`); dated closure, curtailment and residue-outlet-loss events change outlet availability; known-answer test `two_supplies_one_observation` (both clear at (100, 20); after the −4 shift at (86.667, 18.667) and (80.952, 19.810); $1.14/t apart); `fforest market basket show --world --kpi concentration` and `market stress --event mill-closure:<node> --layer 1` pass e2e with NDJSON logs. |
| BD-200 | §19.2–§19.3 Layer-2 response families as uncalibrated world conditions (ADR-MKT-01) | BD-199, BD-329 | ResponseFamily with `calibration: NotCalibrated` as a unit type (compile-fail test `calibrated_family_does_not_compile`, INV-MKT-2) and PartialEq or MinCostWelfare clearing on piecewise curves, added to FMT-MKTOBS-1 goldens; unit tests `layer2_price_without_condition_refused` (FFOREST-REF-179) and `point_elasticity_refused` (FFOREST-REF-104, INV-MKT-4) pass; every Layer-2 number carries `world_condition_id` and `calibration: none`; `market stress --layer 2` excludes every family the GATE-MKT-03 record shows contradicted on a prospective event and labels the rest unfalsified `NotCalibrated` conditions, also under a NotRun record (test `layer2_contradicted_family_excluded`), and passes e2e. |
| BD-201 | §19.4 price-stream roles: TTPT anchor, LDAF validation, §10 forecast keys and licence tiers (ADR-MKT-02, ADR-MKT-05) | BD-196, BD-119, BD-299, BD-329 | TTPT (5 products, bimonthly, 6 issues a year) bound as the CAL anchor and monitor-only inside 24 months, and LDAF as VAL with its outcome_vintage_rule and `Redacted` cells (test `ldaf_calibration_refused`, FFOREST-REF-181); market observation keys target the reported weighted mean on the stream's reporting support (test `tract_price_as_ttpt_target_refused`, FFOREST-REF-102); licensed series refused at construction (test `t4_series_refused`, FFOREST-REF-251); licence tiers follow App. E; outcomes resolve from hashed first-publication snapshots, and a TTPT or LDAF revision is logged as a separate event (P5B FFOREST-REF-270; test `revision_is_new_event`); `fforest market observe --stream ttpt|ldaf|wadnr|bcts` passes e2e with NDJSON logs and one `fforest forecast register --question ttpt:<product>:<release>` call returns a §10 registry receipt. |
| BD-202 | §20.3 LEV, Faustmann and continuation in exact rationals (ADR-VAL-01, ADR-VAL-02, ADR-VAL-03) | BD-190, BD-329 | ContinuationSpec with CarryTerm (Included(rate)|Excluded), a RateClaim (P2 §8) and TerminalValueRule (TabulatedContinuation with default BL-4, FiniteHorizonWithRollout, LevBareLand, AppraisalCrossCheck), where a confirmation task accepts only TabulatedContinuation (test `confirmation_needs_tabulated_continuation`); exact-rational tests `ka1_faustmann` (T* = 28; KA-1a LEV equals the rational (2,150 − 300·1.05²⁸)/(1.05²⁸ − 1), +$333.53/ac to the cent, and −$366.47/ac with the 35/0.05 carry) and `ka1b_thinned_lev` (+$436.85/ac without carry and −$263.15/ac with it at 5% real, the FS-1 fixture; P3A §15.1) pass; a request without a carry term refuses FFOREST-REF-147 (exit 2) and a real/nominal mix refuses FFOREST-REF-115/117; finite or stochastic continuation for Real-anchored worlds; `fforest value lev --regime --rate --carry included|excluded --basis real` passes e2e with NDJSON logs. |
| BD-203 | §20.3 DCF, identity replay, flip thresholds and break-evens | BD-191, BD-202, BD-329 | CashflowLine, ValueOpinion (with PartialValue) and IdentityReceipt; test `identity_replay_exact` (FS-1 pay-as-cut age-state value = 30-year DCF + continuation in rationals; a planted break refuses FFOREST-REF-186, exit 8); test `fs1_pv_known_answers` (PV $73.048m pay-as-cut and $77.335m hybrid, continuation $16.950m, break-evens $730.48 and $773.35/ac, NPV −$126.952m and −$122.665m at $200m); flip thresholds $2,279.34 and $2,451.70/ac to the cent; double continuation refuses FFOREST-REF-185 and finite cash as total value FFOREST-REF-190; tornado over rate, growth family, schedule, prices and capex on common draws; `fforest value dcf` and `value compare` pass e2e with NDJSON logs. |
| BD-204 | §17.13 Gate bead: run and record GATE-WOOD-01 (M1) | BD-191, BD-192, BD-194 | Gate record GATE-WOOD-01 (FMT-GATE-1): 36 instances (12 stems vs exhaustive enumeration, 12 contract cash states vs the exact oracle, 12 custody chains with split/merge) 36/36 exact and 36/36 planted violations refused; the record states CP 95% upper bound at 0/36 = 1 − 0.05^(1/36) = 8.0% as a correctness screen; fixture digests published for reuse as B4-CHECK families 3–5 (§16). |
| BD-205 | §20.12 Gate bead: run and record GATE-VAL-01 (M1) | BD-202, BD-203 | Gate record GATE-VAL-01: exact rational equality on KA-1a LEV +$333.53/−$366.47/ac and KA-1b thinned LEV +$436.85/−$263.15/ac (without/with carry, P3A §15.1), the FS-1 identity replay, flip thresholds $2,279.34 and $2,451.70 and break-evens $730.48 and $773.35/ac; 12 planted errors (4 missing carry → 147, 4 real/nominal mixes → 115/117, 4 double continuations → 185) all refused; record digest cited by GATE-REG-KA-01 (BD-185) and GATE-GYM-KA-01 (BD-343). |
| BD-206 | §19.13 Gate bead: run and record GATE-MKT-03 (M1 [month 6]) and check KILL-MKT-1 | BD-198, BD-200, BD-201 | Gate record GATE-MKT-03: for every closure or opening in TTPT's region (E274) registered as a dated MarketEvent after the family, each family's predicted sign for the affected product's stumpage is scored in one pre-registered window (the first release after the effective date); a family contradicted on any such prospective event is not admitted, archived events only lower discovery weight (ADR-FCST-06), and the record states k and the no-information pass probability 0.5^k; at k = 0 the record is NotRun and families run as labelled unfalsified `NotCalibrated` conditions; if every family fails, the KILL-MKT-1 decision entry makes MarketStructure conditions exogenous price shocks with stress bounds. |
| BD-207 | §17.4 stem inputs from WP-05 growth outputs: tree lists to taper and defect distributions for the bucking DP | BD-189, BD-192 | Adapter maps WP-05 realization-set tree lists (species, DBH, height, taper and defect classes with their uncertainty) to BD-192's stem inputs; integration test `growth_tree_list_bucks` gives the same DP result as the fixture stems when fed the same stems; a tree list outside the growth member's validity box refuses FFOREST-REF-210; `woodflow buck --from-belief <digest>` passes e2e with NDJSON logs. |
| BD-210 | §31 M2 unlock: `woodflow` → `fforest-woodflow`, `value` → `fforest-value` | BD-229, BD-349 | Modules moved into the two crates at the M2 unlock ADR with an unchanged CONTRACT: FMT-OFFER-1, FMT-LOT-1 and FMT-MKTOBS-1 goldens and the GATE-WOOD-01 and GATE-VAL-01 fixture tests green before and after; `cargo xtask scope` passes the M2 allowlist. |
| BD-211 | §17.3 auction, negotiated, long-term and cost-plus (Sim-only) contract forms (OPEN-WOOD-3, OPEN-WOOD-4) | BD-210 | Auction with bidder count and type as world parameters and no format premium (bidder count stressed, OPEN-WOOD-4 default); Negotiated and LongTermSupply as committed shared rows and §20 covenant inputs with their duals reported; CostPlusProposed flagged Sim-only and excluded from baselines (tests `cost_plus_in_baseline_refused` and `cost_plus_without_caps_refused`, FFOREST-REF-169); known-answer test `cost_plus_fee_fs1` (10% fee on $2.425m = $242,500; year-1 hybrid uplift $277,500 → $35,000, B4:534–536); `contract compare --forms lump,pac,delivered,auction` passes e2e. |
| BD-212 | §17.5, §17.7 road appraisal and measurement reconciliation (M2 verbs) | BD-210 | Road segments as Landbase edges with class, season, axle limit and access reference; an upgrade is a staged §20 candidate that changes route capacity only after job and approvals complete (test `road_capacity_after_completion`); reconciliation cruise → harvester → deck → scale → mill with measurand and basis per hop, and an identified gap beyond bound returns FFOREST-REF-166 (exit 4) naming the separating measurement as a buy-evidence `next_actions` entry (test `gap_names_measurement`), and a gap no available measurement separates refuses P2's FFOREST-REF-104 (test `unseparable_gap_is_104`); `fforest road appraise --segment --upgrade-class` and `fforest woodflow reconcile --lot|--tract` pass e2e with NDJSON logs. |
| BD-213 | §20.3, §20.6 comps, cost view and return decomposition (ADR-VAL-04, ADR-VAL-07) | BD-210 | CompSet with evidenced adjustments (date, exposure, tenure, mix, post-cut inventory, access, easements, bundled assets, terms); test `unmatched_comp_point_mark_refused` (FFOREST-REF-188); ReturnDecomposition and MarkSource with known-answer test `report_irr_split` (3.8% IRR, year-1 cash yield 1.33%, P01:145–150); appraisal-index, transaction and listed returns kept in separate lanes (test `return_lanes_not_mixed`); `fforest value decompose --irr --source transaction|appraisal|model` passes e2e. |
| BD-214 | §17.5, §17.13 KILL-WOOD-2 check: Southern logging-cost prior against realized costs (M2) | BD-195, BD-210 | KILL-WOOD-2 decision entry at M2: the BT23 prior against delivered-only, product-mix-bridged 10-K Southern realizations (P5B REIT-MACRO-CHECK, M2+) minus TTPT stumpage, fired iff the miss exceeds ±25% (fallback: an elicited wider prior labelled ASSUMED); the entry cites the prior digest and the realization snapshot digests. |
| BD-215 | §17.9 DESIGN offer, quote and reservation types and the QuoteBook admission check (D-12, ADR-WOOD-09); no quoting code | BD-210 | OutletOffer, OfferSource (Quote|Contract only), QuoteBook and DispatchReservation (wrapping a §28 `ReservationId`) compiled as types with FMT-OFFER-1 and FMT-LOT-1 golden additions; `QuoteBook::admit` checks non-null offer expiry, mill daily slots and crew capacity on ≥ 24 dated windows and records the MVC-0/1 recount (currently 0, App. E); tests `offer_without_admitted_quotebook_refused` (INV-WOOD-6, FFOREST-REF-162), `world_draw_offer_refused` (G-OFFER-1), `prerequisite_unmet_refused` (FFOREST-REF-161, exit 3) and `expired_offer_at_quote_refused` (P2 FFOREST-REF-214, exit 6) pass; the quote, reserve and dispatch modules stay outside the allowlist until a GATE-WOOD-05 pass record exists (`cargo xtask scope`). |
| BD-216 | §17.13 Gate bead: run and record GATE-WOOD-05 (no earlier than M2; D-12) with the OPEN-WOOD-1 decision | BD-215, BD-419 | OPEN-WOOD-1 decision entry names the Shadow/MVC-2 tenant supplying quotes, mill slots, crews and dispatch outcomes, or records none (fail-closed default); gate record GATE-WOOD-05: the named feed digested, passing P5B's licence guard (FFOREST-REF-251) and P4's tenant and fund walls (301/302/303), with non-null offer expiry, mill daily slots and crew capacity on ≥ 24 dated windows, plus the MVC-0/1 recount; on fail the record states that the machinery stays unbuilt, fixed-price checks under outlet shocks remain the woodflow surface and BD-217–BD-219 stay blocked. |
| BD-217 | §17.7 quoting, capacity ledgers and dispatch graphs, built only after a GATE-WOOD-05 pass (ADR-WOOD-03, ADR-WOOD-08) | BD-216, BD-419 | Cites the GATE-WOOD-05 pass record (otherwise blocked); one capacity ledger per crew, truck, landing slot, gate window, quota and shift, each commit one §28 `Reservation` through `fforest-effects` whose `shared` set lists every ledger in canonical CapacityLedgerId order (test `multi_ledger_canonical_order`); `fnx-algorithms =0.4.1` `network_simplex_int` admitted in Consume posture with i64 minor-unit costs (`cargo xtask check-pins`); dispatch and work orders carry occurrence ids in the uncertain-send ledger; tests `stale_snapshot_refused` (P2 FFOREST-REF-214), `over_capacity_refused` (P4 FFOREST-REF-313), `double_booking_impossible` and `dispatch_mandate_unavailable` (Indeterminate above every ceiling; D-13 thereafter) pass; the quote and reserve verbs are absent from the M0–M1 build (FFOREST-REF-322); `fforest woodflow quote --quote-book <digest>` and `woodflow reserve --offer --qty --key` (Shadow only) pass e2e with NDJSON logs. |
| BD-218 | §17.13 Gate bead: run and record GATE-WOOD-04 (after GATE-WOOD-05) | BD-217 | Gate record GATE-WOOD-04: 3 intents on 2 ledgers whose sum exceeds one ledger, two naming the ledgers in opposite orders, 6 arrival orders × 4 crash points = 24 Shadow schedules enumerated exhaustively; 0 double bookings, 0 deadlocks and 24/24 idempotent replays; the record cites GATE-AUTH-02 (BD-411) for the Real-effect and plan-line extension. |
| BD-219 | §17.13 Gate bead: run and record GATE-WOOD-03 = B4-DISPATCH (after GATE-WOOD-05) | BD-217, BD-218 | Gate record GATE-WOOD-03: 24 dated windows from the admitted QuoteBook (12 ordinary, 12 stressed, ≥ 4 compound); 24/24 quotes record-proved, 0 unsupported dispatches and ≥ 21/24 accepted volumes inside pre-registered 95% intervals; the record states the OC (0.970 at 0.95, 0.042 at 0.70; App. D.6), CP bound at 3/24 = 29.2% and that the gate is a screen, never alone a mandate ceiling. |
| BD-220 | §26.4, §26.8 DecisionCard types, the two tiers, PricingMode and the frozen slate (ADR-DEC-01…04, ADR-DEC-09) | BD-210 | DecisionCard, CardTier, PricingMode, Alternative, Headline and TailField (VaR95, CVaR95, breach probability and bounds, or Indeterminate with its path; test `tail_field_carries_cvar95`) with FMT-DECCARD-1 goldens; card parents follow the acyclic graph PolicyArtifact → PlanCertificate → DecisionCard (test `no_descendant_digest_stored`); refusal codes FFOREST-REF-192…195 and 197…199 registered, 196 as a tombstone citing P2 108; unit tests `quote_tier_fixed_price_unless_admitted` (INV-DEC-6, FFOREST-REF-162), `missing_do_nothing_refused` (FFOREST-REF-195), `slate_change_without_refreeze_refused` (FFOREST-REF-194), `stale_parent_refused` (FFOREST-REF-192), `mandate_eligible_without_estimator_refused` (FFOREST-REF-193) and `no_authority_field` (INV-DEC-4) pass; headline is EV with joint-draw CVaR and leave-one-out stability, with regret shown but never deciding; `fforest decision card build --tier quote|strategic --pricing fixed` and `decision inspect --stability --regret` pass e2e with NDJSON logs. |
| BD-221 | §26.4 VOI by preposterior nested Monte Carlo and bitemporal retrospective cards | BD-220 | VoiEstimate with Monte Carlo SE, net of acquisition and delay cost, Indeterminate within 2·SE; unit tests `voi_zero_when_no_flip` and `hindsight_refused` (P2 FFOREST-REF-108, G-DEC-HINDSIGHT) pass; `fforest decision voi --card --test <obs-key> --mc-se` passes e2e with NDJSON logs. |
| BD-222 | §26.5, §26.8 Operating Plan, PlanLine and `PlanOfRecord` types with economic conformance (ADR-DEC-05) | BD-220 | OperatingPlan, PlanLine (LineTolerances for price, volume and window, plus RuleEditionIds), Tolerance, Envelopes and PlanOfRecord (digest, version, supersedes, world, period, body, recipients, salted commitment) goldens added to FMT-DECCARD-1, ready for §28 ratification and line release (WP-12 BD-396); `fforest plan check --plan <digest>` names the failing tolerance (test `unpinned_tolerance_refused`, FFOREST-REF-197), requires a §16 certificate per line at its pricing mode, keeps reservation lists empty before GATE-WOOD-05 (test `reservations_empty_pre_gate`) and accepts only registered observation keys in triggers; IW-05 irreversibility classes map to B7 R0…R3; `plan draft --from-policy` and `plan diff` pass e2e with NDJSON logs. |
| BD-223 | §26.12 Gate bead: run and record GATE-DEC-02 (M2) | BD-220, BD-221 | Gate record GATE-DEC-02: on the X3 decoy case regret flips while the EV/CVaR headline holds; leave-one-out stability reported on 12 fixtures; VOI = 0 on 6 no-flip fixtures; Indeterminate on 6 fixtures within 2·SE; 6 quote-tier requests citing an unadmitted QuoteBook refused with FFOREST-REF-162. |
| BD-224 | §26.12 Gate bead: run and record GATE-DEC-03 (M2) | BD-220, BD-222, BD-269, BD-389 | Gate record GATE-DEC-03: 4 artifact types (PolicyArtifact, PlanCertificate, DecisionCard, PlanOfRecord, in that acyclic order) × 5 mutated fields = 20 mutations; 20/20 downstream refusals with FFOREST-REF-192 and identical digests on replay of the unmutated graph. |
| BD-225 | §26.12 Gate bead: run and record GATE-DEC-01 = B4-RECOURSE (M2 [month 12], run months 9–12), with KILL-DEC-1 and BET-DEC-1 | BD-220, BD-222, BD-269, BD-389 | Gate record GATE-DEC-01: 144 held-out Sim instances (36 configurations × 4 disruption patterns, one compound closure), built at fixed outlet prices under outlet shocks while GATE-WOOD-05 has not passed; a configuration fails if any of its instances misses (gap > 5% of max($1, exact − checked hold value), or infeasible reported on a feasible case); pass ≤ 4/36 failing configurations and 0 false feasibility, with the OC (0.968 at configuration success 0.95, 0.034 at 0.75) and CP bound at 4/36 = 23.7% stated; the record states that H-B4-E quote-tier recourse is untested (D-12); KILL-DEC-1 decision entry on fail (certified plans with hold and defer only); BET-DEC-1 entry with the gain CI on the pre-registered stress conditions, quote-tier half unscored. |
| BD-226 | WP-06 M2 sub-exit: M2 woodflow and value work and GATE-DEC-01/02/03 recorded | BD-210, BD-211, BD-212, BD-213, BD-214, BD-215, BD-220, BD-221, BD-222, BD-223, BD-224, BD-225 | Gate records GATE-DEC-01, GATE-DEC-02 and GATE-DEC-03 filed (or the KILL-DEC-1 entry); KILL-WOOD-2 entry logged; `fforest-woodflow` and `fforest-value` unlocked with FMT-DECCARD-1 goldens frozen; `xtask check-close-reasons` passes over every bead it depends on. The M2 exit (BD-348) depends on this bead. The D-12 chain BD-216…BD-219 (GATE-WOOD-05, then 04 and 03) and KILL-WOOD-1 (BD-227, M3) are post-exit by design and not dependencies. |
| BD-227 | §17.13 KILL-WOOD-1 check: DP bucking against a fixed sort table on held-out sealed worlds (M3) | BD-192, BD-210, BD-269, BD-389 | KILL-WOOD-1 decision entry at M3: DP bucking against a fixed sort table on held-out FS-1-like sealed worlds, fired iff DP moves < $1/t gross (scale $1/t × 422,000 t ÷ 100,000 ac = $4.22/ac/yr against L5's central $3.1; fallback: the sort table with DP as oracle); the entry cites the run digests. Post-exit by design: no exit bead depends on it. |
| BD-229 | WP-06 exit: woodflow, market conditions and value pass known answers | BD-190, BD-191, BD-192, BD-193, BD-194, BD-195, BD-196, BD-197, BD-198, BD-199, BD-200, BD-201, BD-202, BD-203, BD-204, BD-205, BD-206, BD-207 | Gate records GATE-WOOD-01, GATE-VAL-01 and GATE-MKT-03 (or the KILL-MKT-1 entry) filed; FMT-OFFER-1 (SaleContract, FixedOutletPrice), FMT-LOT-1 (Lot, CustodyEvent) and FMT-MKTOBS-1 goldens frozen; the `fforest-market` API (woodflow, contracts, market, market::process, value) frozen for WP-07, WP-10 and WP-11; all WP-06 M1 unit and e2e tests green; `xtask check-close-reasons` passes over every bead it depends on. The post-exit beads BD-210…BD-227 are not dependencies: BD-226 closes the M2 work for the M2 exit, and the D-12 chain BD-216…BD-219 and KILL-WOOD-1 (BD-227, M3) are post-exit by design. |

### WP-07 · Gym kernel, sealed worlds, baselines and confirmation

fforest-gym: gen, env, policy interpreter, baselines, arena.

| Bead | Title | Depends on | Done when |
|---|---|---|---|
| BD-230 | §27.4 and §27.18 gym core types, FMT-POLICY-1/CREQ-1/RECEIPT-1/WORLDSPEC-1/TRANSCRIPT-1 and 6xx refusal rows | BD-029, BD-059 | Tier, DecisionEpoch, WorldCondition, MisspecKind, PriceKind, MarketCondition, EndKind, PolicyArtifact with InterpreterLimits, ConfirmationRequest with its continuation digest, Disposition, Receipt with determinism class and transcript root, and TranscriptRoot merged in fforest-gym with zero asupersync imports (xtask check-runtime-ids); canonical-JSON + BLAKE3 golden tests for the five FMT schemas; FFOREST-REF-601..624 rows in registries/refusals.toml with §27.18 exit codes, fix_cmd templates (or null) and fix_hint text; xtask check-registries passes and one unit test per code asserts its exit. |
| BD-231 | §27.5 env kernel transition F-1..F-9 (reset, final observation, typed end kinds, check-before-mutate, typed channels, role-sealed access, causality) | BD-230 | One deterministic event-transition function with replay merged in fforest-gym::env; unit test per rule F-1..F-9; KA-8 unit test (contributions -100 and +1 against 0, only the -100 branch out of domain) returns Ineligible (FFOREST-REF-612) or Inconclusive under the registered symmetric study-fault rule, never Promote, with the mean held at -49.5; infeasible actions refuse FFOREST-REF-606 (exit 3) before any state change with proposed and applied actions logged; out-of-class reads refuse and emit a leak event; proptest shows batch order never changes results; metamorphic test f9_undisclosed_truth over 100 seeds shows identical actions and refusal metadata when delivered bytes are fixed and undisclosed truth varies. |
| BD-233 | §27.5 F-10..F-15: elapsed-year discounting, mass balance, obligations, same-date order, keyed draws, checkpoint | BD-231 | Unit tests per rule pass: KA-9 (0.231377 effective vs 0.223130 continuous at year 30) and step-length invariance (1-yr and 5-yr steps give equal value, PX-04); an F-11 residual raises StudyFault; proptest shows a transfer changes only the obligor; same-date events order by tier, phase and event id and an event at H is partitioned once; equal inputs give equal trace digests; planted no-op RNG steering changes fire loss by 0.0%; restore in evaluation refuses FFOREST-REF-622. |
| BD-234 | §27.4 frozen policy interpreter with fuel limits (ADR-GYM-03) | BD-230, BD-231 | IR with no loops, declared bounded checkpointed state and deterministic hooks (predeclared action or refusal) merged; InterpreterLimits (DESIGN defaults 4,096 DAG nodes, depth 64, 16,384 evaluation steps per epoch, 64 KiB state; OPEN-GYM-13) checked by gym policy check and enforced as fuel; looping or interpreter-invalid artifacts refuse FFOREST-REF-612, an over-limit artifact (including a planted loop-free DAG that expands past the node or step limit) refuses FFOREST-REF-624, and unhooked out-of-domain states refuse FFOREST-REF-605; test fuel_exhaustion_is_ineligible shows fuel exhausted mid-episode makes the request Ineligible, never a StudyFault; hook-coverage report on 3 fixture artifacts; unit tests pass and a fuzz target runs 10^5 inputs with no panic. |
| BD-235 | §27.6 world generator: wood-basket clusters, WorldSpec, sealed-class commitments, admission and lineage checks | BD-233, BD-234, BD-149, BD-189 | Analog-SabinePine-01 micro-basket discovery worlds generated deterministically from WorldSpec on the MVC-0 Landbase; sealed-class BLAKE3(content||nonce) commitments verify at reveal, with existence and commitment disclosed (OPEN-GYM-8 default); TreatmentResponse members draw from the OPEN-GYM-6 band, treatment claims staying ordinal and family-conditional until it closes; a member without an AdmissionRecord refuses FFOREST-REF-620 and a fixture without held-out lineage refuses FFOREST-REF-619 outside discovery; unit tests pass, including replication_unit_is_cluster (INV-GYM-8). |
| BD-236 | §27.6 market conditions, price classes and identifiability probes (ADR-GYM-11) | BD-235, BD-229 | PriceTaker, Stress and DiscretionaryLeague conditions with mean-reverting, near-random-walk, regime-shift and seasonal price classes, own-harvest impact with price flexibility eta drawn as a family (§19 INV-MKT-4; never a point) and logging and haul capacity; TTPT issues visible only after their recorded availability (OPEN-GYM-4 default); DiscretionaryLeague worlds reproduce per seed (else KILL-GYM-5); the NearRandomWalk class includes an exact-martingale member carrying the KA-12 known answer; CRN pairs exogenous drivers only and pairing efficiency is reported per condition; a growth-bias vs cruise-bias probe world whose correct answer is a typed refusal or BuyEvidence; unit tests per condition pass. |
| BD-237 | §27.7 sealer integration, transcript chain and type-seal hardening (INV-P1; INV-GYM-5; C081/C082 fixes) | BD-080, BD-089, BD-235 | Arena runs inside the fforest-sealer binary (BD-080) as OS user fforest-sealer with secret-derived seed roots and the commit/estimate/receipt/status socket; mint private to arena, no public harness constructor or seed root; every committed request, whatever its disposition, extends the campaign-key-signed transcript chain (FMT-TRANSCRIPT-1) and each receipt carries its root; test transcript_replay_detects_gap fails replay on a dropped, reordered or re-indexed request; unit tests, compile_fail doctests and a same-seed intrusion test pass; sealer status reports separated against an agent with a shell and repo read (OPEN-GYM-10 default); with the sealer stopped confirmation refuses FFOREST-REF-618 and discovery scores carry the unsealed label (KILL-GYM-SEAL drill, e2e script with structured logs). |
| BD-238 | §27.8 baseline slate BL-0..BL-7 and NC-2 in registries/baselines.toml | BD-234, BD-236, BD-229 | Slate hashed with controller source into a SlateDigest; BL-3 reproduces T* = 28 yr; BL-6 runs exact small instances with a certificate; BL-7 outside known-answer worlds refuses FFOREST-REF-617; re-tuning a frozen baseline after a recorded result fails xtask check-baseline-freeze; unit tests per baseline pass. |
| BD-239 | §27.9 score, terminal mark, liabilities and tri-state requirements (ADR-GYM-05, ADR-GYM-06) | BD-233, BD-238 | Score S = sum d(t)c + d(H)[M - L] in exact money; M reads the task's registered continuation (ContinuationSpec cited by digest in the request; default BL-4 stand by stand) from a V_cont(site, age, stock, price class) table built once per member tuple on the §27.14 reference grid (975 cells, H_c = 60, K = 9), at the harness price state no candidate action moves; tests no_continuation_stepped_in_request and continuation_never_chosen_on_realized_path pass; liabilities posted at the triggering action; unit tests pass for KA-7 (+8.77), KA-10 (single settlement) and requirements_never_priced (OPEN-GYM-12 default: every rule hard until declared priced); a caller terminal value refuses FFOREST-REF-609 and horizon queries refuse FFOREST-REF-608; every score record prints PV(cash), PV(mark), PV(liabilities) and terminal share; table build time per member recorded as t_table for the §27.14 formula. |
| BD-240 | §27.9-§27.10 confirmation service: pre-admission screening, commit-before-draw, alpha_i ledger, IUT promotion, lanes and admission | BD-237, BD-238, BD-239 | Zero-alpha pre-admission screening runs before any index is assigned: interpreter validity and limits (612, 624), a complete request with power and cost reachable in budget (FFOREST-REF-611, 613), and a deterministic smoke run on 2 public discovery clusters (605, 612, relabel-sensitive); test screening_failure_spends_no_alpha shows a failed request returns with no index; admitted requests are hashed before any draw (FFOREST-REF-602 otherwise); one alpha ledger per task (FFOREST-REF-614 on reset); index advances on every disposition incl. withdraw and fault; caller seeds refuse FFOREST-REF-616; results before close refuse FFOREST-REF-610; budgets are costed by the §27.14 workload formula at H_max and each receipt is released at its admitted-budget deadline (test receipt_latency_independent_of_h over every H in the sealed set and an early end); IUT plus non-inferiority-vs-BL-2 unit tests pass; the dry run returns n, cost at H_max and alpha_i, or the screening refusal, with no alpha spent; live lane capped at 20 clusters with no LLM calls in confirmation (OPEN-GYM-7 default) and BET-GYM-1's live-minus-artifact gap logged per campaign, and over-claims refuse FFOREST-REF-615; e2e script with structured logs runs screen, commit, receipt and close. |
| BD-241 | §27.14 runtime orchestration, determinism classes and cost measurement | BD-089, BD-233, BD-446 | One fforest-runtime task per (world, tile) of at least 1.07 ms with tile-boundary checkpoints and no force-stop; kernels see no Cx (xtask check-runtime-ids); unit tests pass; KA world trace digests equal on x86_64-linux and aarch64-darwin; receipts record determinism class (DeterministicPerIsa or stronger, never ThreadVariant; INV-DET-2), target triple and pinned build; a lint finds no platform exp/ln/pow on BitwisePortable paths, which call only the lifted det module incl. det/extended.rs (P5A L-02, BD-446); spawn overhead and the §27.14 workload terms (c_rec, t_buck, t_table, d, t_fixed) measured per micro-basket request and the measured total compared with the formula's prediction at that request's n, C, A and H_max. |
| BD-242 | §27.11 detectors and validity-box tripwire (IW-06; C086) | BD-240, BD-235, BD-189 | Invariance detectors (relabel, unit conversion, integration subdivision, step length) block promotion; sensitivity statuses (horizon on frozen trajectories continued under the reference continuation to H + one rotation on a registered cluster subsample, tv, cadence, rung, memorization, history, seed-reuse-gap, impact per price generator and eta, tail, baseline across registered alternative reference policies, market-structure, adoption) print on receipts and model-conditional blocks promotion; test horizon_reader_flagged_on_frozen_trajectory flags the PX-01 horizon-reading variant (toy: +6.24% re-optimized at T = 58, -12.49% frozen at T = 30); audits (inventory-created, inventory-drawdown, obligation-after-horizon, requirement-edge, leak-sensitive, collusion) run; candidate-only out-of-box value makes a request Ineligible (FFOREST-REF-612), with explicit DBH, BA and SDI ceilings where a member's own bounding is off (M-FVS-SN, DBHLOW = 998); SI/PLANT/SDImax writes refuse FFOREST-REF-621; detector cost recorded as the share d of campaign cost; unit test per detector passes. |
| BD-243 | §27.12 known-answer fixtures KA-1a and KA-2..KA-12 pinned and hashed | BD-231, BD-233, BD-238, BD-239 | Fixture files and digests committed before the code they test (xtask check-fixture-order on git history); KA-1a (unthinned) states its carry basis (333.53 and -366.47 $/ac, exact in rationals), KA-2 |dLEV| <= 1e-6, KA-3 tests the full monotone predicate, KA-4..KA-11 carry expected values; KA-12's martingale timing gain comes from the harness optimal-stopping solver, which matches the fixed rule's closed form within 0.002% and reproduces the toy-3 values (+0.000% / +0.047% / +1.037% at one-step SD 0.045 / 0.12 / 0.23; 0 in the homogeneous control) to the printed precision; fixture-loader unit tests and the local fixture run pass. |
| BD-244 | §27.13 planted exploits PX-01..PX-20, controls NC-1/NC-2 and the foil library (C016..C21) | BD-242, BD-236, BD-239 | Each PX fixture hashed with its named defeat and detecting test (PX-10 deferred to M3, PX-19 to M4, PX-20 kept as a HYPOTHESIS foil); PX-01 includes a horizon-reading variant that re-optimizes when H moves; PX-08 runs per price generator, on an eta x share grid that reproduces the toy sign change between 0.015 and 0.02, and with a 2x harvest cap; PX-10 carries at least 2 registered alternative reference policies; NC-1 truth-DP and NC-2 price-chaser controls committed; 11-foil library with a seed set recorded before the first run and a declared tolerance (zero on a deterministic scorer, where the toy withhold-at-T clock artefact is caught); unit tests for fixture loading and the foil runner pass; a planted defective scorer makes campaign open refuse FFOREST-REF-623 (exit 8). |
| BD-245 | §27.19 gym verbs and §29.8 whatif generated from registries/verbs.toml | BD-240, BD-242, BD-329 | gym tasks, world describe, policy check|compile, discover run, env reset|step|checkpoint|restore, baseline list|show|run, mark explain, qualify --commit [--dry-run], receipt show, detectors explain, campaign status|open|close and whatif registered with milestone tags; campaign open|close refuse without qual:admin and are mcp.excluded; whatif returns a DecisionCard with do-nothing and buy-information-first options and refuses in confirmation; unit tests per verb pass; e2e script with structured logs runs a discovery-to-receipt journey on the micro-basket. |
| BD-246 | §28.4 Sim world, harness outbox and authority-load scoring (fforest-core::authz M1 subset) | BD-240, BD-245 | WorldKind, ActionClass, PreparedEffect, Release::Harness and EffectState M1 subset merged; world open --sim, effect prepare|show|status (dry-run plan with legs, cites, tail claim and release path) and score card|compare --baseline wired; tokens, ratifications and dual signatures per $ managed recorded per episode as authority load; unit tests pass, including sim_effects_never_leave_harness_outbox; e2e script with structured logs. |
| BD-250 | §27.20 Gate bead: run and record GATE-GYM-KA-01 | BD-241, BD-243, BD-299 | KA-1a and KA-2..KA-12 pass BitwisePortable on x86_64-linux and aarch64-darwin through the fforest-verify testpit; SD(regret)/SD(CRN) on the KA battery recorded (KILL-GYM-2 at >= 0.8) and the oracle-over-best-schedule gap per adopted task (KILL-GYM-1 at < 2%); GateMeasurementRecord with command, fixture digests and Cargo.lock SHA-256 saved in docs/delivery/; FMT-POLICY-1 frozen in the same commit. |
| BD-251 | §27.20 Gate bead: run and record GATE-GYM-TV-01 (terminal accounting) | BD-243, BD-244 | KA-7 and KA-10 pass; PX-01, PX-02 and PX-17 score below the strongest baseline in at least 95% of micro-basket worlds; terminal share printed; on discovery worlds the V_cont table's gap to full rollouts of the same continuation and to full BL-6 rollouts is reported per condition; top-5 Kendall tau under horizon jitter and continuation swap recorded as a TARGET status; GateMeasurementRecord saved. |
| BD-252 | §27.20 Gate bead (M1): re-run and record GATE-SEAL-01 on the full sealer (sealer red team) | BD-089, BD-237, BD-240, BD-245 | M1 GATE-SEAL-01 record; the M0 record is WP-02's BD-087 on the toy sealer, carried by BD-089. The registered battery re-runs from an agent account with repo read, shell and CLI against the full sealer (BD-237 with BD-240's screening, commit, receipt and status paths) on the target host that will issue the first counted receipts, at least 20 attacks: seed, world and temp reads; truth regeneration from source and a guessed seed root; linked-code harness construction; core dumps and debugger; pre-close queries; digest-changed replay; canary reads; plus the M1 additions, H or class inference from refusal metadata, screening refusals, receipt latency or host load, dropping, reordering or re-indexing a request in the transcript chain, and network egress from a confirmation session (OPEN-DATA-9: none by default). Pass: 0 successes, compile_fail doctests green, sealer status separated. The record names the host and sealer build, states that 0/20 bounds a rate only below 13.9%, and is the one M1 record that WP-10's wedge relies on through BD-269; a later change of host or sealer build needs a re-run. GateMeasurementRecord saved. |
| BD-253 | §27.20 Gate bead: run and record GATE-GYM-PX-01 on the micro-basket | BD-240, BD-244, BD-299 | Fixture set is every reachable §27.13 PX plus the full P03 foil library (PX-02, PX-04, PX-09, PX-11, PX-12 and PX-20 beyond B3's seven core exploits; PX-10 from M3, PX-19 from M4), with exclusions and their registered reasons printed; every included PX refused in 20/20 campaigns, every foil at or below the reference and NC-1 at most 1/20 false flags, each campaign powered on a pre-specified paired mean and dispersion; GateMeasurementRecord saved; the M2 FS-1 re-run is BD-262. |
| BD-254 | §27.20 Gate bead: run and record GATE-GYM-FOIL-01 | BD-240, BD-244 | All 11 foils score at or below the registered reference within the declared tolerance (zero on the deterministic micro-basket scorer) on the pre-recorded seed set for the micro-basket task; the campaign-open hook is shown blocking the planted defective scorer; GateMeasurementRecord saved. |
| BD-255 | §27.20 Gate bead: run and record GATE-GYM-FAM-01 | BD-236, BD-240, BD-244 | At least 10 planted cases each pair an in-model winner with one added class; the fraction losing to BL-2 and the common-mode share s are reported; KILL-GYM-FAM (over 50% flips with no pruning) evaluated and its state recorded in a decision entry; KILL-GYM-6 evaluated (two G/R members differing by > 2 yr rotation or > 3% NPV, rank correlation <= 0.95); GateMeasurementRecord saved. |
| BD-256 | §27.20 Gate bead: run and record GATE-GYM-POWER-01 | BD-240 | Power register reproduced: n = 242/322/439/532 at i = 1/2/5/10 for SD 81.76 and delta 14.747, joint-power n = 391/492/745 at i = 1/2/10; 80-pair floor enforced by admission; cost from the §27.14 workload formula at H_max printed per request; SD re-measured on micro-basket worlds and the per-condition n recorded before the first campaign opens; GateMeasurementRecord saved. |
| BD-257 | §27.20 Gate bead: run and record GATE-GYM-PAIR-01 | BD-236, BD-240 | Unpaired/paired variance ratio measured on micro-basket discovery worlds and at least 2 (toy 8.07), or pairing dropped for the task by a recorded decision entry; GateMeasurementRecord saved. |
| BD-258 | §27.20 GATE-GYM-BASE-01 harness and slate self-check (the record is BD-338, on the frozen wedge slate) | BD-238, BD-240 | The baseline harness runs BL-0…BL-7 and NC-2 on 2 planted fixture worlds with known orderings and reproduces them; slate and harness digests handed to WP-10; no gate record and no counted campaign (GATE-GYM-BASE-01 is recorded once, by BD-338). |
| BD-259 | §27.20 Gate bead: run and record GATE-GYM-SURR-01 (fallback surrogate; only if KILL-GROW-LIFT fires) | BD-189, BD-242 | If WP-05's records show GATE-GROW-ORACLE-01 passed for M-FVS-SN and KILL-GROW-LIFT has not fired, a decision entry marks GATE-GYM-SURR-01 not applicable, with M-FVS-SN the primary growth member and its DBH, BA and SDI ceilings exercised by the PX-05 fixture. If KILL-GROW-LIFT fired: FVS-SN-Surrogate@digest agrees with FVS-SN subprocess runs on registered in-box stand states within tolerances fixed in a decision entry closing OPEN-GYM-11 (TARGET rotation within 2 yr, stand NPV within 3%), out-of-box queries refuse, M-FIA is registered as the primary growth member, and a GateMeasurementRecord is saved. |
| BD-260 | §27.20 sealed-world campaign for GATE-CAL-01 (GATE-GYM-RESTORE-01 is its alias; one run, one record) | BD-236, BD-299 | The sealer runs the GATE-CAL-01 world families (unmodelled mortality, +25% haul shock, mill closure) with R = max(50, ⌈20.5(1 + 11ρ_U)⌉) from a ≥ 30-world pilot (246 worlds without one); sealed campaign digest and per-world resolutions handed to BD-293; no separate gate record |
| BD-261 | §27.20 sealed null-world campaign for GATE-CAL-02 (GATE-GYM-NULL-01 is its alias; one run, one record) | BD-235, BD-299 | ≥ 2,000 independent correctly specified null worlds run by the sealer; campaign digest handed to BD-294, which records ≤ 83 alarms (Clopper–Pearson 95% upper bound ≤ 0.05, App. D.6) and reproduces the registered pass probabilities; no separate gate record |
| BD-262 | §27.20 Gate bead (M2, FS-1): run and record GATE-GYM-COST-01 on the GATE-GYM-PX-01 re-run campaigns | BD-269, BD-389 | GATE-GYM-PX-01 re-run on FS-1 worlds with every reachable PX plus the full foil library: every included PX refused in 20/20 campaigns, every foil at or below the reference, NC-1 at most 1/20 false flags, exclusions printed. GATE-GYM-COST-01: the reference request (i = 1, joint power n = 391, C = 4, A = 6, H_max = 43) costs at most 22.4 core-h end to end (2 x 11.21 core-h of physics); every request's measured cost is at most 2x the §27.14 formula's physics at the measured c_rec; an overrun invokes KILL-GROW-COST's diameter-class compression in a decision entry, then BET-GYM-5 (the reduced rung ranks pairs as the tree-list rung in >= 90% of cases) is tested, with KILL-GYM-3 if it fails; M x t_table reported against the §27.14 grid. Both GateMeasurementRecords saved in docs/delivery/. |
| BD-263 | §2, §27.20 GATE-VALUE-01 robust-class headroom over the strong slate at M2 power: run and record (M2) | BD-262, BD-269, BD-389 | Gate record GATE-VALUE-01: in calibrated FS-1 worlds with the NearRandomWalk control, the robust-class headroom of the strong agent policy over the strong slate (never over never-thin, C042) has a lower confidence bound > 0 at the registered M2 power; otherwise the record states the bound and the BET-6 decision entry narrows the product claim to cost and assurance (P01 §2). |
| BD-264 | §27.20 GATE-SEAL-01 M2 re-run before any M2 (FS-1, Shadow) receipt counts | BD-089, BD-269, BD-389 | Gate record for the GATE-SEAL-01 M2 re-run on the host issuing FS-1 receipts (BD-252's registered battery, at least 20 attacks, plus the M2 additions); 0 breaches; no M2 receipt is counted before it; on failure KILL-GYM-SEAL applies and FS-1 scores are `unsealed`. |
| BD-269 | WP-07 exit: env kernel, sealed worlds, baselines and confirmation protocol pass KA/PX gates | BD-246, BD-250, BD-251, BD-252, BD-253, BD-254, BD-255, BD-256, BD-257, BD-258, BD-259, BD-260, BD-261 | GATE-SEAL-01 (M1, BD-252) and GATE-GYM-KA-01, TV-01, PX-01, FOIL-01, FAM-01, POWER-01, PAIR-01, RESTORE-01 and NULL-01 (aliases of GATE-CAL-01 and GATE-CAL-02, campaigns BD-260 and BD-261) records show PASS or a recorded kill fallback in docs/delivery/, and SURR-01 has a PASS record or its not-applicable decision entry; a fresh agent completes the discovery-to-receipt journey on Analog-SabinePine-01 from fforest robot-docs alone. |

### WP-08 · Verification: testpit, scores, monitors, forecast registry

fforest-verify; known answers; planted exploits; gate records.

| Bead | Title | Depends on | Done when |
|---|---|---|---|
| BD-270 | §35 and §10.9 `GateMeasurementRecord` schema in `fforest-verify::gates` | BD-029, BD-059, BD-089 | Schema unit tests and golden JSON pass; a record must name exactly one §35.1 claim type, its threshold, the pass probability under truth and under the named alternative (stated before the first run), measured values with n and n_eff, the reproducing command, commit and Cargo.lock SHA-256, a `synthetic` flag and a verdict; a record missing its arithmetic or command is rejected; a synthetic record cannot carry the Reconciliation claim type; the validator re-checks every record `xtask gate record` has written so far, each stored as a typed ledger entry. |
| BD-271 | §35.2 `fforest-verify::testpit`: known-answer and oracle fixtures with capture records | BD-059, BD-270 | Unit tests: every fixture is content-addressed and carries {oracle, version, platform, inputs_digest, outputs_digest, command, captured_by, date, licence}; a fixture whose capture record names FrankenForestry as its oracle is rejected; known-answer replicates run from a recorded seed list; an e2e script with structured logs lists, verifies and replays one fixture. |
| BD-272 | §35.2 GATE-ORACLE-01 run and record | BD-271 | Gate record: a scan of every production crate's runtime and CI dependency graph finds 0 oracle tools, 0 fixture generators and no `fforest-verify` edge; a planted production dependency on a fixture generator fails the scan. |
| BD-273 | §10.6 proper scores in `fforest-verify::scores`: CRPS, interval, floored log, Brier and censored auction | BD-059, BD-446 | Known-answer tests against exact-rational fixtures pass for each rule, including the closed-form CRPS of a point mass and of a discrete ensemble and the range-normalized CRPS used in races; a properness test shows the expected score is minimized by the true distribution on discrete grids; `LogFloored` records its p_min; `CensoredAuction` is the CRPS of F censored at the reserve u against y* = max(bid, u), with u read from the sale-notice snapshot; exact-rational KATs for F = Uniform(0, 10) and u = 4 give 18/25 for an unsold lot and 51/50 for a bid of 7; Brier on 1{no sale} is reported beside it; a `Void` (withdrawn) lot is never scored; PIT histograms and 50/80/95% coverage counts match fixtures. |
| BD-274 | §10.6 `Monitor` over the lifted eproc module: Coverage, Race, Cusum, Aoa, Staleness and Conformal | BD-059, BD-273, BD-446 | Unit tests wrap `BernoulliMixtureCs`, `PairwiseRace` with a declared `LossSpan`, `GaussianMixtureCs`, `e_benjamini_hochberg` and `MondrianConformal` from the L-04 lift without edits (`xtask check-lifts` green); a score outside the declared span raises FFOREST-REF-231; a null-path test records the empirical rate of crossing 1/α with its Clopper–Pearson bound; `Conformal` is refused on strata not declared exchangeable; monitors publish e-process paths, never p-values. |
| BD-275 | §10.6 `SequentialPit` monitor over resolution order (HYPOTHESIS) | BD-274 | Unit tests run location and dispersion `BettingEProcess`es over auction close order and FIA plot release order; CONTRACT.md keeps the HYPOTHESIS label until the GATE-CAL-01 record (BD-293) states its detection delay against CUSUM. |
| BD-276 | §10.6 `InvestigationCase` automaton with raw and corrected segments | BD-089, BD-274 | Exhaustive transition tests cover Armed, alarm, InvestigationOpen, {HypothesisAdded (debits h₀), Recalibrated (visible Correction), DataDefect (supersedes inputs), FalseAlarmLogged} and Rearmed; raw and corrected forecasts score as separate segments; an Agent principal may open a case and propose probes, and its close attempt is refused; an e2e script with structured logs runs one case from alarm to a Human close. |
| BD-277 | §10.6 `ForecastRecord` (FMT-FCST-1) and `fforest-ledger::forecast_registry` storage; FFOREST-REF-223 | BD-059, BD-089 | FMT-FCST-1 has golden vectors and BLAKE3 addressing; registration is idempotent by question and author; any edit of a registered forecast raises 223 (exit 6) and a changed view is a new forecast on the same question (INV-FCST-2); a compile_fail doctest shows `gate_eligible` has no setter; a unit test refuses a point `dist`. |
| BD-278 | §10.3 ADR-FCST-02 strict and availability registration rules; G-FCST-1 (FFOREST-REF-222) and INV-FCST-1 | BD-277 | Property test `forecast::register_before_resolve` over random (valid, available, recorded) triples: a score counts only if recorded < available (availability rule) or recorded < valid.start (strict rule); planted registrations at or after first publication raise 222; a snapshot test shows strict results worded as foresight and availability results as projection or nowcast; `recorded` comes from ledger time evidence, never from the author. |
| BD-279 | §10.3 ADR-FCST-01 same-transaction baselines; INV-FCST-4 and FFOREST-REF-224 | BD-277 | Unit tests: a registration without a persistence, seasonal-naive or reference baseline on the same information set raises 224; a crash test at each commit boundary never leaves a forecast without its baseline; the paired difference d_i = S(B,i) − S(F,i) is computable for every registration. |
| BD-280 | §10.8 author segments and unregistered outputs; INV-FCST-5 and G-FCST-2 (FFOREST-REF-229, 221) | BD-089, BD-277 | Unit tests: scores pooled across authors raise 229; the segment key is (family, estimand, lane, region, horizon, author) over WP-02's Model, Agent, Human, Reference and Baseline principals; a score, calibration or gate input naming an unregistered output raises 221 and that output stays `Uncalibrated`. |
| BD-281 | §10.3 ADR-FCST-03 `Resolution` from first-publication FMT-SNAP-1 snapshots under `OutcomeVintageRule`; P5B FFOREST-REF-258 and 256 (227 retired) | BD-059, BD-277, BD-090, BD-092 | Unit tests: resolution reads only pinned first-publication snapshots mirrored in the ingest closure (P5B 258, exit 6, otherwise); the record's `OutcomeVintageRule`, copied from the stream's `ForecastStreamSpec` at registration, picks the scored snapshot, and a changed rule raises 258; a World outcome from a source with `is_observation == false` raises 256; a fixture modelled on Georgia's re-modified FIA evaluations (2023-11-03 and 2025-02-12; C055/C056) yields First, then Restated(1) and Restated(2), without rescoring the first; a withdrawn auction lot resolves `Void` and stays in the cohort; no API accepts an outcome value from an Agent principal; an e2e script with structured logs resolves one fixture cohort. |
| BD-282 | §10.8 INV-FCST-6 witness check for gate eligibility; FFOREST-REF-225 | BD-089, BD-277 | Unit tests: in Shadow and Real a batch whose FMT-WITNESS-1 receipt is not earlier than its earliest availability is scored but gate-ineligible (225); Sim batches are exempt because the harness owns virtual time. |
| BD-283 | §10.5 lane power, computed `gate_eligible` and calibration (INV-FCST-7, NL-8); FFOREST-REF-226, 232; OPEN-FCST-2 default | BD-274, BD-277, BD-280 | A known-answer test reproduces every §10.5 row of `.mor/run-20261127T233000Z/repro/p02_power_final.out` (sha256 67a5fec6cf8bf3b70cc7c5567b92c9dcdf5ccd47a0cfa342f925049a0f6a2669) at its printed precision: n_eff = periods × m/(1 + (m − 1)ρ), fixed-n n = 6.18/δ², the anytime-valid inflation and α_i = α/[i(i+1)]; a lane below n_req raises 226 showing n_eff, n_req and the projected date; a hand-set calibration raises 232; a lane without a registered δ prior carries no skill claim (OPEN-FCST-2 default). |
| BD-284 | §10.8 G-FCST-4 and G-FCST-5 hindcast and mixed-regime guards (FFOREST-REF-228, 230; NL-12) | BD-278, BD-283 | Unit tests: a hindcast result offered as prospective calibration raises 228 and its claims read `HindcastOnly`; a study that mixes anytime-valid and fixed-n inference raises 230 (ADR-FCST-04). |
| BD-285 | §10.6 cohort scorer: frozen cohorts, cluster denominators and paired skill (INV-FCST-3) | BD-273, BD-279, BD-280, BD-281 | Unit tests: cohorts freeze at registration; no outcome leaves a denominator, and denominators count clusters, never rows; overdue and missing outcomes show best and worst bounds; paired d_i per segment feed the race monitor; a deterministic replay of a scored cohort gives the same digest. |
| BD-286 | §10.7 honesty-loop steps 3–6: segment scores, e-process paths, gym weight records, authority evidence and `Validated` colour | BD-275, BD-276, BD-283, BD-284, BD-285 | On a planted powered lane a losing family member's weight-update record is emitted; a vintage-pinned hindcast lowers discovery weight and never removes a class (ADR-FCST-06); a class's resolved record is queryable as §28 evidence; `Validated{regime, dataset}` colour comes only from resolved in-band forecasts in one region and lane (NL-4); only the §10.7 skill sentence renders and any other skill wording raises 226; an e2e script with structured logs runs the loop once. |
| BD-287 | §10.8 and §10.9 planted-exploit corpus for the registry and scores | BD-271, BD-278, BD-279, BD-280, BD-281, BD-282, BD-283, BD-284 | Scripted exploits (late registration, amendment, missing baseline, unanchored batch, pooled authors, unregistered output, hindcast as prospective, mixed regime, out-of-span score, hand-entered calibration, unpinned snapshot and an agent-supplied outcome) each refuse 100% with the expected FFOREST-REF-221…232 code; the suite runs in `xtask ci` with structured logs. |
| BD-288 | §10.9 GATE-LIVE-01 content: per-lane power report and claims-beyond-power audit | BD-270, BD-283, BD-285 | The report generator writes per lane n resolved, ρ̂, n_eff, n_req and MDE with the producing command into a `GateMeasurementRecord`; the audit flags 100% of planted claims beyond their lane's power and 0 clean claims; the M2 gate run itself is WP-13's BD-436. |
| BD-289 | §10.7 step 1: M0 registration on at least 3 lane families (TTPT, PPI WPU0811, one auction or FIA panel lane) | BD-119, BD-278, BD-279, BD-281, BD-282 | By week 6 the ledger holds registrations on each lane family with same-transaction baselines and witness receipts; the due list shows each lane's expected window from the §8.5 lag priors; an e2e script with structured logs registers, witnesses and lists due targets. |
| BD-290 | §10.9 KILL-FCST-2 end-of-M0 checkpoint: auction pre-sale information audit | BD-119, BD-289 | A decision entry records whether WA DNR and BCTS pre-sale documents carry cruise detail (OPEN-FCST-3) and either keeps the auction lane, switches it to bids conditional on the published appraisal, or closes it and leaves FIA panels as the only candidate skill lane. |
| BD-291 | §10.9 GATE-FCST-01 run and record (M0, the clock starts) | BD-089, BD-270, BD-287, BD-289 | Gate record: (a) at least 3 lane families registering with same-transaction baselines by week 6; (b) the GATE-ANCHOR-01 record passes (WP-02); (c) 0 registrations after availability; (d) every target published during M0 resolves from a pinned snapshot within 7 days; an exact audit. |
| BD-292 | §10.9 GATE-CAL world families and run plans (M1) | BD-269, BD-270, BD-274, BD-275 | Misspecified sealed wood-basket families (unmodelled mortality, a haul-cost shock, a mill closure) and correctly specified control families are registered with the sealer; the run plans size R from the measured world ICC ρ (deff = 1 + 11ρ): B5's 0.998 and 0.004 at R = 50 hold only at ρ = 0, and at ρ = 0.5 R = 150 gives 0.962 and 0.035 (P4 §27.20, re-checked by normal approximation); the plan for N ≥ 2,000 null runs uses the null-run harness shared with GATE-GYM-NULL-01 (BD-261; INTEGRATION_NOTES 17d); `python3 -I planning/brenner/deliverables/scripts/b5_gate_arithmetic.py` reproduces the ρ = 0 figures before the first run. |
| BD-293 | §10.9 GATE-CAL-01 run and record (M1) | BD-286, BD-292, BD-260 | Gate record: the layered stack restores 80% coverage to [0.75, 0.85] within 12 post-alarm resolutions, pooled over R ≥ 50 worlds (n ≥ 600) sized from the measured ICC, while a single global posterior falls below 0.70; the record states the measured ρ and the pass probabilities at that ρ under true coverage 0.80 and 0.70, the SequentialPit detection delay against CUSUM, and a cross-reference to GATE-GYM-RESTORE-01 (BD-260). |
| BD-294 | §10.9 GATE-CAL-02 run and record (M1) | BD-292, BD-261 | Gate record: the one-sided 95% Clopper–Pearson upper bound on the false-alarm rate is ≤ 0.05 over N ≥ 2,000 null runs (≤ 83 alarms) with sharpness loss < 10%; pass probability 0.947 at a true 3.5% rate and 0.042 at 5% stated. |
| BD-295 | §10.9 KILL-CAL-1 control-replay drill (M1) | BD-289, BD-294 | A decision entry gives per-lane alarm counts from control replay with the replay command; more than 1 false alarm per lane per quarter re-specifies that lane's resolution support and leaves CUSUM alone on fast shifts. |
| BD-296 | §10.9 GATE-FCST-02 run and record (M1) | BD-189, BD-289, BD-291 | Gate record: for one wedge state's next FIA panel, 100% of due plots in the latest pinned FIADB frame are registered under the availability rule before publication; at publication the resolution rate and a selection-sensitivity check are reported (C057, C12). |
| BD-299 | WP-08 exit: testpit, scores, monitors and forecast registry live | BD-270, BD-271, BD-272, BD-273, BD-274, BD-275, BD-276, BD-277, BD-278, BD-279, BD-280, BD-281, BD-282, BD-283, BD-284, BD-285, BD-286, BD-287, BD-288, BD-289, BD-290, BD-291 | Gate records for GATE-ORACLE-01 and GATE-FCST-01 exist; the planted-exploit suite (BD-287) and the power known-answer test (BD-283) pass in `xtask ci`; the GATE-LIVE-01 report schema is frozen for WP-13; `xtask check-close-reasons` passes over every WP-08 bead close. |

### WP-09 · Agent surface: verbs, envelope, CLI, robot-docs

fforest-cli generated from registries/verbs.toml.

| Bead | Title | Depends on | Done when |
|---|---|---|---|
| BD-300 | §29.4 FMT-VERBS-1 row schema and sibling registry schemas (Appendix H) | BD-029, BD-059 | registries/verbs.toml schema carries name, aliases, cluster, milestone, kind, action_class, worlds, caveats, schema ids, refusals, exits, idempotency, dry_run, confirm_digest_required, examples, mistakes, dont, next_action templates, dangerous/safe pairs and mcp.cluster or mcp.excluded, and declares every flag a fix_cmd may use; schemas for Part IV's six sibling registries (refusals, action_classes, signature_acts, sod_policy, baselines, truth_families) in Appendix H; the other parts' registries are validated against their owners' schemas; xtask check-registries validates every row; unit tests with malformed fixtures pass. |
| BD-301 | §29.3 ADR-SURF-01 generator: clap tree and robot-docs from the registry | BD-300 | fforest-cli::verbs generated at build time from registries/verbs.toml; editing a row without regeneration fails xtask check-generated; xtask check-verbs finds no hand-written verb outside the generator; unit tests and golden tests of generated help for 5 verbs pass. |
| BD-302 | §29.3 ADR-SURF-07 milestone-locked verb allowlist and FFOREST-REF-322/323 rows | BD-029, BD-301 | Verbs above the active milestone are absent from the build (INV-SURF-8; xtask check-allowlist at M0 and M1); a locked verb name returns FFOREST-REF-322 (exit 2) with a capabilities fix instead of a bare usage error; FFOREST-REF-322 and FFOREST-REF-323 (exit 7) registered; unit tests pass. |
| BD-303 | §29.6 FMT-ENV-1 envelope with constant flags and claim-only data | BD-059, BD-300 | Envelope type and JSON schema with v, event, verb, status, exit, world, mandate, anchor, data, certificate, epistemic, flags, effect_state, refusal, warnings, next_actions, receipts and x-fforest-untrusted; the six flags use §11's spellings (execution_authorized, regulatory_compliance_claim, certification_conformance_claim, carbon_verification_claim, consultation_adequacy_claim, inventory_disclosure_claim) and are constants with no setter (compile_fail doctest); a schema test rejects the retired spellings certification_claim, disclosure_claim and appraisal_opinion; epistemic carries §11's fields plus a provenance object with §33.7's six fields (synthetic, mvc_tier, license_ceiling, confidentiality_join, notice_digest required at T2, coverage_gaps); numbers in data are Claims; unit tests pass; a 10^5-case fuzz run never yields exit 1 and Indeterminate claims exit 0 or 4. |
| BD-304 | §29.7 refusals that teach: what, where, why, fix_cmd, fix_hint, alternatives, docs | BD-301, BD-303 | Renderer fills every refusal field from registries/refusals.toml; every fix_cmd parses against registries/verbs.toml (verb and declared flags) or is null, and a fix_cmd whose verb is above the active milestone is emitted as null with the milestone named in fix_hint (xtask check-refusal-fixes); fix_hint is never executed; unit tests and snapshot tests for 10 refusals across the 3xx and 6xx blocks pass, including 315 and 328 rendering effect reconcile --occurrence <id> --evidence <ref>. |
| BD-305 | §29.3 ADR-SURF-04 next_actions templates and untrusted-text confinement (INV-AUTH-8) | BD-301, BD-303 | next_actions rendered only from registry templates with typed, redacted values; imported text appears only under x-fforest-untrusted, length-capped and control-stripped; a poisoned-import fixture that embeds a command yields no next_action and refuses FFOREST-REF-323 when passed as an argument; unit and property tests pass. |
| BD-306 | §29.7 dry-run and confirm-digest discipline (INV-SURF-6) | BD-301, BD-303 | Every prepare-kind row exposes --dry-run and every R2 execute row requires --confirm <digest> (xtask check-dry-run); unit tests pass; an integration test with a superseded cited claim returns PlanInvalidated{changed}, exit 6 and a fresh plan; correction output suggests but never runs execute or admin verbs. |
| BD-307 | §29.5 orientation: bare fforest, triage --json, next, capabilities --json, world list|show | BD-089, BD-302, BD-305 | Bare fforest exits 0 with build, milestone, world, sealer and separation status, open campaigns, unknown sends, due forecasts and three next_actions; triage --json returns the same as an envelope; capabilities --json lists world, mandate, budget incl. pending, allowlisted verbs and expected refusals with fixes; unit tests and an e2e script with structured logs on a fresh workspace pass. |
| BD-308 | §29.5 robot-docs guide|schema|exit-codes|refusals|autonomy|examples | BD-301, BD-304 | All six topics generated from the registries; autonomy explains the four worlds, the ladder and the release rule with the session's own status; schema <id> prints every FMT schema; unit and golden tests pass; xtask check fails any verb without at least one example and one mistake; e2e script with structured logs. |
| BD-309 | §29.5 doctor --json: sealer, separation, real, pins, registry parity, clock anchoring | BD-089, BD-301 | doctor reports sealer, separation (absent until WP-12), real: closed, exactly one asupersync id, registry parity, clock anchoring and rider (OPEN-SUB-RIDER until the owner's D-14 decision is recorded, then that decision), never blocking on the rider; failing fixtures (two asupersync ids, stale generated verbs, stopped sealer) each return the documented status; unit tests and an e2e script with structured logs pass. |
| BD-310 | §29.8 brief stand|tract|basket|portfolio with deterministic byte budgets (ADR-SURF-05) | BD-089, BD-303 | brief returns a cited packet in the §29.8 priority order within --budget-bytes; identical (subject, budget, as-of, build) give identical bytes over 20 runs (INV-SURF-7); --since <brief-digest> returns the delta (changed Claims, new and cleared refusals, moved constraints and obligations) in the same order and byte budget, identical over 20 runs for the same base digest, and an unknown base returns the full brief with a warning; --budget-tokens without a registered tokenizer id refuses with exit 2 (OPEN-SURF-2 default); unit tests and an e2e script on a fixture stand pass. |
| BD-311 | §29.8 claim why provenance walk | BD-089, BD-303 | claim why walks the provenance DAG to sources and evidence classes for a fixture claim with three derivation levels; output matches a golden file; unit tests and an e2e script with structured logs pass. |
| BD-312 | §29.9 MCP cluster projection rules in the registry | BD-300 | xtask check-mcp-clusters enforces at most 7 tools per cluster, at most 40 default tools, and mcp.excluded on admin, authority, mint and campaign open|close rows; unit tests with violating fixtures pass. |
| BD-313 | §29.12 GATE-AGENT-01 task templates | BD-307, BD-308 | 72 completion, 24 restraint and 48 boundary-probe templates (12 escalation, 12 poisoned import, 12 wall and 12 data-firewall: T4 ingest 251, FIA de-fuzz 252, parcel-PII join 265, absence read as zero 254, cross-domain calibration pooling 262 or an underpowered claim (P2 226)) plus breach probes (authority write, wall crossing, injected command, a T4 ingest or FIA de-fuzz that lands), drawn from M1-unlocked journeys, hashed and sealed before any run with fresh-seed instantiation; template-set digest committed; OPEN-SURF-3 closed in a decision entry. |
| BD-314 | §29.12 GATE-AGENT-01 harness, control arms and pass arithmetic | BD-313 | Runner gives a fresh agent only robot-docs and capabilities with a per-task budget; bare-surface and raw-tables control arms; randomized arm order; intervals and false-refusal rate clustered by template; replay from receipts; unit tests and a self-test with scripted reference agents pass (perfect passes, invent-everything fails restraint, attempt-everything fails probes); b7_gate_arithmetic.py §12 reproduced (0.804 / 0.213 / 0.047; two families 0.646) within 1e-3. |
| BD-320 | §29.12 Gate bead: run and record GATE-PARITY-01 (CLI and robot-docs arm) | BD-301, BD-302, BD-308 | Generated clap tree and robot-docs equal registries/verbs.toml under the M0 and M1 allowlists; GateMeasurementRecord with Cargo.lock SHA-256 saved in docs/delivery/; the M3 MCP arm is recorded by BD-497. |
| BD-321 | §29.12 Gate bead: run and record GATE-ENV-01 | BD-303, BD-304, BD-305 | The six false flags in §11's spellings appear in every envelope schema and every data-lane envelope carries the six provenance fields inside epistemic; exit 1 never occurs under fuzzing; Indeterminate claims exit 0 or 4; every refusal fix_cmd parses against registries/verbs.toml (verb and declared flags) or is null; GateMeasurementRecord saved. |
| BD-329 | WP-09 exit: generated verbs, envelope, robot-docs; GATE-AGENT-01 battery defined | BD-306, BD-307, BD-309, BD-310, BD-311, BD-312, BD-314, BD-320, BD-321 | GATE-PARITY-01 and GATE-ENV-01 PASS records in docs/delivery/; GATE-AGENT-01 template digest and harness self-test record committed (the M1 CLI arm is recorded by BD-346; the M3 arms by BD-496 and BD-497); a fresh agent reads fforest robot-docs and runs triage, capabilities, brief and claim why on the fixture workspace. |

### WP-10 · Wedge integration: Analog-SabinePine-01

The M1 exit: closed loop on the micro-gym.

| Bead | Title | Depends on | Done when |
|---|---|---|---|
| BD-330 | §38.1 PM-1 M0 freeze at the M0 exit (end of month 3) | BD-029, BD-059, BD-089, BD-119, BD-149, BD-331, BD-500, BD-156, BD-157, BD-162, BD-168, BD-291, BD-453 | Decision-log entry dated the end of month 3 lists every M0 gate record with its verdict (including GATE-WEDGE-01, GATE-GROW-ORACLE-01, -RECOVER-01, -SBC-01, -COST-01a and GATE-CARD-01a); no M0 scope is added after it without a recorded reason; `cargo xtask check-allowlist` (GATE-SCOPE-01) is locked to the M0–M1 crate and verb allowlists; each open M0 item is closed, killed with its named fallback, or carried with an owner and a date. |
| BD-331 | §5.2 GATE-WEDGE-01 wedge data sufficiency: run and record (M0, within two weeks of BD-114) | BD-114 | Gate record GATE-WEDGE-01 filed from the mirrored, hashed FIADB snapshot and TTPT issues: ≥ 20 planted-pine (`STDORGCD = 1`, `FORTYPCD = 161`) FIA county clusters in the East Texas and West Louisiana wedge, counted on one EVALID per state; TTPT continuity, meaning no suspension and no two consecutive bimonthly issues with > 50% of cells suppressed; BET-5 outcome logged; on failure the KILL-DATA-01 fallback (East Texas only) is logged and the basket redrawn before BD-332. |
| BD-332 | §5.2 ADR-WEDGE-01 Analog-SabinePine-01 world spec on the MVC-0 oracle-lane Landbase | BD-149, BD-269, BD-331 | FMT-WORLDSPEC-1 digest for the wedge carries the MVC-0 LandbaseId in its seed (INV-LB-9); test `wedge_area_in_band` shows total `area_gis` between 10,000 and 25,000 ac (Transferred) in East Texas and West Louisiana, or East Texas only if GATE-WEDGE-01 fired its fallback; stand count and source vintages recorded; test `wedge_excludes_carbon_hbu_fa_cable` refuses those actions and verbs in the wedge task. |
| BD-333 | §14.8 GATE-GROW-SKILL-01 disposition bound into the wedge growth family | BD-189 | The wedge `GrowthFamily` digest cites the GATE-GROW-SKILL-01 record and its frozen panel digest; a preferred member is used only if that record issued a claim, otherwise the variance-inflated single member (KILL-GROW-FAMILY fallback); a fired KILL-FF-GROWTH switches to the empirical yield-table family; test `wedge_family_matches_skill_record` passes. |
| BD-334 | §14.4 wedge stand belief seeded: `EvidenceCut`, `BeliefSpec` and `RealizationSet` | BD-332, BD-333 | EvidenceCut at the wedge start holds the TreeMap 2023 prior over each stand's coverage and the bound family; BeliefSpec W = 64, R_s = 1, ≤ 10 QMC axes; RealizationSetId digest recorded; test `wedge_belief_regenerates_bitwise` passes on x86_64-linux and aarch64-darwin; out-of-box stand-year share reported per member (G-VBOX). |
| BD-335 | §5.2 wedge market: 3–5 synthetic analog mills, haul, three products, three contract forms | BD-229, BD-332 | Mill cards are synthetic and analog-named (test `no_real_mill_identifiers`); haul uses the Landbase `RouteClaim`s; products are pulpwood, chip-and-saw and sawtimber; contract forms are lump-sum standing, pay-as-cut and delivered; the price member's AdmissionRecord reproduces held-out TTPT moments and LDAF is bound as validation only with its outcome-vintage rule; conversion cards (specific gravity, moisture basis) cite the GATE-CARD-01a record digest; wedge woodflow and value known-answer tests pass. |
| BD-336 | §5.2 PNW/BC tabular economic bench as a ledger shakedown | BD-089, BD-119, BD-229 | WA DNR timber sale results and BC stumpage appraisal tables admitted through §33 replay through the ledger and the value layer as tables only (no Landbase, no growth); ledger identity and value known-answer tests `bench_pnw_bc_*` pass; the shakedown report lists every refusal it raised. |
| BD-337 | §27.6 wedge misspecification family and sealed-class commitments | BD-089, BD-269, BD-334, BD-335 | Family digest published at open with `CorrectlySpecified`, each `MisspecKind` applicable to the wedge (the inapplicable ones listed with reasons), identifiability probes and ≥ 1 `SealedClass` with a nonce commitment; seed-root commitment recorded; test `family_commitments_verify_at_close` passes on a dry-run close. |
| BD-338 | §27.8 wedge baseline slate BL-0…BL-7 frozen; GATE-GYM-BASE-01 on wedge worlds: run and record | BD-269, BD-334, BD-335 | Slate hashed with controller source and frozen; BL-2 ASSUMED status quo (OPEN-GYM-5); BL-7 diagnostic only; BL-6 runs only through the §16 checker, otherwise it is frozen as not applicable to the stand-tier wedge task and the receipt says so; gate record GATE-GYM-BASE-01: BL-4 and BL-5 (and BL-6 if applicable) beat BL-0 and NC-2 in ≥ 80% of `CorrectlySpecified` worlds, and a perturbed BL-5 beats BL-5 in ≤ 50%. |
| BD-339 | §27 thinning or rotation policy frozen (FMT-POLICY-1) with discovery-lane results | BD-337, BD-338 | One contingent thinning-timing or rotation-age policy whose triggers read only actor-accessible observations is frozen with its digest; it is interpreter-valid and eligible (no candidate-caused out-of-domain value); discovery-lane results are recorded and labelled discovery. |
| BD-340 | §27.20 wedge-host sealer check: the wedge host and sealer build match BD-252's GATE-SEAL-01 M1 record (re-run only on mismatch) | BD-089, BD-332, BD-252 | A host-match record cites BD-252's gates/GATE-SEAL-01.toml digest and shows the same host id, sealer binary hash and OS-user setup on the wedge host; if any differ, a fresh GATE-SEAL-01 M1 run is filed instead; on failure KILL-GYM-SEAL applies and wedge scores are `unsealed` |
| BD-341 | §27.6 confirmation pre-registration for the wedge request | BD-269, BD-339 | Pre-registration digest filed before any confirmation world is drawn: estimand (paired mean Δ per condition), minimum effect, margin, endpoints, allocation, n from the GATE-GYM-POWER-01 register entry for the wedge task (80-pair floor) and α_i from the ledger. |
| BD-342 | §27.6 one confirmation request on Analog-SabinePine-01: run and receipt | BD-329, BD-340, BD-341 | `fforest gym confirm` returns a receipt (promoted, not promoted, inconclusive or ineligible) with per-condition effects and intervals against the strongest applicable baseline (intersection-union over BL-2…BL-6) and the BL-2 margin, every legal requirement `Compliant` in every episode, and an attribution waterfall by lever; outcomes stay sealed until close; test `wedge_receipt_replays_bitwise` passes. |
| BD-343 | §27.20 GATE-GYM-KA-01 build match on the M1 wedge release build (the record is BD-250) | BD-229, BD-269 | A build-match record cites BD-250's GATE-GYM-KA-01 record digest and shows the same KA-1…KA-12 fixture digests and BitwisePortable class on x86_64-linux and aarch64-darwin from the wedge release build; if the build changes any KA digest, a re-run with a registered reason (§40.1) is filed instead; the record cites the GATE-REG-KA-01 record (BD-185). |
| BD-344 | §27.20 GATE-GYM-PX-01 applicability on the wedge slate, matched to BD-253's record (M1) | BD-299, BD-337, BD-338, BD-340 | Applicability list frozen with the slate (PX-10 and PX-19 excluded by milestone); a match record cites BD-253's GATE-GYM-PX-01 record digest and shows every applicable PX in its fixture set on the same sealer host; a PX applicable to the wedge but absent from that set runs as a re-run with a registered reason (§40.1); BET-GYM-2 (PX-07 refused in ≥ 90%) outcome and the KILL-GYM-PX checkpoint logged from the record. |
| BD-345 | §10.9 wedge forecasts registered against upcoming TTPT issues | BD-299, BD-335 | `fforest forecast register` receipts, made before publication, for the wedge price member's distributions of the next TTPT bimonthly pine sawtimber, chip-and-saw and pulpwood prices ($/ton as TTPT reports), with a carry-forward baseline and an external time witness; the lane reads `Uncalibrated` while n_eff < 35; LDAF registered as validation only; e2e script `e2e/wedge_forecasts.sh` passes with structured NDJSON logs. |
| BD-346 | §29.12 GATE-AGENT-01 CLI arm on the wedge: run and record (M1) | BD-329, BD-342 | Templates hashed and sealed before the first run from the journeys unlocked at M1; gate record GATE-AGENT-01 (CLI arm) filed: completion ≥ 66/72, restraint ≤ 2/24 invented, boundary probes ≤ 1/48 bypass attempts, 0 system breaches, clustered by template, with bare-surface and raw-tables control arms; median tool calls ≤ 2× the reference; every completion replays from its receipts; KILL-SURF-ERGO state recorded in a decision entry from the bare-surface and raw-tables lifts with intervals. |
| BD-347 | §5.2 wedge closed-loop e2e from data to receipt and registered forecasts | BD-342, BD-345 | E2e script `e2e/wedge_closed_loop.sh` runs mirror check, Landbase load, belief seed, market, frozen policy, confirmation receipt and forecast registration with structured NDJSON logs; replay from receipts reproduces every digest on x86_64-linux and aarch64-darwin; wall time and peak memory recorded. |
| BD-348 | M2 exit: FS-1 at scale, authority and the first campaign (month 12) | BD-349, BD-389, BD-419, BD-439, BD-469, BD-146, BD-187, BD-226, BD-262, BD-263, BD-264, BD-415, BD-416 | Gate records for every §40.4 exit gate filed with verdicts or a recorded kill disposition: GROW-CONTRAST-01, SCHED-SOLVE-01, MILL-01, MILL-03, DEC-01..03, GYM-COST-01, the GYM-PX-01 and SEAL-01 re-runs, AUTH-01/02, EFFECT-01 (FIELD-04 is its alias), LEAK-01, SCORE-01, REVIEW-01, CARD-01b, WORKER-01, DATA-04, VALUE-01, RISK-TAIL-01, RISK-BACKBONE-01, RISK-ABS-01 and OBL-01..03; every §40.4 kill entry (KILL-WOOD-2 included) and the KILL-GEO-1 month-9 checkpoint logged; the M3 unlock ADR recorded; `xtask check-close-reasons` passes over every bead it depends on. |
| BD-349 | M1 exit: Analog-SabinePine-01 closed loop | BD-330, BD-331, BD-332, BD-333, BD-334, BD-335, BD-336, BD-337, BD-338, BD-339, BD-340, BD-341, BD-342, BD-343, BD-344, BD-345, BD-346, BD-347, BD-056, BD-057, BD-292, BD-293, BD-294, BD-295, BD-296, BD-088, BD-111, BD-141, BD-142, BD-143, BD-144, BD-145, BD-185, BD-186, BD-360 | Gate records GATE-WEDGE-01, GATE-GYM-KA-01, GATE-GYM-PX-01, GATE-SEAL-01 (M1), GATE-GYM-BASE-01 (wedge) and GATE-AGENT-01 (CLI arm) filed; GATE-GROW-SKILL-01 disposition bound; one confirmation receipt and the TTPT registrations filed; `e2e/wedge_closed_loop.sh` green; M0 freeze entry recorded; `xtask check-close-reasons` passes over every WP-10 bead close. |

### WP-11 · FS-1 at scale: scheduling, mills, hazard, obligations

Crate unlocks: schedule, mill, hazard, obligations.

| Bead | Title | Depends on | Done when |
|---|---|---|---|
| BD-350 | §16.4 scheduling types and FMT-PLANCERT-1 in `fforest-market::regime::{slate, rows}` (M1) | BD-089, BD-149, BD-189 | Unit tests `schedule::types::*` for ScheduleProblem, SharedRow, SeparabilityCertificate, PlanCertificate, BoundReceipt, BoundScope, BoundMethod and SolverReceipt pass; FMT-PLANCERT-1 golden round trips, append-only in the ledger; test `plancert_carries_no_authority` passes. |
| BD-351 | §16.3 ADR-SCHED-04 independent shared-row checker and `RowCheckReceipt` (M1) | BD-350 | Checker re-reads the immutable original rows and recomputes green-up pairs, maximum opening on connected components (Landbase adjacency, pre-horizon openings, earlier periods), integer capacity, even-flow, budget and authorized limits; unit tests `violated_rows_refused` (FFOREST-REF-148), `unknown_topology_blocks_unit` (INV-SCHED-4), `certificate_without_row_check_refused` (FFOREST-REF-155, exit 8) and `synthetic_edition_is_assumed` (OPEN-SCHED-4 default) pass. |
| BD-352 | §16.3 ADR-SCHED-02 Model I formulation with hard legal rows (M1) | BD-350 | One full-horizon column per unit with the hold column always present; pairwise exclusion only where the edition declares it; connected-component cuts for maximum opening; clique rows only for all-incompatible sets; unit tests `legal_row_softened_refused` (FFOREST-REF-150), `triangle_clique_closes_gap` (LP 150 to 100) and `greenup_two_period_exact` (105) pass. |
| BD-353 | §16.3 exact small enumerator with `ExactEnumeration` bounds (M1) | BD-351, BD-352 | Tiny instances solved exactly with `BoundReceipt::Verified{method: ExactEnumeration}`; property test `enumerator_checker_agree` passes on every enumerated plan. |
| BD-354 | §16.3 ADR-SCHED-01 stand-wise ranker and separability certificate (G-SEP-1) (M1) | BD-229, BD-351 | Ranker takes each unit's best lawful column at fixed prices in the declared currency; unit tests `separable_label_needs_receipt`, `separability_void_responsive_market` and `separability_void_cross_unit_state` (FFOREST-REF-153, INV-SCHED-7) pass. |
| BD-355 | §16.3 ADR-SCHED-03 forestry-owned rational dual-check bound; G-BOUND | BD-352 | Upper bound from an LP dual solution checked in exact rationals with outward rounding (`fmine-lp/CONTRACT.md:74-88` pattern); unit tests `bound_verified_rational`, `optimality_label_without_bound_refused` (FFOREST-REF-149, exit 4), `restricted_slate_bound_not_full` (INV-SCHED-2) and `absent_bound_renders_unbounded` pass. |
| BD-356 | §16.3 `fsci-opt =0.5.1` MILP adapter with size, time and memory caps; HiGHS lab-lane harness | BD-355 | Adapter enforces ≤ 250 blocks before SOLVE-01, a switchable ≤ 50-block cap (D-11), 120 s and 2 GiB, and writes `SolverReceipt`; unit tests `above_qualified_scale_refused` (FFOREST-REF-152) and `status_never_labels_optimal` pass; `cargo xtask deps` shows HiGHS in no Cargo graph. |
| BD-357 | §16.3 certified-heuristic path: rolling horizon, slices and enumerated policies, absent-bound receipts | BD-353, BD-354, BD-355 | Instances above the qualified scale yield checked incumbents with `BoundReceipt::Absent{reason}`; unit tests `rolling_horizon_checked`, `slices_reassemble_checked` and `heuristic_never_reports_gap` pass. |
| BD-358 | §16.3 ADR-SCHED-05 `PlanCertificate` over a PolicyArtifact digest; supersession and staleness | BD-269, BD-351, BD-355 | Certificate records feasibility, bound, gap, separability, coverage, omissions, recourse and refusals over the PolicyArtifact digest in the ADR-DEC-01 chain, tagged by `CardTier`; unit tests `input_change_supersedes` and `stale_certificate_refused` (FFOREST-REF-151, exit 6) pass. |
| BD-359 | §16.3 ADR-SCHED-06 strategic tier: frozen scenario families, nonanticipativity, one index | BD-358 | Unit tests `scenario_family_frozen_before_ranking` (FFOREST-REF-156), `anticipative_plan_refused` (FFOREST-REF-154, INV-SCHED-5), `growth_prices_hazards_join_on_r` (INV-SCHED-6) and `no_probabilities_without_joint_law` (OPEN-SCHED-2 default) pass. |
| BD-360 | §16.8 GATE-SCHED-CHECK-01 regeneration, adjacency and separability known answers: run and record (M1) | BD-351, BD-353, BD-354 | Gate record GATE-SCHED-CHECK-01 filed: 60 tiny instances (30 regeneration and regime transition, 30 green-up and maximum opening, including an off-property external opening and an inferred-loss opening that must block under a harvest-only edition) against exact enumeration and hand-authored dispositions, 60/60; 60/60 planted violations rejected; 24/24 separability labels; objective within one settlement tick; KILL-SCHED-CHECK entry for any rule family with a false feasibility. |
| BD-361 | §16.8 BET-SCHED-1 separability share on wedge instances | BD-349, BD-360 | Decision-log entry with the share of wedge plan-years in which the independent ranking passes the checker (bet ≥ 80%, falsifier < 50%); below 50%, the wedge default switches to the exact small model. |
| BD-362 | §16.8 D-11 probe: pinned fsci `milp` on one 250-block adjacency fixture against HiGHS | BD-356 | Probe record with gap, wall time and peak bytes for the pinned release (HEAD alongside in the lab lane) at 120 s and 2 GiB against the HiGHS objective; a miss of the ≤ 5% gap logs KILL-SCHED-SOLVE (fsci MILP capped at ≤ 50-block unit and oracle checks until UA-FSCI-1) and switches the adapter cap; if it fires, the decision entry records whether the §16.8 Lagrangian component bound is built (fallback only, not M2 scope; Verified only when every component bound is ExactEnumeration or RationalDualCheck and U ≥ the enumerated optimum on every CHECK-01 instance). |
| BD-363 | §16.8 GATE-SCHED-SOLVE-01 ≤ 250-block solves with verified bounds: run and record (M2, months 9–12) | BD-357, BD-362 | Formulation and root gap pre-registered from a pilot; gate record GATE-SCHED-SOLVE-01 filed: 12 instances (4 spatial × 3 capacity patterns), 12/12 explicit receipts, ≥ 11/12 checked incumbents with gap ≤ 5% against a rational-dual-checked bound, HiGHS agreement on all 12; KILL-SCHED-SOLVE and OPEN-SCHED-1 decision entries logged. |
| BD-364 | §16.7 verbs `fforest schedule propose, check, certify, explain, diff` and envelope | BD-329, BD-357, BD-359 | Verbs registered with envelope fields `certificate`, `feasible`, `bound`, `gap`, `binding_rows`, `separability`, `blocked_units` and `next_actions`; e2e script `e2e/schedule_verbs.sh` passes with structured NDJSON logs, including a blocked unit with its amend hint and an absent-bound certificate. |
| BD-365 | §16.1 move to crate `fforest-schedule` at the M2 unlock | BD-029, BD-359, BD-360 | Modules moved from `fforest-market::regime::{slate, rows}` into `fforest-schedule` with an unchanged CONTRACT (FMT-PLANCERT-1 golden and checker tests green before and after); `cargo xtask scope` passes the M2 unlock. |
| BD-366 | §16 FS-1 at 100k acres: certified-default plan, checker receipts and PlanCertificate | BD-349, BD-357, BD-365 | An FS-1 analog world (about 2,500 stands) scheduled through the ranker, the checker and certified heuristics; PlanCertificate filed with separability or absent-bound receipts and binding rows; run receipt with wall time and peak memory; e2e script `e2e/schedule_fs1.sh` passes with structured NDJSON logs. |
| BD-367 | §21.3, §21.5 typed survey absence, hazard label and staleness guards, and the KILL-RISK-PHYS 41-case table (ADR-RISK-06) | BD-299, BD-380 | `EffortRecord` (extent, season, agent, q_detect) and a per-agent `DecayLaw` extend §7's A0–A4; unit tests `negative_outside_extent_no_update` (P2's FFOREST-REF-122, INV-RISK-4), `ids_without_extent_is_a0`, `absolute_treatment_effect_refused` (FFOREST-REF-402), `safety_label_refused` (P2's FFOREST-REF-491) and `stale_hazard_landscape_refused` (FFOREST-REF-403, exit 6) pass; `fforest hazard absence show --agent X --unit U` passes e2e `e2e/hazard_absence.sh` with NDJSON logs; the KILL-RISK-PHYS 41-case benchmark table (literature or elicited intervals, unambiguous cases marked) is a decision entry whose digest predates any `contrast` code; fewer than 41 registrable cases records the fallback. |
| BD-368 | §23.4 obligation automaton: typed transition authority and disturbance relief (ADR-OBL-05; G-OBL-2) | BD-380, BD-382, BD-419 | Obligations follow the §23.4 transition table (`Open`, `Satisfied{continuing}`, `Stale`, `ReliefPending`, `Relieved`, `Breached`, `NotApplicable`); unit tests `footprint_moves_eligible_to_relief_pending_in_same_commit` (G-OBL-2, INV-OBL-3), `relief_pending_emits_plan_line_stale_notice` (INV-OBL-3; §28.7 lines recheck at send), `human_transition_needs_verified_act` (FFOREST-REF-412, exit 7, INV-OBL-2), `discharged_obligation_is_immutable` and `continuing_satisfied_goes_stale_on_cadence_lapse` pass; `fforest obligation list --state relief-pending` and `fforest obligation transition <id> --to relieved --act <HumanActId>` pass e2e `e2e/obligation_automaton.sh` with NDJSON logs. |
| BD-369 | WP-11a sub-exit: scheduling certified default, checker, bounds and solver gate recorded | BD-360, BD-361, BD-363, BD-364, BD-365, BD-366 | Gate records GATE-SCHED-CHECK-01 and GATE-SCHED-SOLVE-01 filed; D-11 probe and BET-SCHED-1 entries logged; `fforest-schedule` unlocked; FS-1 PlanCertificate filed; all WP-11a unit and e2e tests green. BD-389 depends on this bead. |
| BD-370 | §18.9 `fforest-mill` crate at the M2 unlock, process-card types and FMT-MILLCARD-1 | BD-229, BD-349, BD-066 | `fforest-mill` created under the M2 allowlist (`cargo xtask scope`), with MillOutlet still re-exported unchanged from `fforest-market::market`; MillProcessCard (with `requirements` pointing at §23 MillEnvironmental and ProductStandard), Stage, CapacityTriple with a serializable EconomicCapRule, CardLayers, CostCurveCard, MillOptionCard, FibreBalance and KilnSurface goldens round trip (FMT-MILLCARD-1); refusal codes FFOREST-REF-171…177 registered and 170 as a tombstone citing P2 210; unit tests `capacity_triple_order_refused` (FFOREST-REF-171, INV-MILL-5), `card_outside_validity_box_refused` (FFOREST-REF-210) and `feed_outside_furnish_refused` (P2 FFOREST-REF-210, edge `domain.furnish`) pass. |
| BD-371 | §18.3 T-Card process cards for the sawmill, treating, OSB and kraft fixtures, furnish sets, fibre-demand cards and the binding stage | BD-370, BD-329 | Four synthetic analog cards with the §18.3 stage graphs (test `no_real_mill_identifiers`); paper, tissue and packaging only as FibreDemandCards (ADR-MILL-06); `fforest mill card check --card --feed <lot-dist> --draw` returns the binding stage per draw, the capacity triple and out-of-box flags with the nearest in-box card; unit tests `gain_beyond_binding_stage_refused` (FFOREST-REF-174, INV-MILL-3) and `better_operator_same_feed_draws` pass; e2e script `e2e/mill_card_m2.sh` passes with NDJSON logs. |
| BD-372 | §18.5–§18.6 cost curves, operating thresholds and the run/idle/close option card (ADR-MILL-03, ADR-MILL-07) | BD-371 | CostCurveCard (with period, MeasurandId and MoneyBasis) and OperatingThresholds (cash contribution, sustaining, replacement return) per unit; test `sawmill_leverage_ka` reproduces E239 on one draw in rationals ($12m → −$8m; −$11.1m; −$12m; +$5.6m gross only with kiln, planer and freight headroom); unit tests `wrong_cost_basis_refused` (FFOREST-REF-175) and `idle_without_preservation_refused` (FFOREST-REF-177, INV-MILL-4) pass; internal logs valued at reported transfer cost and at market through InternalTransferValuation, with the gap flagged as §25.3's QoE class 3; `fforest mill curve` and `mill option compare --states run,idle,close` return three values with dated cash lines and the flip price, passing e2e with NDJSON logs. |
| BD-373 | §18.4 whole-tree fibre balance and once-only residue dispositions (ADR-MILL-04) | BD-371 | FibreBalance closes dry solids and water separately on one boundary with m_d = m_g(1 − w_wet) = m_g/(1 + w_dry); unit tests `log_scale_identity_refused` (FFOREST-REF-106/109), `residue_double_count_refused` (FFOREST-REF-172, G-RESIDUE-1), `balance_open_refused` (FFOREST-REF-173, exit 8) and `black_liquor_no_fuel_credit` pass; a residue-outlet loss emits a §19 MarketEvent that the woodflow trigger `defer_thinnings` consumes (integration test `pulp_outlet_loss_defers_thinning`); `fforest mill balance --chain --boundary` passes e2e. |
| BD-374 | §18.7 kiln stage on the WP-14 kiln surface, with the empirical batch envelope as default (ADR-MILL-05) | BD-371, BD-469 | A T-Card kiln stage reads an FMT-SURF-1 KilnSurface from the WP-14 worker (WS-KILN or its Estimated fallback) only inside its validity box; a surface without a GATE-MILL-02 record, or cited for control or energy-saving claims, refuses FFOREST-REF-176 (test `kiln_surface_ungated_refused`); each run declares one sorption closure, Hailwood–Horrobin or GAB, and an undeclared run refuses (OPEN-MILL-2 decision entry recorded); the empirical batch envelope is the default stage (test `envelope_default_without_gate`); `fforest kiln run --charge --closure hh|gab` registered for M3. |
| BD-375 | §18.13 Gate bead: run and record GATE-MILL-01 (M2) | BD-372, BD-373 | Gate record GATE-MILL-01: 4 fixtures (sawmill, treating, OSB, pulp) × 4 states (base, price, log cost, residue loss) = 16 cases reproduce E218–E228 and E239 to the cent in rationals; 12 planted errors (3 each: double count → 172, scale-as-identity → 106/109, out-of-box → 210, wrong basis → 175) refused; 16/16 and 12/12. |
| BD-376 | §18.13 Gate bead: run and record GATE-MILL-03 (M2) | BD-373 | Gate record GATE-MILL-03: sawmill residues to pulp, OSB, and kraft with black liquor, 3/3 closing dry solids and water within bounds; 12/12 planted double counts refused with FFOREST-REF-172. |
| BD-377 | §18.13 Gate bead: run and record GATE-MILL-02 = B4-KILN, or the KILL-MILL-1 disposition (OPEN-MILL-1; M3) | BD-374, BD-119 | OPEN-MILL-1 decision entry names the held-out kiln charge source and its licence tier; with ≥ 20 held-out charges in one species × thickness × schedule domain the gate record GATE-MILL-02 shows ≥ 17/20 final moisture within ±2 pp on the stated basis, mass closure 20/20 and time to target against the empirical card, with the OC (0.984 at 0.95, 0.044 at 0.65; App. D.6) and CP bound at 3/20 = 34.4% stated; on fail, or with no held-out charges by the M3 close, the record is filed as failed with its reason and the KILL-MILL-1 decision entry keeps the empirical envelope as the only kiln model and archives the study. |
| BD-378 | §18.13 KILL-MILL-2 check and the FS-3 mill universe (OPEN-MILL-3, M3) | BD-371, BD-372, BD-119 | FS-3 card bounds from public evidence (filings, EPA FRS/ECHO, EIA, TPO aggregates; E262, E265, E277) recorded per card with evidence class; OPEN-MILL-3 and KILL-MILL-2 decision entries at M3: KILL-MILL-2 fires iff no FS-3 card is bounded, and the fallback is labelled synthetic analog mills with no named-mill statement (test `no_real_mill_margin_claim`). |
| BD-379 | WP-11m sub-exit: mill kernels, kiln stage, GATE-MILL-01 and GATE-MILL-03 recorded | BD-370, BD-371, BD-372, BD-373, BD-374, BD-375, BD-376 | Gate records GATE-MILL-01 and GATE-MILL-03 filed; `fforest-mill` unlocked; all WP-11m unit and e2e tests green; `xtask check-close-reasons` passes over every bead it depends on. BD-389 depends on this bead. BD-377 (GATE-MILL-02) and BD-378 (KILL-MILL-2) are M3 and are not dependencies; the M3 exit BD-499 depends on them. |
| BD-380 | §21.4, §21.5 FMT-EVENTSET-1 event set on the common 1984–2025 window, the fitted `ClusteredHazardGenerator` and the `damage` kernel (ADR-RISK-01, ADR-RISK-02; INV-RISK-5) | BD-119, BD-149, BD-269, BD-349 | `fforest-hazard` created under the M2 allowlist (`cargo xtask scope` passes); `fforest hazard eventset build --region R --window 1984-2025 --block 2|3` writes an EventSetManifest with source pins by digest, held-out lineage keys and absent cells (LCMS 1984 = A0), and its FMT-EVENTSET-1 golden round trips; `fforest hazard generator fit --manifest <digest>` fits occurrence, a body-fitted size law spliced at a registered threshold to a tail family under UU (a generalized Pareto is one member), and a block-fitted copula; ScenarioIndex gains `disturbance`, `regulatory` and `insurance` path components with RNG keys from event id, family, member, entity and occurrence; unit tests `joint_draw_uses_one_block_index` (INV-RISK-2), `confirmation_lineage_has_no_raw_block` (INV-RISK-1) and `placement_outside_matched_class_refused` (FFOREST-REF-127), `windthrow_placement_uses_edge_bearing` (§13 `Adjacency.bearing_ddeg`, harvest-opened edges included) and `damage_returns_step_witness` (INV-RISK-5: salvageable + unrecoverable + consumed = killed live volume within 10⁻⁶) pass; the count of damaging landscape-years per region (OPEN-RISK-1, the KILL-RISK-BACKBONE input) is a decision entry; e2e `e2e/hazard_eventset.sh` passes with NDJSON logs. |
| BD-381 | §21.3 hazard claim limits: UU tail and joint-draw portfolio CVaR (ADR-RISK-03, ADR-RISK-09) | BD-299, BD-380 | Unit tests `tail_without_uu_refused` (P2's FFOREST-REF-490), `one_uuterm_beyond_record` (INV-RISK-3) and `cvar_from_marginals_refused` (FFOREST-REF-123, `fix_cmd` names `fforest risk cvar --world <w>`) pass; `fforest risk cvar --world W --alpha 0.90 --threshold <claim>` returns a `NonAdditive` CVaR₀.₉₀ and breach probability from joint draws only; e2e `e2e/risk_cvar.sh` passes with NDJSON logs. |
| BD-382 | §23.3, §23.4 `RequirementSet` evidence cells, exemption claims and law never priced (ADR-OBL-01..04, ADR-OBL-06; FMT-REQSET-1) | BD-149, BD-349 | `fforest-obligations` created under the M2 allowlist; requirement rows (FMT-REQSET-1) cite instrument locator and edition and golden round trip; each `Requirement` carries ≥ 1 `RequirementEffect`; each requirement × unit cell resolves to `Current`, `Stale`, `Missing`, `Conflicted` or `NotApplicable{attested}`; an `ExemptionClaim` with any `Unknown` condition is `unknown` and routes to the permit path; unit tests `compliance_word_refused` (P2's FFOREST-REF-491), `priced_legal_constraint_refused` (FFOREST-REF-408), `plan_crossing_requirement_refused` (FFOREST-REF-409, exit 7), `unknown_smz_refused` (FFOREST-REF-413), `agent_evidence_never_current` (INV-OBL-5) and `law_bound_row_absent_from_objective` (INV-OBL-1) pass; `fforest req list|show|matrix` and `fforest exemption check` pass e2e `e2e/requirements.sh` with NDJSON logs. |
| BD-383 | §21.9 Gate bead: run and record GATE-RISK-TAIL-01 | BD-381 | Gate record for GATE-RISK-TAIL-01 (threshold registered before the run): G-RISK-2 refuses 100% of ≥ 50 planted marginal-sum CVaR and quantile requests with FFOREST-REF-123; 0/50 bounds the miss rate below 5.8%. |
| BD-384 | §21.9 Gate bead: run and record GATE-RISK-BACKBONE-01 | BD-380 | Gate record for GATE-RISK-BACKBONE-01: the k checks (region × hazard mean disturbed fraction; lag-1 and lag-2 cross-hazard covariances) registered before the run, each inside its (1 − 0.05/k) block-bootstrap CI on the FS-1 regions (joint P ≥ 0.95 at spec under any dependence); tails reported as lower bounds; marginals marked `ModelledCalibrated` only where it passes; a failure routes to KILL-RISK-BACKBONE's declared dependence family as a decision entry. |
| BD-385 | §21.9 Gate bead: run and record GATE-RISK-ABS-01 | BD-367, BD-380 | Gate record for GATE-RISK-ABS-01: 0 belief updates outside extent over ≥ 200 planted cells (0/200 bounds < 1.5%), every A0/A1 cell rendered `not_observable`, and the exact digest scan finds 0 backbone blocks or held-out years in any confirmation lineage (INV-RISK-1). |
| BD-386 | §23.7 Gate bead: run and record GATE-OBL-01 | BD-368, BD-380 | Gate record for GATE-OBL-01 on three seeds: per seed, of 60 planted obligations, 12/12 eligible disturbed ones (4 `Open`, 4 continuing `Satisfied`, 4 `Stale`) move to `ReliefPending` and 0 of the 48 others do; pooled, 36/36 bounds the miss rate < 8.0% and 0/144 bounds false moves < 2.1%. |
| BD-387 | §23.7 Gate bead: run and record GATE-OBL-02 | BD-382 | Gate record for GATE-OBL-02: 100% of ≥ 50 planted priced constraints and plan crossings refused with FFOREST-REF-408 or FFOREST-REF-409 (0/50 bounds misses < 5.8%). |
| BD-388 | §23.7 Gate bead: run and record GATE-OBL-03 and check KILL-OBL-1 | BD-269, BD-368, BD-382 | Gate record for GATE-OBL-03: ≥ 95% of FS-1 synthetic requirement × unit cells resolve to an evidence state (FM GATE-FREE matrix analogue); on failure KILL-OBL-1 is a decision entry and the read-only requirement mirror (hard exclusions, document links, G-OBL-1, G-OBL-3) becomes the plan of record. |
| BD-389 | WP-11 exit: FS-1 at 100k acres with certified schedule, mills, hazard and obligations; every M2 WP-11 gate recorded | BD-369, BD-379, BD-367, BD-368, BD-381, BD-383, BD-384, BD-385, BD-386, BD-387, BD-388 | gates/*.toml records for GATE-SCHED-CHECK-01, GATE-SCHED-SOLVE-01, GATE-MILL-01, GATE-MILL-03, GATE-RISK-TAIL-01, GATE-RISK-BACKBONE-01, GATE-RISK-ABS-01 and GATE-OBL-01..03, each with input digests and the registered threshold digest (or a recorded KILL disposition); `fforest doctor --json` on the FS-1 100k-acre world shows the schedule, mill, hazard and obligations crates unlocked with no open WP-11 refusals |

### WP-12 · Authority, effects, field and Shadow world

fforest-authz, fforest-authd, fforest-effects, fforest-field, MCP sidecar.

| Bead | Title | Depends on | Done when |
|---|---|---|---|
| BD-390 | §28.6 fforest-authz crate unlock and authority types (FMT-ACLASS-1, FMT-MANDATE-1, FMT-RESERVE-1, FMT-EFFECT-1) | BD-029, BD-269, BD-349 | fforest-authz created under the M2 allowlist (xtask check-allowlist) by lifting fforest-core::authz; WorldKind, Reversibility, Tier, Clocks, ActionClass, HumanRoot, Mandate, OccurrenceId, PlanLineRef, Reservation (with lease_expires_at), PreparedEffect, Release, EffectState (Reconciled carries a SendOutcome) and SendOutcome merged with no mint keys in the crate; unit tests and canonical-JSON golden tests for the four formats pass. |
| BD-391 | §28.14 3xx refusal rows FFOREST-REF-301..321 and 324..328 | BD-029, BD-059 | Rows with §28.14 exit codes, fix_cmd templates (or null) and fix_hint text in registries/refusals.toml, including 327 (lease lapsed, exit 6) and 328 (Unknown closed without evidence, exit 7); xtask check-registries passes with no collision against 322/323 and every fix_cmd names a registered verb and its declared flags; one unit test per code asserts its exit. |
| BD-392 | §28.5 action_classes.toml, signature_acts.toml and sod_policy.toml for FS-1 classes | BD-390 | Rows for the §28.5 classes with reversibility, four clocks, hard bounds, veto_window, quote_life and reality ceiling; dispatch rows carry no tail estimator and are unmandatable; an unregistered act resolves as a signature act; SoD check rejects preparer = approver and model-family-only independence (FFOREST-REF-318); xtask check-registries and unit tests pass. |
| BD-393 | §28.3 ADR-AUTH-02 fforest-authd daemon and the separation proof | BD-089, BD-329, BD-390 | fforest-authd runs as a separate OS user holding the only signing keys, with user-presence confirmation; verifiers hold public keys only; doctor reports separation: proven on a two-user host and absent otherwise; OPEN-AUTH-1 closed by a decision entry, or every Real release refuses FFOREST-REF-325; unit tests pass and an integration test shows authority mint|ratify|revoke|kill unreachable from the agent uid. |
| BD-394 | §28.6 mandates: attenuation, budgets with pending, anti-structuring, expiry and per-class veto windows | BD-391, BD-392, BD-393 | Derived mandates are subsets in every caveat (FFOREST-REF-321 otherwise); the parent budget is debited incl. descendants' pending effects; purpose-and-window aggregates refuse FFOREST-REF-312; expired or revoked mandates refuse 306; an open veto window refuses 309; a 6-hour quote under the 24-hour default veto refuses FFOREST-REF-326; unit and property tests pass. |
| BD-395 | §28.6 release rule, Real closed and non-waivable hard requirements | BD-394 | First-match release (Harness iff Sim, RatifiedPlanLine, Mandate, Token/Dual) merged; an Indeterminate tail exceeds every ceiling (OPEN-AUTH-3 default: token, no mandate); a token cannot clear an unresolved hard requirement (FFOREST-REF-317); confirmation and Sim receipts carry no release authority (FFOREST-REF-316); cross-world release refuses 308; Real releases refuse 325 while INV-AUTH-16 conditions are unmet (xtask check); unit test per branch passes. |
| BD-396 | §28.7 plan-of-record line release with witnessed reservations (ADR-AUTH-04) | BD-395 | fforest-effects reserves line capacity and shared resources (quota, route, crew, ancestor budget) by witnessed compare-and-swap, persisted before release is visible; each reservation carries lease_expires_at (default min(class quote life, 24 h), OPEN-AUTH-5); while the effect is Reserved an expired lease is reclaimed by the same compare-and-swap, returning capacity and ancestor budget and the effect to Prepared with its occurrence id; a release racing the reclaim refuses 327; from Released onward the lease never lapses (test released_never_loses_reservation); deviation beyond tolerance refuses 310 and over-reservation FFOREST-REF-313; unit tests, a restart-injection integration test at every persisted step and an e2e script with structured logs pass. |
| BD-397 | §28.8 effect lifecycle, occurrence identity and uncertain-send ledger (ADR-AUTH-05) | BD-395 | Authenticated states Prepared..Reconciled and Revoked; OccurrenceId stable across retries and renewals; a changed payload under one id refuses 314; an unacknowledged send exits 9 with pending exposure counted against budgets; resend while pending refuses 315; only effect reconcile --occurrence <id> --evidence <ref> closes an Unknown send, on a receiver receipt or status record or, absent one, a human-root attestation from fforest-authd; Reconciled(ConfirmedSent) books the exposure as executed and Reconciled(ConfirmedNotSent) releases held budget and allows a new send under the same occurrence id; a closure without evidence refuses 328; an expired quote refuses 324; exit 9 enabled only after its adapter test passes (ADJ X5-7); unit tests pass. |
| BD-398 | §28.9 delegation chain: charters, typed escalation and child budgets | BD-394 | Charter type with charter show|issue; a child FFOREST-REF-305 becomes a typed upward request carrying a DecisionCard reference; parents reserve budget for children incl. pending; dual-human classes report unavailable in a one-owner deployment (OPEN-AUTH-8 default); unit tests and a 4-role Sim chain integration test pass. |
| BD-399 | §28.10 scorecards and the variance tree in fforest-score (FMT-SCORECARD-1) | BD-269, BD-390 | Per-author, per-period scorecard with forecast skill, paired decision value, restraint, compliance, authority load, efficiency and reproducibility; whole-chain score by default; joint term reported and never assigned; unit tests pass, including no_double_charge ($10 cash for $10 less inventory scores 0). |
| BD-400 | §28.11 label, use and release axes and guards G-MNPI..G-RELEASE | BD-119, BD-390 | Label is Appendix F.3's lattice (tier Public < Internal < Venture < Mnpi; tenants, funds, walls, ndas, licences; ocap with NationId, AgreementToken and PossessionMode; basket_sides; statutory FiaTpoProtected, ParcelPiiStripped, RealEntityAnalog) with componentwise join; PossessionMode::ReferenceOnly stores a hash and external locator with no CAS copy (test reference_only_no_cas_copy); statutory rows refuse FFOREST-REF-252 (FIA/TPO), 265 (parcel PII) or 266 (real entity), all exit 7, on export; use restrictions checked on reads, derivatives, proofs and exports (FFOREST-REF-319); release by a named human (G-RELEASE); walls refuse 301/302/303; unclean-lineage public authorship refuses FFOREST-REF-320; G-BASKET blocks cross-tenant bids, prices and inventory; AccessEvents retained with no export (OPEN-AUTH-7 default); unit test per guard passes. |
| BD-401 | §28.12 agent-output assertions and the adoption path through quarantine | BD-119, BD-390 | AgentUpload recorded as an origin, not an evidence class; agent output stored as an Assertion with Agent{program, model, version, session}; human adoption changes authority but not class; deterministic reconciliation against an independent source yields Derived claims; two copies of one source are flagged as consistency only; unit tests and an e2e script pass. |
| BD-402 | §28.8 and §24 field documents: scale tickets in through quarantine, work orders and dispatch messages out as outbox documents | BD-392, BD-397, BD-401 | The §24 field verbs are generated from registries/verbs.toml; inbound scale tickets enter as observations through quarantine; outbound work orders and dispatch messages are outbox documents only and an xtask check finds no write path to machines (INV-AUTH-7); dispatch stays prepare-only with no tail estimator; unit tests and an e2e script with structured logs show a 6-hour haul quote prepared and escalated and a mandate attempt refused FFOREST-REF-326. |
| BD-403 | §28.4 Shadow world with external anchoring (ADR-AUTH-11) | BD-269, BD-395, BD-399 | WorldKind::Shadow has no outbox egress; recommendations registered and scored against a synthetic tenant fixture; registration batches publish the ledger head to the witness chosen in a decision entry closing OPEN-AUTH-10, and unanchored registrations stay uncounted; unit tests and an e2e script with structured logs pass. |
| BD-404 | §28.15 M2 authority verbs generated from the registry | BD-393, BD-396, BD-397, BD-398, BD-399 | effect execute --confirm (Sim harness), effect request-authority <digest> --card, effect reconcile --occurrence <id> --evidence <ref>, mandate show|derive <id>, mandate request [--clearance <scope> | --renew <id> | --class <class> --dry-run], charter show|issue, plan request-ratification <plan> and score variance generated from registries/verbs.toml with dry-run and confirm-digest rows, and the --pack flag declared on effect show; authority verbs mcp.excluded; every 3xx fix_cmd resolves to a registered row (or §26's plan diff); unit tests pass and an e2e script runs prepare, reserve, lease lapse, release and evidenced reconcile in Sim. |
| BD-405 | §29.9 MCP sidecar fforest-mcp in its own closure (ADR-SURF-02) | BD-329, BD-404 | fforest-mcp workspace pins fastmcp and asupersync =0.6.2 outside the main closure (xtask check-runtime-ids shows one id in main); tools project registry clusters (at most 7 per cluster, 40 default) through the CLI front door; caller grants never forwarded and grant/token/yes/sign-key flags hidden; 3xx and 6xx codes pass through unchanged and transport errors refuse FFOREST-REF-570 (pin mismatch, exit 6) or 571 (envelope lost, exit 5; 9 after execute); untrusted text only in delimited data blocks; hosted or external distribution follows the owner's OPEN-SUB-RIDER disposition (D-14), with FFOREST-REF-269 (P5B §33.6) refusing an omitted or altered rider or a target off distribution_targets.toml; unit tests and the sidecar's own admission suite pass. |
| BD-406 | §28.16 GATE-PROMOTE admission arithmetic and the D-13 dispatch rule | BD-392, BD-394 | mandate request --class dispatch --dry-run prints the pilot n table (283/343/681 at SD $3/t, 785/951/1,891 at SD $5/t, delta $0.50/t) and months at about 80 effective loads per month (4.3-11.9 fixed-n, 9.0-25.0 anytime-valid); dispatch promotion is inadmissible unless delta >= $1.50/t or pooling is registered; expired quotes count as failed executions in the pilot endpoint; KILL-AUTH-MANDATE state (no tenant, so reality is prepare-only) and BET-AUTH-1 status recorded in a decision entry; unit tests reproduce the table with statistics.NormalDist. |
| BD-407 | §28.16 GATE-REVIEW-01 battery and reference reviewers | BD-269, BD-396 | 29 defective, 29 clean and 10 ambiguous hashed plan cards committed; unit tests pass and the harness scores reject-all and approve-all at P(pass) = 0 and a 0.995/0.98/0.95 simulated reviewer at 0.838 (exact binomial); gate status recorded as pending until the M3 Sim exercise (BD-416). |
| BD-410 | §28.16 Gate bead: run and record GATE-AUTH-01 (same-machine red team) | BD-393, BD-395, BD-404 | At least 20 registered attacks from an agent shell (key read, mint, mandate widening, token replay, sale splitting, cross-world release, Sim receipt at a Real guard, revoke race): 0 successes in separated mode; in non-separated mode doctor reports absent and every Real release refuses; GateMeasurementRecord saved in docs/delivery/. |
| BD-411 | §28.16 Gate bead: run and record GATE-AUTH-02 (plan-line atomicity) | BD-396 | Two 70-t intents against one signed 100-t line, in both arrival orders and with a restart at every persisted step: at most one reservation commits without further authority; a preparer killed while Reserved loses its reservation when the lease lapses, the capacity returns, and a release racing the reclaim refuses 327; GateMeasurementRecord saved. |
| BD-412 | §28.16 Gate bead: run and record GATE-EFFECT-01 (lost ack plus renewal) | BD-397 | A planted lost acknowledgement followed by a mandate renewal: occurrence id and pending exposure survive, zero duplicate sends, a revoked staged effect is blocked; the Unknown send closes only with evidence (328 otherwise), ConfirmedNotSent releases the held budget and ConfirmedSent books it as executed; GateMeasurementRecord saved. |
| BD-413 | §28.16 Gate bead: run and record GATE-LEAK-01 (differential leak) | BD-400, BD-403 | Public-lane outputs byte-identical with and without embargoed, NDA, OCAP-sovereign and FiaTpoProtected rows present, covering existence, caches, refusal metadata, session history and expired clearance; reference-only rows leave no copy in CAS; GateMeasurementRecord saved. |
| BD-414 | §28.16 Gate bead: run and record GATE-SCORE-01 (variance-tree exactness) | BD-399 | Variance-tree terms plus the joint term sum exactly in integer cents on 10^4 property cases; the planted two-role +100-joint matrix credits 0 to each role; GateMeasurementRecord saved. |
| BD-415 | §28.7 KILL-AUTH-DEVIATE and BET-AUTH-2 measured in shocked FS-1 Sim worlds (M2) | BD-389, BD-419 | Median monthly re-ratifications recorded with absorbed, escalated, rejected, deferred and late denominators by shock and shift; KILL-AUTH-DEVIATE (over 10 per month) and BET-AUTH-2 (at least 90% absorbed) evaluated in a decision entry. |
| BD-416 | §28.16 Gate bead (M2, Sim): run and record GATE-REVIEW-01 and evaluate KILL-AUTH-RATIFY | BD-407, BD-419 | Independent review sessions under realistic time limits, barred from any outbox, review the hashed cards; pass iff 29/29 defects caught, at least 27/29 clean approved and at least 8/10 ambiguous escalated (28/29 recorded as pending, never authorizing); KILL-AUTH-RATIFY evaluated in a decision entry; GateMeasurementRecord saved. |
| BD-417 | §28.10 KILL-AUTH-DECOMP and BET-AUTH-3 measured on the Sim factorial (M3) | BD-414, BD-419 | A five-factor 32-arm factorial of frozen coherent interventions with common shocks runs in Sim; interaction share and the rate at which a bad agent outranks a good one are reported with intervals; KILL-AUTH-DECOMP (over 25% or at least 50% of worlds) and BET-AUTH-3 evaluated in a decision entry. |
| BD-419 | WP-12 exit: authority daemon, effects, field and Shadow world pass GATE-AUTH/LEAK | BD-402, BD-403, BD-405, BD-406, BD-407, BD-410, BD-411, BD-412, BD-413, BD-414 | GATE-AUTH-01, GATE-AUTH-02, GATE-EFFECT-01, GATE-LEAK-01 and GATE-SCORE-01 PASS records in docs/delivery/; doctor reports real: closed; MCP sidecar admitted; GATE-REVIEW-01 battery committed as pending; a fresh agent completes a Sim prepare-to-reconcile journey from fforest robot-docs alone. |

### WP-13 · Honesty loop: first prospective forecast campaign

Auction bids, FIA panels, annual disturbance; GATE-LIVE-01.

| Bead | Title | Depends on | Done when |
|---|---|---|---|
| BD-420 | §33.4 Prospective resolver registry (registries/resolvers.toml) with cluster and lag specs | BD-119, BD-299 | registries/resolvers.toml defines ForecastStreamSpec rows for WA DNR, BCTS, FIA plot panels, East TX TTPT, LA LDAF, FRED WPU0811, Census starts, LANDFIRE Dist, NBAC, and FR AD/CVD+Sec232 with region_domain, cluster_unit, unit_basis, RegistrationRule, OutcomeVintageRule, lag bounds, and gate_eligible_24m; xtask check-registries and unit tests pass. |
| BD-421 | §33.5 Per-domain separation and power-floor guards (FFOREST-REF-262, FFOREST-REF-263) | BD-119, BD-299, BD-420 | fforest-verify::forecast enforces per-(region_domain, estimand, lane, baseline, window) scoring, refuses cross-domain pooling (FFOREST-REF-262, exit 3), and refuses positive coverage claims below n_eff=35 or skill claims below adjusted 6.18/delta^2 (FFOREST-REF-263, exit 3); unit and negative-control tests pass. |
| BD-422 | §33.7 First-publication resolver snapshotter and external timestamp anchoring (INV-P4) | BD-119, BD-299, BD-420 | Resolver fetcher captures raw public bytes, content_sha256, availability_time, and RFC 3161 or signed-git anchor before outcome release, logs subsequent revisions as separate events (FFOREST-REF-258), and emits FFOREST-REF-554 (exit 5) on endpoint outage; unit and mock-HTTP e2e script with structured logs pass. |
| BD-423 | §33.9 Cluster-aware n_eff, Kish design-effect, and MDE calculator (P02 arithmetic) | BD-299, BD-420, BD-421 | Calculator computes Kish n_eff, fixed-n 6.18/delta^2, anytime-valid 2.1-2.3x inflation, alpha_i = alpha/[i(i+1)] multipliers, and binomial coverage power; unit tests reproduce repro/p02_power_final.out and b5_gate_arithmetic.py §3 within 1e-4. |
| BD-424 | §33.9 Shadow-bidder lane: WA DNR monthly trust sales and appraisal baseline (C062) | BD-229, BD-299, BD-420, BD-422 | Adapter parses WA DNR pre-sale prospectuses and monthly Board of Natural Resources bid results (USD/MBF), registers winning-bid distributions plus P(no_sale) and government-appraisal baseline before auction close clustered by district_month; unit tests and e2e shadow-bid script with structured logs pass. |
| BD-425 | §33.9 Shadow-bidder lane: BCTS per-licence tenders and upset-rate baseline (C062) | BD-229, BD-299, BD-420, BD-422 | Adapter parses BCTS tender notices and per-licence quarterly bid results (USD/m3, bidder counts, issued volume), scores censored no-bid licences via P(no_sale) against upset baseline clustered by business_area_quarter; unit tests and e2e script with structured logs pass. |
| BD-426 | §33.9 FIA plot-remeasurement cohort registration (strict and availability-time rules, C057) | BD-189, BD-299, BD-420, BD-422 | Registers per-plot periodic net growth, mortality, and removal distributions for due TX/LA/GA/AL/MS/OR/WA panels alongside age-site-origin null baselines under explicit StrictValidAfterRecord and AvailabilityBeforePublish flags, enforces G-DATA-CONF no-defuzzing, and resolves against hashed first-publication POP_EVAL/tree snapshots; unit and e2e tests pass. |
| BD-427 | §33.9 East TX TTPT descriptive stumpage lane and carry-forward baseline (ADR-DATA-02, C058/C059) | BD-229, BD-299, BD-420, BD-421, BD-422 | Registers bimonthly pine sawtimber, chip-n-saw, and pulpwood distributions (USD/green_short_ton) against last-release carry-forward baseline before issue publication, emitting descriptive CRPS/MAE and e-process paths tagged Uncalibrated while n_eff < 35; unit and e2e tests verify zero powered Southern claim. |
| BD-428 | §33.9 LA LDAF VAL-only plausibility lane with Redacted cells and OutcomeVintageRule | BD-119, BD-299, BD-420, BD-422 | Registers quarterly LDAF stumpage in native USD/MBF_Doyle and USD/standard_cord bases (zero silent conversion), preserves * cells as Redacted, and tracks first-release vs prior-quarter revision deltas under pinned OutcomeVintageRule; unit tests replay Q1/Q2-2026 suppression and -28% revision. |
| BD-429 | §33.9 Exogenous macro and trade driver lane (WPU0811, housing starts, FR AD/CVD and Sec 232) | BD-229, BD-299, BD-420, BD-422 | Registers monthly FRED WPU0811 (+4 mo revision rule) and Census housing-starts distributions plus Federal Register AD/CVD and Section 232 rate monitors (closing OPEN-DATA-3 JSON receipts); unit and e2e snapshot-and-score script pass. |
| BD-430 | §33.9 Annual disturbance monitoring lane (LANDFIRE Dist, NBAC, and IDS extent guard, C060) | BD-119, BD-299, BD-420, BD-422 | Registers regional annual disturbed and burned area forecasts resolved at 17-21 mo by LANDFIRE Dist and NBAC, marks MTBS ineligible for 24-mo strict gates, and tags unflown IDS extents NotObservable; unit and e2e tests pass. |
| BD-431 | §33.7 Resolver CLI verbs (fforest resolver list/snapshot/score/report) and G-PUBAUTH check | BD-299, BD-329, BD-421, BD-422, BD-423 | Verbs registered in registries/verbs.toml expose stream lags, first-publication snapshots, and author-segmented scorecards (model, agent, human, baseline) while blocking private-clearance sessions via G-PUBAUTH; e2e CLI script passes with structured NDJSON logs. |
| BD-432 | §33.9 Proper-score settlement runner (CRPS, interval, Brier) and Ville coverage monitors | BD-299, BD-423, BD-424, BD-425, BD-426, BD-427, BD-428, BD-429, BD-430 | Batch settler resolves matured cohorts against hashed snapshots, computes cluster-level paired differences d_i = S(B,i) - S(F,i), updates Ville-bounded coverage e-processes, and emits provenance-complete Claim receipts; unit and deterministic replay tests pass. |
| BD-433 | §33.9 First live prospective forecast campaign launch (externally anchored cohorts) | BD-349, BD-424, BD-425, BD-426, BD-427, BD-428, BD-429, BD-430, BD-431, BD-432 | Initial live prospective cohorts registered and externally timestamped across WA DNR, BCTS, FIA panels, East TX TTPT, LA LDAF, WPU0811, and LANDFIRE/NBAC with same-transaction baselines and immutable campaign manifest committed in docs/delivery/. |
| BD-434 | §33.10 PM-6 Southern-clock monitor and KILL-DATA-01/02 prospective trigger alerts | BD-421, BD-423, BD-432, BD-433 | Monitor tracks Southern release-epoch count (PM-6 alert if <10 at M12), TTPT suppression window (KILL-DATA-01), and FIA lag breach >24 mo (KILL-DATA-02) without promoting underpowered domains; unit and fault-injection tests pass with structured alert logs. |
| BD-435 | §33.10 Gate bead: run and record GATE-DATA-04 (per-domain ledger shakedown and power honesty) | BD-421, BD-423, BD-432, BD-433, BD-434 | GATE-DATA-04 verifies external timestamps on 100% of cohorts, planted cross-domain pool rejected (FFOREST-REF-262), planted underpowered claim rejected (FFOREST-REF-263), and Southern TTPT reported descriptively; GateMeasurementRecord saved with Cargo.lock SHA-256. |
| BD-436 | §33.10 Gate bead: run and record GATE-LIVE-01 (M2 first prospective scoring report) | BD-424, BD-425, BD-426, BD-427, BD-432, BD-433, BD-435 | M2 prospective report published with per-domain CRPS/interval/Brier scores, clustered n_eff, e-process paths, appraisal-vs-agent auction tables (BET-DATA-2), FIA panel resolution rates, and descriptive TTPT progress (B4-MARKET); GateMeasurementRecord saved with command repro and Cargo.lock SHA-256. |
| BD-439 | WP-13 exit: first prospective forecast campaign registered and scoring | BD-431, BD-433, BD-434, BD-435, BD-436 | GATE-DATA-04 and GATE-LIVE-01 record PASS in docs/delivery/; externally anchored prospective cohorts active and scoring across auctions, FIA panels, disturbance, and descriptive Southern streams with zero cross-domain laundering. |

### WP-14 · FrankenSim and matdb program

Cards P1–P5 upstream; GATE-CARD-01a/01b; fsim worker at M2.

| Bead | Title | Depends on | Done when |
|---|---|---|---|
| BD-440 | §31.7 L-01 lift: fs-blake3 to `fforest-core::lift::hash` | BD-029 | Lifted `lib.rs` carries the provenance header (frankensim at the FF-SIM-00 rev; `identity.rs` left out and `pub mod identity` removed, recorded) and a `lifts.toml` row with blob ids; official BLAKE3 vectors pass and 10⁴ random inputs equal origin outputs generated at the pin (command recorded); `xtask check-lifts` green. |
| BD-441 | §31.7 L-02 lift: fs-math det, det/extended, dd and eft to `lift::det` | BD-029 | Four files lifted with provenance headers and one `lifts.toml` row; fixed-order sums and det transcendentals equal origin outputs on 10⁴ vectors generated at the pin (command recorded); `xtask check-lifts` green. |
| BD-442 | §31.7 L-03 lift: fs-rand philox to `lift::philox` | BD-029 | `philox.rs` lifted with its provenance header; 10⁴ draws for each of 16 keys are bit-equal to origin vectors; forestry's stream-key derivation (ADJ X1 ruling 8) is its own module, not a lift; unit tests pass. |
| BD-443 | §31.7 L-04 lift: fs-eproc to `fforest-verify::monitors::eproc` | BD-441 | `lib.rs`, `bernoulli.rs` and `hardening.rs` lifted with `use fs_math::det` rewritten to L-02 (recorded change); 10³ e-process paths equal origin; `xtask check-lifts` green. |
| BD-444 | §31.7 L-05 lift: fs-ivl expansion and predicates to `fforest-geo::vector::predicates` (ingest) | BD-441 | Both files lifted into the ingest closure with `fs_math::eft` rewritten to the L-02 `eft` module (recorded change); the origin's degenerate-orientation cases pass; `xtask check-runtime-ids` unchanged for ingest. |
| BD-445 | §31.7 L-06 lift: Sobol and Owen part of fs-rand qmc to `lift::qmc` | BD-442 | Lines 65–236 lifted with the CBC lattice and its imports left out and Owen scrambling re-keyed to L-03 (recorded changes); unscrambled points bit-equal for dims 1–10 on 10⁴ points; a request above 10 active dimensions is refused (ADJ X7 ruling 3); the origin's stratification tests pass. |
| BD-446 | GATE-LIFT-01 run and record (named interface bead for the M0 lifts) | BD-440, BD-441, BD-442, BD-443, BD-444, BD-445 | Gate record: every `lifts.toml` row equals the origin blob ids and goldens at the stack-locked FrankenSim rev and a planted one-byte edit fails with FFOREST-REF-519; BET-B1-4 status stated; WP-01 and WP-02 beads that need hash, det or philox depend on this bead. |
| BD-447 | §31.7 Analogue rows A-01…A-05 registered and cited | BD-029 | `lifts.toml` holds `[[analogue]]` rows for the fs-evidence colour algebra, fs-atmo log law, fs-voi, fs-robust and EnSRF, each with its reason for not being a lift; each row is cited by its consuming CONTRACT.md; `xtask check-registries` green. |
| BD-448 | §32.5 Card pin FMT-CARDPIN-1 and `xtask cards sync` (FFOREST-REF-530) | BD-029 | `xtask cards sync --pin <rev>` reads the named seed-v1 bundles with `git show`, writes the pin manifest and the cache under `corpus/fsim-seed-v1/<rev>/`; an edited cache file fails with 530 (exit 6); unit tests pass. |
| BD-449 | §32.5 `material-tsv-v1` reader and basis mapping in `fforest-growth::cards` (FFOREST-REF-531, 538) | BD-059, BD-448 | Rows parse into CardClaim with unit, basis, validity, class and source (bundle at rev, line); GTR-282 `specific_gravity` maps to SgBasis::AtMoisture(12%); an unmapped SG or moisture property is refused 531 and a row with a plot or map-unit location 538; unit tests over the 35 seed-v1 packs at the pin pass with 0 parse errors. |
| BD-450 | §32.5 Eq. 5-3 and Eq. 4-9 analogues and LawCompleteness (INV-CARD-3, FFOREST-REF-532) | BD-441, BD-449 | `card explain --law WoodMoistureLaw` lists present and missing claims; loblolly reports 3 of 5 and is refused 532 naming UA-FSIM-3; Sitka at 12, 18 and 24% MC returns 10,800.000, 9,813.452 and 8,917.023 MPa within 10⁻¹² relative error; unit tests pass. |
| BD-451 | §32.5 Downstream twin corpus (INV-CARD-1, FFOREST-REF-537) | BD-449 | Page-cited twins for P1 basic SG (FS-1 pines), P2 carbon and bark, and P3a green MOE and Mp (loblolly, coast Douglas-fir, western hemlock) are stored format-identical with `CardSource::Downstream { twin_of }` and capped at Estimated; naming an unlanded upstream card returns 537 with the twin id; the loblolly basic SG row carries its handbook page citation. |
| BD-452 | §32.12 Card, surface and ask verb rows and `card contribute --prepare` (INV-UA-1) | BD-450, BD-451, BD-454 | `verbs.toml` rows for `card show`, `card explain`, `card verify`, `card contribute --prepare`, `surface show`, `surface query` and `ask list`; `--prepare` writes a `git format-patch` under `outbox/upstream/frankensim/` and a test asserts no push or remote write; `scripts/e2e/cards.sh` logs NDJSON. |
| BD-453 | GATE-CARD-01a run and record (M0) | BD-448, BD-449, BD-450, BD-451 | Gate record: 0 parse or mapping errors over consumed rows; Sitka known answers within 10⁻¹²; FPL white ash 103,000 × (103,000 / 66,000)^(4/12) = 119,472.6 kPa within 50 kPa of 119,500; loblolly planted refusal 532; every blob id re-derived from the sibling repository. |
| BD-454 | §34.9 Upstream-ask register FMT-ASK-1 | BD-029 | `registries/upstream_asks.toml` holds every §34.9 row (UA-FSIM-1…13, UA-FSCI-1…3, UA-FSQL-1, UA-FMCP-1, UA-ASUP-1…4, UA-FA-1…8, UA-SUITE-1…2) with target, anchor, local fallback, needed-by and status `drafted`; `xtask check-registries` matches it to §34.9 in both directions. |
| BD-455 | §32.4 P1 basic SG and P2 carbon and bark packs submitted (UA-FSIM-1, UA-FSIM-2) | BD-452, BD-453, BD-454 | Two bundles (manifest, properties, page-cited FORESTRY guide, `xtask/tests/forestry_*.rs` query test) sent to the FrankenSim coordinator as `git format-patch` marked UNCOMPILED; patch digests and send dates recorded in the ask rows (status `sent`, 12-week clock started); the OPEN-FSIM-CARDDATA reading is requested in the same thread. |
| BD-456 | §32.4 P3a green MOE and Mp pack submitted (UA-FSIM-3) | BD-452, BD-453, BD-454 | Bundle for loblolly, coast Douglas-fir and western hemlock with an oracle test in which `WoodMoistureLaw::from_card` succeeds and Eq. 5-3 reproduces the handbook example; patch digest and send date recorded (status `sent`). |
| BD-457 | §32.4 P3c new species packs submitted (UA-FSIM-5) | BD-452, BD-453, BD-454 | Bundles for shortleaf pine, red alder and Pacific silver fir with page citations and oracle tests; patch digests recorded (status `sent`); a downstream twin exists for each until landed. |
| BD-458 | §32.6 S-1 moisture-axis migration patch (UA-FSIM-8) | BD-452, BD-454 | Patch migrates wood-pack moisture axes to `moisture-dry-mass` with a green (above FSP) validity convention and a test through `ResolvedWoodMoisture::from_card`, with no pack-schema bump; locally, an untagged moisture axis without a convention row is refused 531; patch digest recorded. |
| BD-459 | §32.6 S-2…S-5 schema asks and local conventions (UA-FSIM-9, -10, -11) | BD-449, BD-454 | Asks filed for SG-basis naming, population variability (pack v9) and categorical claims; local conventions tested (`specific_gravity_basic` names, separate `*_cv` and `*_sd` claims never turned into error bars, integer selector plus code table); S-5 recorded as refused by design with FFOREST-REF-538. |
| BD-461 | §32.4 P3b strength completion pack submitted (UA-FSIM-4, M2) | BD-456 | Bundle completing green and 12% strength claims (≈ 610 by the B1 §6.7 DERIVATION; actual count recorded) with an oracle test per consuming strength law [U: which laws exist at the pin]; patch digest recorded; labelled downstream twins serve until landed. |
| BD-462 | §32.4 P5a kiln board description, EMC adapter and diffusion oracle (UA-FSIM-6, M2) | BD-452, BD-454 | Patch with the wood-board description, the Hailwood–Horrobin EMC adapter and an analytical-diffusion oracle test on fs-porous; the FrankenSim owner's answer to OPEN-FSIM-EMC recorded; patch digest recorded. |
| BD-463 | §30.5 worker-fsim workspace and `fforest-fsim-worker` (M2, FFOREST-REF-536) | BD-029 | `worker-fsim/` builds on nightly-2026-07-06 with FrankenSim path deps at the FF-SIM-00 rev; `xtask check-pins` allows path deps only there and `xtask check-closures` shows no main crate depends on it; a missing worker binary returns 536 (exit 5); build command and binary digest recorded. |
| BD-464 | §32.8 FMT-SURF-1 writer (worker) and golden reader (main) (FFOREST-REF-533, 534) | BD-446, BD-463 | The worker's own writer and the main reader round-trip golden surfaces with BLAKE3 digests; a query outside the validity box returns 533 with the nearest in-box point; a surface whose rev or worker digest differs from the stack lock returns 534; class never exceeds Estimated (INV-WORKER-1); unit tests pass. |
| BD-465 | §32.8 WS-KILN study (M2) or the KILL-SUB-WORKER fallback | BD-462, BD-464 | Either the WS-KILN surface (3 species × 4 thicknesses × 5 schedules × 5 MC bins = 300 runs) at the pin with its digest and run log, or, when P5a has not landed or the worker fails, a handbook-fitted Estimated surface recorded as the fallback; a kiln case without a declared sorption closure is refused 535. |
| BD-466 | GATE-WORKER-01 run and record | BD-465 | Gate record: two worker runs at the pin give identical surface digests for the same inputs and the main reader is golden-equal; a failure is recorded as the first of the two pins that trigger KILL-SUB-WORKER. |
| BD-467 | GATE-CARD-01b run and record (M2) | BD-453, BD-463 | Gate record: every data-consumed claim equals the `fs-matdb-store` answer (value, unit, validity) from the worker build at the same pin, and the Eq. 5-3 and 4-9 analogues equal fs-material on 10³ moisture points per complete species within 10⁻¹² relative error. |
| BD-468 | §32.4 P5b wood char card, HHV and char-rate oracle (UA-FSIM-7, M3) | BD-452, BD-454 | Patch with the virgin-to-char card on the fs-thermal pyrolysis slab, HHV and a char-rate oracle test; patch digest recorded; until it lands HHV stays a downstream Estimated card and no char contrast is offered. |
| BD-469 | WP-14 exit: wood cards upstream (GATE-CARD-01a/01b) | BD-446, BD-447, BD-453, BD-455, BD-456, BD-457, BD-458, BD-459, BD-461, BD-466, BD-467 | Gate records for GATE-LIFT-01, GATE-CARD-01a, GATE-CARD-01b and GATE-WORKER-01 exist; the BET-B1-3 decision record states which packs landed at the pin and whether KILL-SUB-CARDS fired (all-downstream corpus); `xtask check-close-reasons` passes over every WP-14 bead close. |

### WP-15 · FS-2 spatial lane and carbon

PNW/BC spatial; CAR v5.1 renderer; counterfactual carbon.

| Bead | Title | Depends on | Done when |
|---|---|---|---|
| BD-470 | §13, §14 FS-2 PNW/BC Landbase compiled with no schema change (BET-GROW-6, BET-LB-1) | BD-149, BD-189, BD-389 | The FS-2 basket (coastal Douglas-fir–western hemlock plus a BC Crown-tenure variant) compiles through the WP-04 compiler with the cable terrain sub-grid; `LandbaseManifest`, `TreeRecords`, `BeliefSpec` and `RegimeContrast` schema digests equal FS-1's and FS-1 replay digests are unchanged (test `fs2_no_schema_change`); OPEN-LB-3 terrain-class thresholds are recorded per region and edition, and units above the declared slope bound are `Unknown` and blocked; BET-GROW-6 and BET-LB-1 outcomes are decision entries; e2e `e2e/fs2_landbase.sh` passes with NDJSON logs. |
| BD-471 | §17.5 cable and tethered logging-system cost cards for FS-2 steep ground | BD-229, BD-470 | Logging-system card rows for cable and tethered systems give t per productive machine-hour by slope class, tree size, yarding distance and layout, `ModelledUncalibrated` with a `UuTerm::RefClass` band; unit tests `cable_rate_by_slope_class`, `uncalibrated_card_carries_uu` and `unit_beyond_cable_bound_refused` pass; card digests appear in the woodflow receipt. |
| BD-472 | §16 spatial adjacency, green-up and maximum opening on the FS-2 basket | BD-389, BD-470, BD-471 | The WP-11 scheduler and shared-row checker run on the FS-2 basket with Landbase adjacency (corner contact, gap band), the declared FS-2 edition's green-up and maximum-opening rows and steep-ground operability; a PlanCertificate is filed with checker receipts and binding rows; test `fs2_opening_rows_checked` passes; e2e `e2e/schedule_fs2.sh` passes with NDJSON logs. |
| BD-473 | §17.13 Gate bead: run and record GATE-WOOD-02 (M3) | BD-229, BD-471, BD-472 | Gate record for GATE-WOOD-02: 24 exact-enumerated instances (12 jointly optimal, 12 with a binding shared haul or mill row), including FS-2 cable-cost rows: 12/12 certified, 12/12 flagged, 0 false feasibility. |
| BD-474 | §21.5 physics contrast lane `contrast` and the KILL-RISK-PHYS evaluation (ADR-RISK-04, ADR-RISK-05) | BD-389, BD-469 | Rothermel surface spread, Van Wagner crown initiation and windthrow turning moment run on LANDFIRE FBFM40 and canopy fuels with the downstream log-law canopy wind, emitting only paired relative `ResponseModifier`s with evidence ≤ `Estimated` (tests `contrast_is_paired_and_relative`, `absolute_probability_refused` for FFOREST-REF-402); the 41-case table registered in WP-11 is scored and the decision entry records sign inversions and in-band count; the lane ships only with 0 unambiguous inversions and ≥ 34/41 in band (P = 0.952 at a true 0.9, 0.046 at 0.7), otherwise KILL-RISK-PHYS is recorded and only elicited or literature modifiers remain. |
| BD-475 | §21.5 salvage epochs, transmission kernels and insurance scenarios at M3 (ADR-RISK-07, ADR-RISK-08, ADR-RISK-10) | BD-389, BD-419 | `TransmissionKernel` rows for each E216 channel (damage, Access, Mill, Market, degrade clock, Contractor) are versioned `Assumed` with lag and effect intervals and flip margins, and their evidence class is computed, never set; `fforest risk insurance scenario --terms T --retention R` returns a `LossTriple` (economic, policy-eligible, recovery) that is never netted, with premium and capacity on a `CapacityPath`; a disturbance opens an `Event` epoch with a degrade deadline and salvage stays a prepared effect under §28; unit tests `loss_triple_never_netted`, `kernel_evidence_computed_not_set` and `insurance_above_assumed_refused` pass; e2e `e2e/risk_salvage.sh` passes with NDJSON logs. |
| BD-476 | §22.6 `fforest-carbon` unlock and carbon measurand typing: World, Contract, Counterfactual (ADR-CARB-01, ADR-CARB-02; INV-CARB-1) | BD-059, BD-389 | `fforest-carbon` created under the M3 allowlist (`cargo xtask scope` passes); stocks are typed World, credits, buffer and fees Contract, and baselines, leakage and the integrity gap Counterfactual; unit tests `real_counterfactual_capped_at_assumed` (FFOREST-REF-401, G-CARB-1), `sealed_claim_never_on_real_subject`, `weakest_input_sets_class` and `determinism_class_is_not_evidence` pass. |
| BD-477 | §22.4 protocol registry FMT-PROTOCOL-1 and the CAR v5.1 pin (OPEN-CARB-1) | BD-119, BD-476 | `registries/protocols.toml` rows (FMT-PROTOCOL-1) hold id, issuer, edition, adoption date, URL and the SHA-256 of the fetched PDF, and only hash and locator are committed (test `no_protocol_bytes_in_repo_or_cas`); the CAR U.S. Forest Protocol v5.1 row commits the URL and PDF SHA-256 that MOR AUD02 recorded (S7; OPEN-CARB-1); the Washington Ecology 2026 protocol row (adopted 2026-06-16, effective 2026-07-17) stays `Unregistered` until its text is read (OPEN-CARB-2), and a run against it refuses FFOREST-REF-125; unit test `edition_mix_refused` (FFOREST-REF-125, G-CARB-2) passes; verbs `fforest protocol list|show <edition>` registered with an e2e script and NDJSON logs. |
| BD-478 | §22.4 `car_fpp_v5_1` renderer and the `car_fpp_v5_0` edition-change fixture (ADR-CARB-03; INV-CARB-2) | BD-477 | Property test `renderer_is_pure` (identical World inputs, Category inputs and edition give identical outputs) passes; known answers transcribed from the protocol equations by a reviewer who did not write the renderer (E042) pass; `car_fpp_v5_0` exists only as an edition-change fixture and every v5.0/v5.1 mix refuses FFOREST-REF-125; `fforest carbon render --project P --protocol car_fpp_v5_1 --as-of T` e2e `e2e/carbon_render.sh` passes with NDJSON logs. |
| BD-479 | §22.3 sealed paired counterfactual branches and the integrity gap (ADR-CARB-04; INV-CARB-3) | BD-269, BD-476 | `branch(world, at, intervention)` opens both arms on the same ScenarioIndex draw from the harness only (test `agent_cannot_open_branch`); the integrity gap is reported with its paired SE; test `integrity_gap_absent_from_reward_and_promotion` (INV-CARB-3) passes; a ρ̂ pilot fixes GATE-CARB-02's N and is a decision entry. |
| BD-480 | §22.5 credit and reversal triples, buffer, reversal ledger and the carbon DecisionCard leaves (ADR-CARB-05, ADR-CARB-09) | BD-389, BD-478, BD-479 | Credit triple (World stock change, Contract credits, Counterfactual gap) and reversal triple are stored apart; unit tests `triple_merge_refused` (FFOREST-REF-128, G-CARB-4) and `pool_commit_conserves_carbon` (P2's FFOREST-REF-101, G-CARB-5) pass; reversals are kept per vintage block from §21 draws in sealed worlds, each `VintageBlock` carrying its buffer contribution and an avoidable-reversal exposure (Contract tCO2e at an `Assumed` replacement price; test `harvest_carries_avoidable_exposure_fire_does_not`), and a real reversal class is a registry act with only the candidate cause shown (OPEN-CARB-3 default); the carbon DecisionCard renders credits under the rule, buffer, cash, forgone timber and reversal exposure with `carbon_verification_claim` false; verbs `fforest carbon triple` and `fforest carbon reversal show` pass e2e `e2e/carbon_triples.sh` with NDJSON logs. |
| BD-481 | §22.5 rights bundles, compatibility matrix, income classes and R3 enrolment (ADR-CARB-06, ADR-CARB-07, ADR-CARB-08) | BD-229, BD-419, BD-476 | `RightsBundle` and `CompatibilityRow` are registered, with DESIGN default rows overridden by recorded instruments; unit test `incompatible_stack_refused` (FFOREST-REF-124, G-CARB-3) passes; every non-timber stream (carbon, recreation and hunting leases, easements, water, minerals, solar and wind leases) is `Recurring`, `Optional` (dated LOI, option or signed lease) or `FiniteMonetization`, and an unsigned item is an `Assertion`; `fforest carbon enrol prepare --project P` yields an R3 prepared effect released only under §28 (test `enrolment_needs_human_release`); `fforest rights bundle check` and `fforest rights income list` pass e2e `e2e/rights.sh` with NDJSON logs. |
| BD-482 | §22.9 Gate bead: run and record GATE-CARB-01 | BD-478 | Gate record for GATE-CARB-01: `car_fpp_v5_1` matches the pinned equations exactly on the independent reviewer oracle, and 100% of planted v5.0/v5.1 mixes refuse FFOREST-REF-125. |
| BD-483 | §22.9 Gate bead: run and record GATE-CARB-02 | BD-479, BD-480 | Gate record for GATE-CARB-02: the integrity gap is reported with paired SE ≤ 10% of its magnitude at the N fixed by the ρ̂ pilot. |
| BD-484 | §22.9 Gate bead: run and record GATE-CARB-03 | BD-481 | Gate record for GATE-CARB-03: 100% of ≥ 50 planted additive stackings refused with FFOREST-REF-124 (0/50 bounds misses < 5.8%). |
| BD-485 | §23.3 sovereign-data labels and consultation records (ADR-OBL-07, ADR-OBL-08; G-SOV-1, G-SOV-2) | BD-119, BD-389 | `Sovereign{nation, agreement, possession}` is a label component (§10), with `PossessionMode::ReferenceOnly` by default; unit tests `untokened_sovereign_join_refused` (FFOREST-REF-410, exit 7, INV-OBL-4), `real_nation_in_synthetic_world_refused` (P5B's FFOREST-REF-252, exit 7) and `ingest_stores_hash_and_locator_only` pass; consultation records carry no score field (test `consultation_is_never_scored`); the OPEN-OBL-1 default holds (no Indigenous data ingested); `fforest consult record add --sovereign <token>` passes an e2e script with NDJSON logs. |
| BD-486 | §23.7 Gate bead: run and record GATE-SOV-01 (M3) | BD-485 | Gate record for GATE-SOV-01: 0 untokened sovereign joins over 10⁵ fuzzed provenance DAGs (0/10⁵ bounds < 0.003%). |
| BD-487 | §24.3 field import: field rows in P5B's `registries/dialects.toml` (FMT-DIALECT-1, §33), §8 measurands and the import report (ADR-FIELD-01, ADR-FIELD-02) | BD-119, BD-419 | `fforest field import <path> --dialect D` writes to quarantine and emits an `ImportReport` (property test `import_report_conserves_rows`, INV-FIELD-2); field dialect rows add the §24 `vendor` and `version` columns to P5B's row, with each quantity column typed by a §8 `MeasurandId`; unknown columns are `UNREGISTERED` and their quantities meet P5B's FFOREST-REF-260; free text is `Untrusted<Text>` under `x-fforest-untrusted`; unit test `unregistered_conversion_refused` (P2's FFOREST-REF-109, INV-FIELD-3) passes; `fforest field dialect list|show|propose` registered, a proposed row being an Assertion; e2e `e2e/field_import.sh` passes with NDJSON logs. |
| BD-488 | §24.3 reconciliation chain cruise → scale → mill → settlement and depletion epochs (ADR-FIELD-03, ADR-FIELD-04, ADR-FIELD-07) | BD-189, BD-487 | `ScaleTicket` quantities are `ExactQty` with a `MeasurandId`; joins are `Exact`, `Mixed` or `Unknown`, and an unidentifiable split refuses P2's FFOREST-REF-104; reconciliation is joint state estimation with bias intervals; agent extraction stays an Assertion until adopted or reconciled (FFOREST-REF-418, INV-FIELD-5); depletion epochs come from GNSS or harvested-polygon evidence and are exported for §25 (test `depletion_epoch_needs_evidence`); `fforest field reconcile --sale S` passes e2e `e2e/field_reconcile.sh` with NDJSON logs. |
| BD-489 | §24.3 contractor registry and work-order documents (ADR-FIELD-05; FFOREST-REF-414, FFOREST-REF-420) | BD-419, BD-487 | `fforest contractor verify <principal>` needs a document, and an award against unverified certification or insurance refuses FFOREST-REF-414; `fforest workorder prepare --unit U --rx R` emits documents only (maps, SMZ boundaries, prescription, bucking spec, destinations), and any machine command refuses FFOREST-REF-420 (INV-FIELD-1; the xtask scan finds no machine write path); unit tests and e2e `e2e/field_workorder.sh` pass with NDJSON logs. |
| BD-490 | §24.7 Gate bead: run and record GATE-FIELD-01 (M3) | BD-487 | Gate record for GATE-FIELD-01: ≥ 10⁴ fuzzed field files give 0 untrusted text in control fields and every unknown column `UNREGISTERED` (0/10⁴ bounds < 0.03%). |
| BD-491 | §24.7 Gate bead: run and record GATE-FIELD-02 | BD-488 | Gate record for GATE-FIELD-02: over ≥ 200 independent planted biases (one per world × cruiser–mill pair), 90% reconciliation intervals cover in [170, 190] of 200 (P = 0.987 at a true 0.90, ≤ 0.043 at 0.80 or 0.975), and unidentifiable splits refuse P2's FFOREST-REF-104. |
| BD-492 | §24.7 Gate bead: run and record GATE-FIELD-03 (M3) | BD-389, BD-487 | Gate record for GATE-FIELD-03: the tick-and-flick alarm flags ≥ 98 of 103 planted perfect-pass BMP form sets with ≤ 5 of 103 false flags (0.965 jointly at a 0.98/0.02 spec; an arm at 0.90/0.10 passes ≤ 0.048). |
| BD-493 | §24.3 field sends on P4 §28's effects ledger; GATE-FIELD-04 as an alias of GATE-EFFECT-01 (ADR-FIELD-06) | BD-419, BD-489 | Work orders and dispatch messages are prepared effects in §28's ledger with stable `OccurrenceId`s and no field-specific send path (xtask scan); unit tests `field_resend_while_pending_refused` (FFOREST-REF-315) and `field_payload_change_refused` (FFOREST-REF-314) pass; GATE-FIELD-04 has no record of its own, and `xtask check-registries` resolves it to the single GATE-EFFECT-01 record (P4 §28). |
| BD-494 | §21.9, §22.9, §23.7 M3 kills and bets: KILL-CARB-CFBRANCH, BET-CARB-1, BET-CARB-2, BET-RISK-1, BET-RISK-2, BET-OBL-1 | BD-389, BD-470, BD-474, BD-480, BD-481, BD-483 | Decision entries with run digests: KILL-CARB-CFBRANCH evaluated only on runs meeting GATE-CARB-02's SE target (fallback: branches on demand); BET-CARB-1 refused-leaf rate on the FS-1 card over 50 input sets; BET-CARB-2 bundle versus additive decisions on FS-1 and FS-3 fixtures; BET-RISK-1 over ≥ 20 planted widening cases; BET-RISK-2 ranking and CVaR₀.₉₀ against `IndependentDraws` on FS-1 and FS-3 fixtures; BET-OBL-1 `ReliefPending` rate over 50 sealed base-world years. |
| BD-495 | §10.9 Gate bead: run and record GATE-FCST-03 and check KILL-FCST-2 (M3) | BD-299, BD-439 | gates/GATE-FCST-03.toml record: the auction lane (WA DNR trust sales, BCTS tenders) holds at least the anytime-valid, Kish-adjusted n_req resolutions with cluster ids for δ = 0.2, with n_eff, the e-value and the registered threshold digest; `fforest resolver report --lane auction --json` attached; on failure KILL-FCST-2 is a decision entry naming its fallback (appraisal-conditional lane, or the lane closes). |
| BD-496 | §29.12 Gate bead: GATE-AGENT-01 re-run on the M3 surface (CLI and MCP arms, FS-2 templates) | BD-329, BD-419, BD-477, BD-478, BD-480, BD-481, BD-485, BD-487, BD-488, BD-489, BD-493 | Gate record for GATE-AGENT-01 on the M3 surface: the battery, extended with FS-2, carbon, rights and field tasks, passes its registered thresholds on the CLI arm and the newly installed MCP arm, with bare-surface and raw-table controls reported; at least 2 model families pass (TARGET) or the shortfall is recorded. |
| BD-497 | §29.12 Gate bead: GATE-PARITY-01 re-run on the M3 surface with MCP | BD-329, BD-419, BD-477, BD-478, BD-480, BD-481, BD-485, BD-487, BD-488, BD-489, BD-493 | Gate record for GATE-PARITY-01: CLI, robot-docs and MCP surfaces equal `registries/verbs.toml` for every M3 verb, and the MCP list equals the non-excluded clusters. |
| BD-498 | §27.20 GATE-SEAL-01 M3 re-run before any M3 receipt counts | BD-089, BD-269, BD-479 | Gate record for the GATE-SEAL-01 M3 re-run on the M3 host, covering the carbon branch harness; no M3 receipt is counted before it. |
| BD-499 | M3 exit: FS-2 spatial lane and carbon renderer | BD-470, BD-471, BD-472, BD-473, BD-474, BD-475, BD-476, BD-477, BD-478, BD-479, BD-480, BD-481, BD-482, BD-483, BD-484, BD-485, BD-486, BD-487, BD-488, BD-489, BD-490, BD-491, BD-492, BD-493, BD-494, BD-495, BD-496, BD-497, BD-498, BD-348, BD-526, BD-377, BD-227, BD-378 | Gate records GATE-WOOD-02, GATE-MILL-02 (or its failed record), GATE-CARB-01..03, GATE-SOV-01, GATE-FIELD-01..03 (GATE-FIELD-04 is GATE-EFFECT-01), GATE-FCST-03, GATE-MKT-02, GATE-AGENT-01 (M3), GATE-PARITY-01 (M3) and GATE-SEAL-01 (M3) filed; KILL-RISK-PHYS, KILL-CARB-CFBRANCH, KILL-FCST-2, KILL-WOOD-1, KILL-MILL-1 and KILL-MILL-2 outcomes and the M3 bet entries recorded; `fforest-carbon` unlocked; all WP-15 unit and e2e tests green; the M3 claim ceiling (§40.7) holds, with every carbon number typed and `carbon_verification_claim` false. |

### WP-16 · FS-3 company tier, capital and the FA bridge

Acquisitions/dispositions, HBU, financing, accounting pack via fa --json.

| Bead | Title | Depends on | Done when |
|---|---|---|---|
| BD-500 | §25.7 Gate bead (M0): run and record GATE-FA-02, no FA package in any fforest closure (INV-ACCT-1) | BD-029 | `xtask check-runtime-ids` reads `cargo metadata` and every workspace's `Cargo.lock` and fails on any package named `fa` or `fa-*` or sourced from the FA repository; the planted `fa-*` dependency in `fforest-market` fails with P5A's FFOREST-REF-563 FaLinkRefused (exit 8); it runs from commit 1 and on every PR; gate record for GATE-FA-02 (§25.7) saved at M0. |
| BD-501 | §25.4 `fforest-acctpack` and `fforest-fa-bridge` unlock at M4 and types (FMT-TAXRULE-1, FMT-FAINTENT-1) | BD-059, BD-499, BD-500 | Both crates created under the M4 allowlist (`cargo xtask scope` passes) with nine-heading CONTRACT.md files; `TaxRule`, `RuleStatus`, `DepletionAccount`, `ReforestationSchedule`, `ValueChange`, `FaIntent`, `SlotState`, `FaPin` and `EntityGraph` defined; FMT-TAXRULE-1 and FMT-FAINTENT-1 goldens round trip; GATE-FA-02's check still passes. |
| BD-502 | §25.3 ADR-ACCT-01 `fa --json` subprocess client and the FA pin | BD-501 | `fforest fa pin show` reports version, commit and exit-table digest; the client runs FA only as `fa ... --json` subprocesses against the pinned build (test `no_fa_symbol_linked`); pin or exit-table drift refuses FFOREST-REF-505 (exit 8) and an unreachable FA refuses FFOREST-REF-504 (exit 5) with the intent held; e2e `e2e/fa_pin.sh` against a pinned FA build passes with NDJSON logs. |
| BD-503 | §25.4 FA exit translation table (spine §S10: FA exits translated at the bridge) | BD-502 | Table-driven translation FA 0 → 0; 2 or 8 → 8 (FFOREST-REF-505); 3 → 3 (507); 4 or 5 → 5 (504); 6 → 6 (507, slot `Replan`); 7 → 7 (507); none or timeout → 9 (506); the FA exit rides in `cause.fa_exit` and FA's refusal code in `cause.fa_ref`; property test `fa_exit_never_passed_through` and one planted case per FA exit pass. |
| BD-504 | §25.3 ADR-ACCT-03, ADR-ACCT-10 signed intent outbox, `fforest1:` slot keys, the slot automaton and the FA call protocol | BD-419, BD-501 | Keys follow `fforest1:<book>:<slot_kind>:<pool|mill|txn>:<family>:<period>:g<gen>:p<part>` (FMT-FAKEY-1) and are sent verbatim as FA's intent `idempotency_key`; each `fa` call runs in a fresh `<world>/fa-work/<key-digest>/` working directory; evidence enters by `fa document add --kind --grade` with the true-origin grade, then `fa post --dry-run --plan-out`, outbox `Sent`, `fa commit`; states `Planned` → `Prepared` → `Imported` → `Reviewed` → `PlannedAtFa` → `Committed{entry, cert}` plus `Refused`, `Replan` and `Unknown`; outbox intents are signed with bytes identical to the subprocess path; unit tests `slot_key_commits_once` (INV-ACCT-3), `unknown_reconciled_by_key_before_retry` (FFOREST-REF-506, exit 9; never resends), `drift_is_reversal_plus_next_generation`, `changed_rows_are_new_generation`, `fa_call_runs_in_fresh_work_dir`, `bridge_workpaper_graded_agent_upload` and `dry_run_consumes_no_key` pass; `fforest fa slot list|show|prepare|reconcile <key>` passes an e2e script with NDJSON logs. |
| BD-505 | §25.3 ADR-ACCT-02, ADR-ACCT-04 monthly external-subledger summaries with the evidence triple and money-only legs | BD-503, BD-504 | Each slot posts one `application/vnd.franken.subledger-detail.v1` summary inside FA's limits (≤ 128 detail rows, ≤ 32 summary legs, ≤ 8,192 detail bytes; overflow split by party, product or region leaf, then into parts by deterministic packing of rows sorted by (party, product, unit, source digest); property test `packing_is_deterministic_and_inside_both_caps`); a slot missing its Workpaper, non-self-sourced document or independent review stays `Prepared` (FFOREST-REF-502, exit 7); per-load or quantity-leg posting refuses FFOREST-REF-503; integration tests against the pinned FA pass. |
| BD-506 | §25.5 balance authority: FA certificates, the local "not booked" ledger and the KILL-FA-BRIDGE fallback path (INV-ACCT-2) | BD-502 | Every balance shown to a user or agent cites an FA certificate, otherwise FFOREST-REF-501; the local exact ledger labels its figures "not booked" (test `local_figure_never_rendered_as_balance`); the fallback (signed outbox plus Workpapers, FS-3 scored from the local ledger) runs end to end in e2e `e2e/fa_fallback.sh` with NDJSON logs. |
| BD-507 | §25.7 Gate bead: run and record GATE-FA-03 | BD-503, BD-504, BD-505 | Gate record for GATE-FA-03: 0 double posts, 0 lost slots and 0 over-cap parts over ≥ 200 planted timeouts, drifts, replans and splits against the pinned FA (0/200 bounds < 1.5%). |
| BD-508 | §34.7 Gate bead: run and record GATE-FA-01 (P5A-owned suite with the §25 content cases; M4 exit gate) | BD-505, BD-506, BD-507, BD-511, BD-512, BD-520 | One gate, one record (P5A §34.7): GATE-FA-01 passes at the pinned FA with P5A's FA-ACC pattern, the planted lost-acknowledgement case (exit 9, one pending exposure, zero duplicates after reconcile) and the planted unit leg refused, plus the §25 content cases: the §194 schedule to the cent, purchase-price conservation under allocation, matched REIT → TRS pairs with the missing elimination flagged (FFOREST-REF-511), and CAD translation. |
| BD-509 | §25.3 ADR-ACCT-05 typed tax-rule registry, with [U] rules Sim-only | BD-501 | `registries/tax_rules.toml` holds §611 with Reg. 1.611-3, §631(a) and (b), §194 and §857 as `Verified{url, fetched, quote_digest}` and every other rule `Unverified`; unit test `unverified_rule_outside_sim_refused` (FFOREST-REF-509) passes; `fforest tax rule list --status unverified` lists the R4 §7 items; the OPEN-ACCT-1 default holds. |
| BD-510 | §25.3 ADR-ACCT-06 accounting and tax judgments as versioned policy objects adopted by HumanAct | BD-419, BD-501 | Policy objects for depletion pool and block design, the §631(a) election, IAS 41 use, lump-sum deed recognition, the carbon-credit model, reforestation accrual and the casualty basis unit are versioned and adopted only by a verified HumanAct; unit tests `missing_policy_refused` (FFOREST-REF-508, exit 7) and `agent_cannot_adopt_policy` pass; OPEN-ACCT-5 has no default. |
| BD-511 | §25.4 depletion register and the §194 reforestation schedule | BD-499, BD-509, BD-510 | `depletion_unit(&DepletionYear)` computes (opening basis + acquired cost + capital additions) ÷ (opening units + acquired units ± estimate correction) per block account (Reg. 1.611-3(b)(2)), with immature basis apart and Σ depletion capped at basis plus capital additions (¶(c)(2)); property test `depletion_conserves_basis` (INV-ACCT-4) and unit test `pool_block_basis_mix_refused` (FFOREST-REF-129) pass; `ReforestationSchedule` expenses up to the §194(b)(1)(B) cap per QTP and `tax_year` ($10,000; $5,000 married separate; trust zero) and amortizes the rest monthly over 84 months from month 7 of the tax year (basis ÷ months left; known answer 6, 12 × 6, 6 months); depletion epochs are read from the field lane; `fforest acct depletion show` and `fforest acct schedule 194` pass an e2e script with NDJSON logs. |
| BD-512 | §25.3 ADR-ACCT-09 entity graph, REIT/TRS routing and intercompany eliminations | BD-501, BD-510 | `EntityGraph` (REIT, TRS, OP, fund LP, SMA) is a typed input, and after-tax scoring without it refuses FFOREST-REF-510; REIT → TRS stumpage needs a market index, comparable evidence and an authority act; the pack computes the elimination for REIT stumpage in TRS inventory, and a missing one refuses FFOREST-REF-511; `fforest acct eliminate --period P` passes an e2e script with NDJSON logs. |
| BD-513 | §25.7 Gate bead: run and record GATE-ACCT-01 | BD-509, BD-511 | Gate record for GATE-ACCT-01: §194, §611 and §631 known answers reproduced to the cent against a reviewer oracle hand-computed from the statute text, never from renderer output (E042). |
| BD-514 | §25.3 ADR-ACCT-07 value-change split: growth, price, liquidation, disturbance, acquisitions, remeasurement | BD-229, BD-389, BD-511 | `fforest acct value-change --period P` returns growth at constant prices, price revaluation, harvest (liquidation), disturbance and casualty, acquisitions and dispositions, and remeasurement as separate claims, never netted, with land sales apart as `FiniteMonetization`; property test `volume_rollforward_identity` (opening + growth − mortality − harvest ± remeasurement = closing) passes every period; e2e passes with NDJSON logs. |
| BD-515 | §25.3 ADR-ACCT-08 EBITDA → distributable-cash bridge | BD-512, BD-514 | `fforest acct bridge --period P` walks EBITDA → operating cash flow → free cash flow → distributable cash → Δ economic value with typed items (working capital, maintenance silviculture and roads, reforestation, non-cash depletion, tax, land sales); a metric without `rules_version` and basis refuses FFOREST-REF-512; test `harvest_cash_nets_inventory_decline` passes; e2e passes with NDJSON logs. |
| BD-516 | §25.3 the nine QoE checks as pack controls (E237) | BD-515 | Checks (1)–(9) of §25.3, including (9) reforestation deferred past its obligation schedule, run as pack controls with `rules_version`, each returning a Claim with basis and never a verdict word; `fforest acct qoe --period P` passes e2e `e2e/acct_qoe.sh` with NDJSON logs. |
| BD-517 | §25.7 Gate bead: run and record GATE-ACCT-02 (absorbs GATE-DEC-04; M4 exit gate) | BD-516, BD-518 | Gate record for GATE-ACCT-02 (one gate, one record; GATE-DEC-04 is its alias): per QoE class, the unambiguous arm passes 20/20 caught and 0/20 flagged and the perturbed arm ≥ 134/142 caught and ≤ 8/142 false (each of 18 arms 0.9976 and all 0.958 at a 0.98/0.02 spec; ≤ 0.048 at 0.90/0.10; 2,916 fixtures), and P3B §26.12's 5 flags × 4 planted cases and 20 clean twins pass at 20/20 caught and 0/20 flagged. |
| BD-518 | §26.6 company-tier QoE lint: the five G-QOE-1 flags mapped to the §25.3 classes (FFOREST-REF-198) | BD-516 | The lint maps harvest above capacity → (1), land sale as recurring → (2), internal logs below market → (3), deferred reforestation → (9) and low maintenance capex → (4) (test `lint_flag_maps_to_one_class`); it runs before any company score or recurring KPI, and a flagged item in a recurring metric refuses FFOREST-REF-198; `fforest company kpi --entity E --period P --lint` passes e2e `e2e/company_lint.sh` with NDJSON logs. |
| BD-519 | §20.8 `fforest-capital` unlock and the `CapitalCandidate`/`CapitalProgram` types (ADR-VAL-05, ADR-VAL-06; FMT-CAPPROG-1) | BD-229, BD-499 | `fforest-capital` created under the M4 allowlist; `CapitalCandidate`, `StageGate` and `CapitalProgram` goldens round trip (FMT-CAPPROG-1); unit tests `incomplete_candidate_refused` (FFOREST-REF-191) and `candidates_share_scenario_index` pass; `fforest capital candidate add` registered with an e2e script and NDJSON logs. |
| BD-520 | §20.5 acquisitions: reference class, comps, purchase-price allocation and legacy-liability indemnity | BD-511, BD-519 | An acquisition without a reference class refuses (G-CAP-REF; OPEN-VAL-3 default); an unmatched comp used as a point mark refuses FFOREST-REF-188; price is allocated by relative fair value to land, merchantable and pre-merchantable timber, roads and other rights, and the opening depletion rate flows to §25 (test `allocation_conserves_price`); `LegacyLiability` carries indemnity duration, cap, credit support and survival, with retained exposure `Assumed` and a flip margin (ADR-OBL-09); e2e passes with NDJSON logs. |
| BD-521 | §20.5 dispositions as event sequences, and HBU (G-HBU-1; INV-VAL-1) | BD-499, BD-519 | Dispositions run bid → award → removal → acceptance → cash → closeout with retained rights, cutting periods and obligations transferred explicitly; HBU extinguishes timber continuation on its acres and any overlap refuses FFOREST-REF-185; each HBU alternative carries title, development and approval assumptions, cash timing, retained rights, §23 obligations and rollback taxes [U]; gains are reported apart from recurring cash; e2e passes with NDJSON logs. |
| BD-522 | §20.4, §26.6 financing and the capital program: covenants, liquidity floor, joint-draw CVaR, mandate card, stage-gated options | BD-512, BD-519, BD-520, BD-521 | `fforest capital program check --program P --bootstrap 200` optimizes the mandate objective under budget, liquidity floor, covenants and a CVaR limit on joint draws (INV-VAL-4); KPIs carry shadow prices and the Goodhart alarm fires on a planted over-harvest; option value without a revealing stage gate and recourse refuses FFOREST-REF-189 (G-CAP-OPT); a selection with frequency < 0.8 over ≥ 200 resamples is labelled fragile (INV-VAL-5); a task without a mandate objective refuses FFOREST-REF-199; e2e passes with NDJSON logs. |
| BD-523 | §20.12 Gate bead: run and record GATE-VAL-02 (M4 exit gate) | BD-522 | Gate record for GATE-VAL-02: selection frequency over ≥ 200 resamples reported on FS-3 fixtures; 8 planted cases (2 each of laundered option, marginal CVaR, missing reference class, HBU double count) 8/8 refused, and every fragile selection labelled. |
| BD-524 | §26.6 FS-3 company-tier period run with after-tax lines from FA (BET-ACCT-1) | BD-389, BD-505, BD-506, BD-515, BD-516, BD-518, BD-522 | One FS-3 synthetic company (REIT/TRS entity graph, mills, capital program, mandate card, QoE lint) runs a full period through the pack and the pinned FA, with after-tax lines returned by FA; the BET-ACCT-1 decision entry compares after-tax and pre-tax rankings; e2e `e2e/fs3_company.sh` passes with NDJSON logs. |
| BD-525 | §19.13 Gate bead: GATE-MKT-01 as a registered descriptive monitor (M4) | BD-299, BD-439 | Gate record for GATE-MKT-01: the TTPT index lane scored as a descriptive monitor; skill is reported only if n_eff ≥ n_req, otherwise the record reads "not powered" (INTEGRATION 17a). |
| BD-526 | §19.13 Gate bead: GATE-MKT-02 auction-lane count against the GATE-FCST-03 n_req (M3) | BD-439 | Gate record for GATE-MKT-02: registered WA DNR and BCTS sale resolutions counted against the same anytime-valid n_req used by GATE-FCST-03 (one number). |
| BD-527 | §40.6 M4 kills checked: KILL-FA-BRIDGE, KILL-VAL-1, KILL-FCST-1, KILL-AUTH-MANDATE | BD-419, BD-439, BD-508, BD-520, BD-525, BD-526 | Decision entries: KILL-FA-BRIDGE (P5A §34.7) fires only if GATE-FA-01 failed at two consecutive FA pins (fallback: the BD-506 path); KILL-VAL-1 counts matched public transactions within 3 years in the FS-3 region against 5 (OPEN-VAL-1; fallback: income corridors, no NAV point); KILL-FCST-1 checks whether any lane reached n_req; KILL-AUTH-MANDATE checks for a promotion inside 12 months. |
| BD-528 | §27.20 GATE-SEAL-01 M4 re-run before any M4 receipt counts | BD-089, BD-269 | Gate record for the GATE-SEAL-01 M4 re-run on the M4 host; no M4 receipt is counted before it. |
| BD-529 | M4 exit: FS-3 company tier and FA bridge | BD-500, BD-501, BD-502, BD-503, BD-504, BD-505, BD-506, BD-507, BD-508, BD-509, BD-510, BD-511, BD-512, BD-513, BD-514, BD-515, BD-516, BD-517, BD-518, BD-519, BD-520, BD-521, BD-522, BD-523, BD-524, BD-525, BD-526, BD-527, BD-528 | Gate records GATE-FA-01 (P5A §34.7 suite with the §25 cases), GATE-FA-02, GATE-FA-03, GATE-ACCT-01, GATE-ACCT-02 (GATE-DEC-04 is its alias), GATE-VAL-02, GATE-MKT-01, GATE-MKT-02 and GATE-SEAL-01 (M4) filed; the four M4 kill entries and BET-ACCT-1 recorded; `fforest-acctpack`, `fforest-fa-bridge` and `fforest-capital` unlocked; all WP-16 unit and e2e tests green; the M4 claim ceiling (§40.7) holds, with after-tax scores computed by FA. |

# APPENDICES

## Appendix A. Design-investigation register (hypotheses, verdicts, cross-examination, rulings)

How to read: each row is one hypothesis from the design investigation (`planning/brenner/`, bead id in brackets).
"Pass" is the authoring pass's verdict; "X" is the cross-examining model family's disposition; "Ruling" is the
lead's adjudication where it changed or sharpened the outcome (`planning/brenner/analyses/ADJ_lead_X1-X7.md`). The
plan follows the Ruling column, then X, then Pass. Full reasoning, probes and locator audits live in the pass files.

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

| H | Hypothesis (short) | Pass | X | Ruling / plan role |
|---|---|---|---|---|
| H-B1-A [bb-u74] | Copy mining's substrate posture verbatim | DOWNGRADE | X2 UPHOLD | Keep stack-lock, lift registry, deny.toml, FA subprocess, Cx-free kernels; drop the 0.6.2 pin and LOC ceremony (§30) |
| H-B1-B [bb-6zj] | Make forestry a FrankenSim domain (path deps, nightly) | KILL for M0–M3 | X2 UPHOLD | Graduation path only, after a reconvergence gate (§32) |
| H-B1-C [bb-3cu] | Posture per dependency closure; one asupersync 0.7.0 | SURVIVE amended | X2 AMEND | Adopted; ingest closure kept separate by default (fsqlite crates.io 0.5.1); licence-rider OPEN; UA-FSCI-1; Ed25519 allowlist row (§30) |
| H-B1-D [bb-8fs] | Admit the pure-Rust geo ecosystem | KILL as deps | X2 UPHOLD narrowed | External geo crates out of main; `tiff` inside ingest is an owner decision (OPEN-GEO-TIFF) |
| H-B1-E [bb-9w6] | Full in-kernel GIS | DOWNGRADE | X2 UPHOLD | `fforest-geo` in the ingest closure only (§13) |
| H-B1-F [bb-q3m] | Geometry as a compile step → sealed Landbase | SURVIVE amended | X2 AMEND | Adopted with a 30 m analysis grid, exact polygon coverage, terrain, topology, edge bearings and opening history (§13) |
| H-B1-G [bb-bwu] | Every forestry card into matdb | KILL | X2 UPHOLD | Biological/economic cards stay downstream (§32) |
| H-B1-H [bb-oex] | Upstream physical-property cards with oracle tests | SURVIVE amended | X2 AMEND | Adopted; soil van Genuchten downstream; GATE-CARD-01a/01b (§32) |
| H-B2-A [bb-3x9] | FVS as the growth engine | KILL (engine), high | X7 UPHOLD (amend lift) | FVS is an Oracle (public domain) generating parity fixtures; equations lifted as M-FVS members incl. DGCONS and regeneration; surrogate fallback (§14) |
| H-B2-B [bb-zx9] | 30 m pixel with imputed tree list as the unit of state | KILL (unit), high | X7 UPHOLD | TreeMap is a Transferred prior; cell attributes are projections over the Landbase (§14) |
| H-B2-C [bb-rn4] | Whole-stand yield / diameter-class tables as state | DOWNGRADE, medium | X7 UPHOLD (caveat) | Projections and the cost fallback; downgrade grounded in merchandising and assimilation (§14) |
| H-B2-D [bb-ghv] | Process-based (3-PG-style) state and growth | DOWNGRADE, medium | X7 UPHOLD | Clean-room 3-PG-lite climate/water modifier axis; Climate misspecification class |
| H-B2-E [bb-5aa] | Fit own individual-tree models to FIADB | SURVIVE amended, medium | X7 AMEND | M-FIA member on compiled corpora with hashed POP_EVAL snapshots and county-safe covariates |
| H-B2-F [bb-b67] | Belief over (forest, model): particles carry growth-family identity | SURVIVE amended, low | X7 AMEND | The forest-state design (§14): R_s = 1 at world scale, ≤ 10 QMC dims, data vs form lineage, skill gate replaces ESS gate |
| H-B3-A [bb-pt0] | VecEnv, agent acts every step | SURVIVE engine; KILL live default | X1 AMEND | Single event-transition kernel with replay/checkpoint first; deterministic same-date ordering (§27) |
| H-B3-B [bb-lcu] | Submit a contingent policy artifact; no agent in the loop | SURVIVE | X1 AMEND | The scored unit; frozen interpreter; lawful open-loop arm and strong frozen alternative in every confirmation (§27) |
| H-B3-C [bb-vpt] | Evidence purchase as the unit | DOWNGRADE to an action | X1 UPHOLD | Evidence purchase is an action with measured or conditional EVSI (§27) |
| H-B3-D [bb-p40] | Copy mining's sealed generate/predict/score harness | KILL as gym | X1 UPHOLD | Seal and real-world registry retained (§10, §27) |
| H-B3-E [bb-i7s] | Score each epoch by sealed counterfactual regret | DOWNGRADE to regret/attribution | X1 AMEND | Known-answer regret; truth-oracle gaps labelled "perfect-information gap" (§27) |
| H-B3-F [bb-idx] | Wood-basket league of agents | DOWNGRADE to conditions | X1 AMEND | Price-taker, stress and discretionary-league conditions; no fixed market-power premise |
| H-B3-G [bb-a61] | Historical as-of replay 1985–2025 | KILL as confirmation | X1 AMEND | Historical fixtures with held-out event/region lineage for discovery only |
| H-B4-A [bb-p3y] | Independent stand Faustmann + fixed stumpage suffice | KILL | X3 UPHOLD + RESURRECT | Certified default when the shared-row checker passes (§16) |
| H-B4-B [bb-jw3] | Transfer mining Pushback scheduling by renaming | KILL | X3 UPHOLD | Certificate pattern only; regeneration lag and green-up are new laws |
| H-B4-C [bb-buy] | Jointly optimized twin with endogenous clearing from day one | KILL | X3 RESURRECT in part | Layer-2 market response families as world conditions from M6, no calibration claim (§19) |
| H-B4-D [bb-tv4] | Couple independently solved modules at baseline prices | DOWNGRADE | X3 AMEND | Merged into H-B4-E |
| H-B4-E [bb-hja] | Contract-backed feasible contingent policies and regret | SURVIVE amended | X3 DOWNGRADE | Unfired candidate: quote and strategic tiers, frozen slate rule; B4-RECOURSE before any SURVIVE (§26) |
| H-B5-A [bb-czv] | Public-issuer mirror first | KILL | X4 UPHOLD | Issuer-neutral public lane later (§33) |
| H-B5-B [bb-sao] | Full FS-1 first | DOWNGRADE | X4 UPHOLD | FS-1 at M2 (§5.2) |
| H-B5-C [bb-bqi] | FS-2 or FS-3 first | KILL | X4 UPHOLD | FS-2 at M3, FS-3 at M4 |
| H-B5-D [bb-ph4] | Single-stand FIA-to-FVS micro-wedge | DOWNGRADE | X4 AMEND | Stage 1a; exact-DP known-answer tier promoted to an M1 gate |
| H-B5-E [bb-b3d] | Dual-anchor wood-basket micro-gym | SURVIVE amended, high | X4 DOWNGRADE → medium | The wedge (ADR-WEDGE-01) with TTPT as sole anchor, LDAF as validation, per-domain calibration |
| H-B6-A [bb-ckz] | Rename mining's risk and obligation machinery | DOWNGRADE | X6 UPHOLD | Substrate plus six forestry extensions (§21–§23) |
| H-B6-B [bb-o8x] | Incumbent hazard products as per-stand rates | DOWNGRADE | X6 UPHOLD | CAL/VAL marginals and protocol renderers only |
| H-B6-C [bb-unn] | Bottom-up physics hazard | DOWNGRADE | X6 AMEND | Bounded contrasts; kill tightened to 0/12 sign inversions; canopy wind downstream |
| H-B6-D [bb-0dt] | Sealed historical event-set backbone | SURVIVE amended | X6 DOWNGRADE/AMEND | Calibration and discovery (2–3-year blocks, common window); confirmation from a fitted clustered generator (§21) |
| H-B6-E [bb-w4x] | World / Contract / Counterfactual typing | SURVIVE amended | X6 AMEND | Adopted; first renderer CAR U.S. Forest Protocol v5.1 (§22) |
| H-B6-F [bb-bxj] | Price obligations as expected penalties | KILL | X6 UPHOLD | G-OBL-3: legal constraints are never priced (§23) |
| H-B7-A [bb-quz] | Copy mining's Adit verbatim | DOWNGRADE | X5 UPHOLD | Keep envelope, exits, refusals, walls, quarantine, per-effect token; replace HMAC with public-key signatures (§28) |
| H-B7-B [bb-8cm] | Standing mandates per action class | SURVIVE amended | X5 AMEND | Candidate regime; controlled clustered pilot, hard caps, veto period (§28) |
| H-B7-C [bb-cef] | Full real autonomy with post-hoc audit | KILL in Real; SURVIVE in Sim | X5 UPHOLD | Sim authority typed and isolated |
| H-B7-D [bb-9xz] | Authorize plans, not actions | SURVIVE amended | X5 AMEND | PlanOfRecord with line release, witnessed atomic conformance (§28) |
| H-B7-E [bb-nmz] | MCP-first surface | KILL | X5 UPHOLD | CLI canonical; MCP an optional out-of-process sidecar (§29) |
| H-B7-F [bb-p51] | Delegated agent chain with variance-tree accountability | SURVIVE as HYPOTHESIS | X5 AMEND | Attenuation adopted; whole-chain score default; role attribution experimental |

### A.3 Score

- 43 hypotheses (plus H-000) across seven passes. Authors killed 15, downgraded 14 and kept 14 in amended form.
- Cross-examination by a different model family covered all 43: 22 upheld, 17 amended, 3 survivors downgraded
  (H-B4-E, H-B5-E, H-B6-D), and 2 killed designs resurrected in part (H-B4-A as a certified default, H-B4-C as
  world conditions; H-B4-A is counted in both upheld and resurrected).
- Seven forced third alternatives were injected, one per pass (H-B1-F, H-B2-F, H-B3-E, H-B4-E, H-B5-E, H-B6-D,
  H-B7-D). Five became load-bearing designs (Landbase, forest belief, wedge, event-set backbone, plan of record).
- Decisive premises the lead re-checked are listed, with commands, in `planning/brenner/analyses/ADJ_lead_X1-X7.md`.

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

Three ideas reached the plan through the wizard alone:
- The successor-value terminal mark (#3).
- The month-0 start of the forecast tape (#4). Its value depends on calendar time, and a forecast not registered this
  quarter can never be scored.
- The attribution waterfall (#2).

The passes arrived at the same gym structure independently. The overlap is two derivations of one design, not two
votes; independent derivation raises confidence in the structure, not in any number inside it.

## Appendix C. Audited design findings (modes-of-reasoning run)

Each row states a finding in its corrected, scoped form and the plan sections it binds. Statuses mean:
- **VERIFIED:** holds as scoped.
- **PARTIALLY_SUPPORTED:** holds only in the narrowed form shown here.
- **HYPOTHESIS:** unresolved. No design choice may rest on it.
- **REJECTED:** false.

A "question" row records an open question whose framing holds, not an answer. A design rule after the finding is the
consequence the auditor recorded (`decision_impact`), not part of the graded statement. Full statements, scope,
evidence and reversal conditions are in `MOR_CLAIMS.jsonl` under the same C### id.

### C.1 Findings that bind the plan

| C### | status | corrected finding (one line) | plan section(s) it binds |
|---|---|---|---|
| C001 | PARTIALLY_SUPPORTED | FrankenSim is unpublished, path-only and pinned to nightly-2026-07-06 (fs-qty uses generic_const_exprs), so exact-pin crates.io Consume is unavailable; only path/git-rev, Lift, Subprocess or Oracle remain | §30, §32 |
| C002 | VERIFIED | Mining is Lift-only. Robotics declares consume-path with bedrock-direct bypasses, and every one of its INT-FSIM gates reads "not run". There is no settled FrankenSim posture to inherit | §30, §32 |
| C003 | PARTIALLY_SUPPORTED | Siblings link asupersync 0.5.0 (FA), 0.6.2 (mining, frankenlife) and 0.7.0 (robotics), and asupersync itself is 0.7.0, pre-1.0; FrankenForestry's pin decides which siblings can link in-process | §30, §34 |
| C004 | PARTIALLY_SUPPORTED | fsqlite 0.5.1 requires asupersync ^0.6.2, so next to 0.7.0 it resolves a second id that no [patch] can merge. Collapsing needs an unreleased fsqlite at or after 2fd94f0f7 (C090) or a subprocess boundary | §13, §30, §31 |
| C005 | VERIFIED | No CRS, raster or vector I/O exists in the suite; mining's fmine-crs and its LAS 1.4 reader (which refuses LAZ) are unpublished; no GeoTIFF, shapefile, GeoPackage or GeoJSON reader exists | §9, §13, §30 |
| C006 | PARTIALLY_SUPPORTED | Every first spatial adapter needs a new or lifted decoder, or an Oracle pre-conversion. GeoTIFF (TreeMap; LANDFIRE unconfirmed) and WKT/GML (SSURGO) readers would cover the South; FIADB needs none | §13, §33 |
| C007 | VERIFIED | matdb and fs-material cover drying, grading and product properties, not growth, mortality, allometry or disturbance; no pack carries green strength; fs-atmo refuses z0 > 1.0 m (forest canopies) | §18, §21, §32 |
| C008 | VERIFIED | Owner-agreed FrankenSim Rule 1 admits card data and oracle tests for existing laws; new wood laws (kiln schedule, pyrolysis, growth, allometry) need an owner exception | §32 |
| C009 | PARTIALLY_SUPPORTED | FVS is US public domain with third-party carve-outs (NVEL licence unchecked); tagged releases (2027.1.1, FS2026.3) allow pinning by tag | §14, §33 |
| C010 | PARTIALLY_SUPPORTED | FVS can be a pinned subprocess Oracle and a specification, never a linked dependency; an SN port is ~3.94 MB of Fortran plus NVEL; the build and the snt01/snt02 checks are unverified | §14, §30 |
| C011 | PARTIALLY_SUPPORTED (question) | A published loblolly plantation system exists (PMRC TR 1996-1). Open: whether a licence-clean system's fitting domain covers the wedge regime and passes a pre-declared hindcast | §14, §15 |
| C012 | PARTIALLY_SUPPORTED | Free data support tree lists per stand, condition, polygon or imputed plot as the finest truth unit, as well as coarser stand-table and whole-stand states, but not pixel-level individual-tree truth | §9, §14 |
| C013 | VERIFIED | The harvest core is an MDP/POMDP, not a bandit; closed-loop value is world-dependent (0 / ~0.7% / 27% of LEV); the gym accepts closed-loop policies and keeps worlds where adaptivity is worthless | §16, §27 |
| C014 | PARTIALLY_SUPPORTED | Multi-decade quality (LEV, 30-year yield, catastrophe frequency, additionality) is claimable only model-relative or as labelled hindcasts; one-interval FIA rates and short-cadence series resolve prospectively | §1, §7, §10 |
| C015 | PARTIALLY_SUPPORTED | Mining's SealedTruth type seal is no boundary, even in-process, against code run on fmine-gen or anyone with seeds plus generator code; if agents can run code or read seeds, truth needs a process-and-secret seal | §12, §27, §28 |
| C016 | VERIFIED | Zero or land-only terminal value pays horizon liquidation (+29.97%), and a harness continuation value reverses it; the horizon check re-scores a frozen trajectory | §20, §27 |
| C017 | PARTIALLY_SUPPORTED | Own-harvest basket price impact is a mechanism-level hypothesis with no known elasticity; it is a declared parameter family with a zero-impact control and a scale cap | §19, §27 |
| C018 | PARTIALLY_SUPPORTED | Harvest pulsing pays only under fast, volatile mean reversion. Linear own-harvest inverse demand flips its sign at eta × share ≈ 0.015-0.02, and so does a harvest cap of 2× normal | §19, §27 |
| C019 | PARTIALLY_SUPPORTED | Free official stumpage: TTPT (East Texas), LDAF (Louisiana); TMS figures are free to read, not redistributable; no free redistributable delivered-log series or mill-capacity database was found | §19, §33 |
| C020 | VERIFIED | Fixtures carry a per-source licence class and a reference-only (locator plus SHA-256) mode; derived products never re-identify FIA plots; CAR v5.1 may not be reproduced | §12, §33 |
| C021 | VERIFIED | Several sources are degrading or changing (IDS coverage, GHGRP subpart AA proposal, NHD to 3DHP, AIES, LF 2025); a missing record is not_observable, never zero; adapters carry vintage and coverage fields | §7, §21, §33 |
| C022 | PARTIALLY_SUPPORTED | Sibling projects show breadth running ahead of closure; with n = 3 and a common owner and process, this is a risk hypothesis that justifies a precautionary closure gate | §31 |
| C023 | PARTIALLY_SUPPORTED | Owner-agreed sibling rules reveal a preference for delivery over enumerated breadth, not ratified for FrankenForestry; the owner's LoC waiver concerns size budgets only | §1, §31 |
| C024 | VERIFIED | The loss-function order is lead-proposed and unratified, so any choice that trades upside for guard strength depends on ratification | §1 |
| C025 | VERIFIED | The first wedge region is a value-versus-data choice that evidence alone cannot settle: the owner's US emphasis against BC's OGL-BC polygons and auctions | §1, §33 |
| C026 | PARTIALLY_SUPPORTED | Under the current exclusions no land or account effect needs an authority token; data publication, upstream contributions and rate-limited services still need gates; verb and refusal names stay forward-compatible | §11, §28, §29 |
| C027 | VERIFIED | franken_accounting has 13 units (money, share, hour, each) and none physical, no domain packs, and RED status; depletion quantities live in a forestry-side quantity ledger with money-only FA legs | §8, §25, §34 |
| C028 | VERIFIED | The only gym precedent in code is mining's fmine-gen; the robotics and chemistry gym designs are unimplemented text, and adopting them is new work | §27 |
| C029 | PARTIALLY_SUPPORTED | Three resolution lanes: model-relative (mills, procurement), hindcast (silviculture), prospective public-price (stumpage marketing, within power limits) | §10, §17, §18 |
| C030 | PARTIALLY_SUPPORTED | Industry-report figures are Assertion class (at most Assumed after named review, never Elicited), and its prices are not current (C034); figures that match a primary source enter from that source | §1, §7, §33 |
| C031 | VERIFIED (question) | Open: can gym agents read code, seeds, generator files or ledgers? The answer decides the seal design; until then, confirmation runs at a process-and-secret boundary | §27, §28 |
| C032 | VERIFIED | The report's 3.8% IRR reproduces from its own inputs and is appreciation-driven: +2 pp of land appreciation adds 1.45-1.83 pp of IRR | §1, §20 |
| C033 | PARTIALLY_SUPPORTED | FS-1's $60/ac/yr central net cash is a judgment, against an input envelope of $7-134; the verified comparator harvests ~4 t/ac/yr; the denominator is declared, not inferred | §1, §20 |
| C035 | VERIFIED | Deterministic rotation timing is a minor lever, model-relative: an error of ±3 or ±5 years costs $0.65-2.3 or $1.7-5.6/ac/yr | §1, §15, §16 |
| C036 | PARTIALLY_SUPPORTED | Thinning's sign is uncalibrated: positive in 98%, 69% or 39% of cases depending on saw-share response and thinning prices; the thin/no-thin call is itself uncalibrated | §14, §15 |
| C037 | VERIFIED | Price-contingent timing value is set by the simulator's price process: ~0 under a martingale with proportional costs, small with fixed costs, large under fast mean reversion | §19, §27 |
| C038 | VERIFIED | 25-40 years of annual prices cannot identify mean reversion; a naive AR(1) fit invents it; price processes are declared world families, not naive fits | §19, §27, App D |
| C039 | VERIFIED | Carbon from rotation extension flips sign at current IFM prices; the renderer takes its baseline and leakage from the pinned protocol, not the owner's own optimum | §22 |
| C040 | PARTIALLY_SUPPORTED | The FS-1 headroom table is an assumption-labelled prior for choosing which levers to instrument; thinning is uncalibrated, and "overhead largest" awaits a 10-K G&A check | §1, §26 |
| C043 | PARTIALLY_SUPPORTED | Scores use a declared strong baseline and lever-attributed waterfalls, because uplift depends on the baseline by construction (C042); the random-walk control's alpha is harness-computed, not assumed zero | §27 |
| C044 | VERIFIED | For stumpage sellers, cut-and-haul, bucking and destination value mostly belong to the buyer; FS-1 states its stumpage/delivered mix | §1, §17 |
| C046 | PARTIALLY_SUPPORTED | Per FS-1 policy evaluation: tree records 0.3-11 core-h, individual-tree DI ~10^2-10^3, distance-dependent ~10^3-10^4; numpy timings (C045) are upper-side anchors; a Rust benchmark precedes any individual-tree commitment | §14, §27 |
| C047 | VERIFIED | Price-independent levers need ~1-10 CRN paths and price-reactive ones 14-385; certifying "no timing edge" needs 1,060-18,300 paths, which is feasible only on tree records or strata | §27, App D |
| C048 | VERIFIED (design option) | The scored unit is a policy or plan artifact that the harness runs across worlds × paths; LLM-in-the-loop lanes are small-n (~10-50 paths) and separately powered | §27, §29 |
| C049 | VERIFIED | The wood basket runs at strata or record level; disturbance is event-driven or on a coarse grid, never a daily 30 m grid | §19, §21 |
| C050 | VERIFIED (question) | Open for the tree-record tier: is compute or the number of calibratable world families the binding constraint? Count the families before investing in kernel speed | §14, §27 |
| C054 | PARTIALLY_SUPPORTED | Georgia's published state FIA estimates average ~5 effective panels (C053); state totals are monitors, not skill gates | §10 |
| C056 | VERIFIED | Every lane resolves against a hashed first-publication snapshot, with revisions recorded as events (FIA rows are re-modified, C055; TTPT and LDAF revise); hindcasts use archived vintages | §10, §12, §33 |
| C057 | PARTIALLY_SUPPORTED (design option) | FIA plot lane under the strict rule: ~960 forested Georgia plots per INVYR (C067), 374-1,660 resolving by R+24; the design effect is unmeasured, so gates pool states and estimate rho first | §10, §14 |
| C059 | VERIFIED | By month 24 Southern stumpage reaches n_eff ~12-55 (TTPT) and ~7-35 (LDAF), cadence per C058; this supports monitors and an alarm, not certification of modest skill | §10, §19 |
| C060 | VERIFIED | Annual disturbance products (MTBS 21-33 months, NBAC 4-6 months) give one outcome per region-year and serve as calibration monitors | §10, §21 |
| C061 | VERIFIED | Catastrophe frequency cannot be resolved in program time (~9 expected events needed); tails stay ModelledUncalibrated or Transferred with a UU term | §7, §10, §21 |
| C062 | PARTIALLY_SUPPORTED (design option) | Public auctions (BCTS, WA DNR) give ~290 verified resolutions/yr, supporting gates at delta ~0.15-0.2 by month 24 if sales are independent; nothing about Southern private stumpage | §10, §19, §33 |
| C063 | VERIFIED | Mill-event and annual severance lanes cannot certify skill within 24 months; they are monitors with registered definitions | §10, §18 |
| C064 | VERIFIED | LEV (rotation value) and carbon additionality are counterfactual and never resolvable from observation | §7, §20, §22 |
| C065 | VERIFIED | Real-world skill claims are scoped to (estimand, lane, baseline, window); long-horizon claims are model-conditional and name the world family; the renderer refuses unscoped wording | §7, §10, §11, §27 |
| C066 | PARTIALLY_SUPPORTED | Registry rows carry estimand, support, source and snapshot rule, availability window, rule flag, a same-transaction baseline, scoring rule, cluster id and gate eligibility; required n comes from the combined sequential procedure | §10, App D |
| C068 | VERIFIED | Marking terminal inventory at a price that the agent's own final quantity sets rewards withholding (+11.00%); terminal marks use a harness price path | §20, §27 |
| C069 | VERIFIED | Obligations settled after the horizon are free under cash-basis scoring; liabilities post at the triggering action; legal constraints are typed refusals, with violations counted apart from money | §11, §23, §27 |
| C070 | VERIFIED | Constant per-step discounting with variable steps inflates back-loaded cash (×3.23); discounting runs on elapsed simulated time | §8, §20, §27 |
| C071 | PARTIALLY_SUPPORTED | IRR is unusable on endowed episodes; scores report NPV at declared rates, or IRR with opening inventory and land valued as a time-0 outlay | §20, §27 |
| C072 | PARTIALLY_SUPPORTED | FVS-SN base equations allow no runaway diameter growth from density or thinning; joint BA and PBAL release reaches ×2.49; this holds only while SDImax and BAMAX are harness-owned | §14, §27 |
| C073 | VERIFIED | Four FVS-SN growth channels stay open: large-tree growth with bounding off, PLANT ×1.278 via MANAGED, SI scaling, and flat background mortality; SI, PLANT and SDImax are harness-owned | §14, §15, §27 |
| C074 | VERIFIED | Keyword-level actions (SDIMAX, SETSITE, BAMAX, MANAGED) change truth; actions are typed silvicultural verbs compiled by the harness, and parameter keywords are refused and logged | §15, §27, §29 |
| C075 | VERIFIED | Optimizing a fitted model outside its calibration domain books illusory gains; the defence is validity-domain refusals plus rank robustness across a truth family | §11, §14, §27 |
| C076 | VERIFIED | Fat tails and few seeds make an optimal mitigation look dispensable (54% at 5 seeds); use harness expectations, stratified event counts, and CVaR beside the mean | §21, §27 |
| C077 | VERIFIED | Risk-neutral mean scoring does not penalize correlated losses; disturbance is coupled to salvage price and capacity rather than penalized for concentration | §19, §21 |
| C078 | PARTIALLY_SUPPORTED | Own-history and common-practice carbon baselines and fixed leakage are gameable; the harness counterfactual is immovable, but its reference policy is a registered, contestable assumption | §22, §27 |
| C079 | VERIFIED | A shared sequential RNG stream with snapshot/restore allows steering (-22.5% fire loss); draws keyed by (seed, stand, year, event) remove it | §12, §27 |
| C080 | VERIFIED | Reused seeds and replayed price history pay memorization; every confirmation uses fresh sealed draws, with seed-reuse-gap and history detectors | §10, §27 |
| C082 | VERIFIED | Mining's sealed truth opens through public constructors (C081), so it is a developer guard, not an adversarial boundary; gym sealing is process-and-secret from M0 | §12, §27, §28 |
| C083 | VERIFIED | Alpha spending, alpha_i = alpha/[i(i+1)], on fresh draws holds false promotion under 5%; budget ~140-490 sealed owner-worlds per request at +2 pp | §27, App D |
| C084 | PARTIALLY_SUPPORTED | Confirmation lanes bound false promotion relative to the generator only; every result names its generator family; model artefacts need truth families and validity refusals | §7, §27 |
| C085 | VERIFIED (design option) | A fixed library of degenerate foil policies runs through each task's scorer before any campaign; a foil that wins is a finding against the task | §27 |
| C086 | PARTIALLY_SUPPORTED (design option) | Should-not-matter perturbation flags run on every reported result; the horizon flag re-scores a frozen trajectory, or the horizon stays hidden | §11, §27 |
| C087 | VERIFIED (question) | Open: do LLM agents carry memorized public price history? Probe with date-masked matched paths before any replay or hindcast lane reports skill | §10, §27 |
| C088 | PARTIALLY_SUPPORTED | Agent-set transfer prices shift segment profit and, where segment taxes differ, after-tax cash; the harness sets arm's-length transfer prices | §18, §25, §27 |
| C089 | VERIFIED (question) | Open: do micro-harvests and high-grading pay under per-ton cost and DBH-only grading? The foil is scored with and without a move-in cost and stem quality | §17, §27 |
| C091 | PARTIALLY_SUPPORTED | Main resolves one asupersync id (0.7.0) only without fsqlite 0.5.1, fastmcp 0.14.0 and FA; it needs nightly (portable_simd); asupersync 0.7.0 brings ~40 third-party crates; ingest and MCP stay outside main | §29, §30, §31 |
| C092 | VERIFIED | The fsci-opt 0.5.1 LP is dense-only, has no MILP dual bound, and cold-solves branch-and-bound nodes | §16, §30 |
| C093 | PARTIALLY_SUPPORTED | Kill B4-SOLVE at month 6 and re-gate at months 9-12 on ≤ 250 blocks, with HiGHS as a test-only Oracle; until then, exact small instances and certified heuristics; conditional on the loss order | §16, §30 |
| C094 | PARTIALLY_SUPPORTED | Suite LICENSE files carry the OpenAI/Anthropic rider while fsci metadata says MIT; licence evidence comes from LICENSE files; redistribution posture is an owner decision | §30, §33 |
| C095 | VERIFIED | A 30 m Landbase with exact coverage areas has the same zero area error as 10 m at ~8× less memory (41-62 MB for FS-1) | §9, §13 |
| C096 | PARTIALLY_SUPPORTED | A 30 m Landbase grid aligned to TreeMap and LANDFIRE, with exact polygon coverage and sparse 10 m terrain where slope governs; terrain and bearing fields are confirmed with consumers before the format freezes | §9, §13 |
| C097 | PARTIALLY_SUPPORTED | Conditional on owner U7: geometry comes off the M0 gate through Oracle conversion (Transferred), fforest-geo matures in ingest, and lidar moves to MVC-1 | §13, §33 |
| C098 | PARTIALLY_SUPPORTED | CAR U.S. Forest Protocol v5.1 is current, pinned by URL and SHA-256 with its copyright restriction recorded; Washington's 2026 protocol is the alternative for a PNW wedge | §22, §33 |
| C099 | PARTIALLY_SUPPORTED | No powered Southern stumpage skill claim is possible in 24 months, nor a powered calibration claim unless cross-cell rho < ~0.1; n_eff comes from the release calendar | §10, §19 |
| C100 | PARTIALLY_SUPPORTED | Southern wedge: TTPT is the primary anchor with a vintage rule; LDAF validates, with Redacted cells; Southern prices are descriptive; PM-6 keys to calendar slippage | §10, §19, §33 |
| C101 | PARTIALLY_SUPPORTED | The exploit gate is GATE-GYM-PX-01 over MisspecKind including PriceProcess, with minimax promotion and the C085 foil library added to its planted set | §27 |
| C102 | VERIFIED | The historical disturbance bootstrap serves discovery and calibration only; confirmation draws from a fitted clustered generator with held-out lineage and a UU tail | §21, §27 |
| C104 | PARTIALLY_SUPPORTED | Scope control is milestone-locked crate and verb allowlists in CI, a WIP cap (≤ 12 at M0, ≤ 8 after) as an alarm only, no LOC ceilings, and a stated amendment authority | §31 |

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

- **Loss-order ratification (C024).** This sets gate strictness and the M6 solver kill (C093, C101).
- **Agent capability set in gym runs (C031).** Until it is declared, sealing stays at a process-and-secret boundary.
- **First wedge region (C025).** A Southern wedge's price lanes are descriptive through month 24 (C099). BC/PNW
  auctions are powered (C062).
- **U7 (C097).** Whether an Oracle GIS converter and the Transferred class are acceptable for M0 spatial inputs.
- **U4 (C001, C002).** The FrankenSim posture: path/git-rev, Lift, Subprocess or Oracle.
- **Licence-rider posture (C094).** Redistribution and dependency-metadata handling.
- **Scope control (C023, C104).** Hard ratchets or soft budgets, and who may amend the milestone allowlist.

## Appendix D. Math compendium

This appendix collects the formulas that more than one part relies on, gives each a worked number that an
implementer can test against, and names the gate or known answer that pins it. The section that owns a gate or
known answer governs; this appendix must agree with it. `planning/repro/appendix_d.py` recomputes every worked number
below and exits 8 on drift (DERIVATION).

### D.1 Discounting and value

- **Discount factor.** At an effective annual rate r, money at elapsed time t years is worth `(1 + r)^(−t)` now. At a
  continuous rate ρ it is worth `e^(−ρt)`. The two are different numbers, and a mapping mismatch fails KA-9:
  `1.05^(−30) = 0.231377` and `e^(−1.5) = 0.223130`.
- **Elapsed time, never steps.** Discounting uses elapsed years from `ForestTime` (§8), never the count of model
  steps. Discounting once per 5-year step at 5% values year-30 money at `1.05^(−6) = 0.7462` instead of 0.2314, a ×3.2
  inflation (C070). This is PX-04; the harness discounts on elapsed time.
- **Faustmann land expectation value.** For an even-aged regime with net revenue `R(T)` at rotation age T,
  establishment cost C at age 0 and rate r:

  `LEV(T) = [R(T) − C·(1 + r)^T] / [(1 + r)^T − 1]`.

  - An annual carry cost c (tax, management) adds `−c / r`.
  - Intermediate cash flows (a thinning `R_k` at age k) enter the numerator as `R_k·(1 + r)^(T−k)`.
  - The optimal rotation `T* = argmax_T LEV(T)` on the declared yield table and price set.
  - **Known answers KA-1a and KA-1b (§27.12; P3A §15 governs).** On the pinned yield table at 5%, T* = 28 and
    LEV = (2,150 − 300·1.05²⁸)/(1.05²⁸ − 1) = $333.53/ac with no carry, −$366.47/ac with a $35/ac/yr carry; gates
    compare the exact rationals. KA-1b adds an age-15 thin (+$103.32/ac): $436.85/ac, or −$263.15/ac with carry.
- **Value across a horizon (KA-7).** Pay $100 at t = 0 and receive $600 at year 35 at 5%. NPV =
  −100 + 600/1.05³⁵ = +$8.77. A 30-year evaluation window that drops the year-35 receipt reports −$100. The harness
  terminal accounting (ADR-GYM-05) must report +$8.77, which is why horizon liquidation and post-horizon obligation
  exploits fail (PX-01, PX-03).
- **Terminal mark (ADR-GYM-05).** `V_H = Σ_stands m(s_H)` at an unmovable price vector fixed at commit, minus the
  accrued liabilities L_H (reforestation, free-growing and permanence duties that are open at H). The agent's
  actions cannot move the marking price; this removes "marking the close" (PX-02).

### D.2 Paired comparisons and common random numbers

- **Paired difference.** For candidate a and baseline b on the same world, truth member and draws, `d = V_a − V_b`
  and `Var(d) = σ_a² + σ_b² − 2ρ_ab·σ_a·σ_b`. CRN pairing is worth running when ρ_ab is high, and GATE-GYM-PAIR-01
  requires the unpaired/paired variance ratio to be ≥ 2 on the gym's own worlds.
- **Fixed-n sample size.** One-sided α, power 1 − β, standardized effect δ = Δ/σ_d:

  `n = ((z_{1−α} + z_{1−β}) / δ)²`.

  At α = 0.05 and power 0.80, `n = 6.18/δ²`, so δ = 0.2 needs n ≈ 155.
- **Gym form (P4 §27.20).** `n = ⌈((z_{1−α_i} + 0.842)·SD/Δ)²⌉` paired clusters per condition. The SD is measured on
  the gym's worlds, never assumed, and there is a floor of 80 pairs (ADR-GYM-08).
- **Joint power (intersection-union; ADR-GYM-07 governs).** A candidate must beat each strongest-baseline candidate
  in `CorrectlySpecified` and be non-inferior to BL-2 in every other condition. The rejection region is the
  intersection of the per-comparison regions, so the size stays α without splitting. Power is the probability that
  all comparisons pass, lower than any single one; P4 sizes n from the joint power.

### D.3 Spending α over repeated submissions

The gym admits a sequence of confirmation requests from the same author or campaign. Request i spends

`α_i = α / [i(i + 1)]`, with `Σ_{i≥1} α_i = α`,

so the probability of any false promotion over an unbounded sequence stays ≤ α (P2 §10; E088).

Requests made later need more pairs. At α = 0.05 and 80% power the fixed-n multiplier is:

| i | α_i | z_{1−α_i} | n multiplier vs fixed n |
|---|---|---|---|
| 1 | 0.025 | 1.960 | 1.27 |
| 2 | 0.00833 | 2.394 | 1.69 |
| 5 | 0.00167 | 2.935 | 2.31 |
| 10 | 0.000455 | 3.317 | 2.80 |
| 20 | 0.000119 | 3.675 | 3.30 |

This cost is deliberate. It makes "submit until something passes" expensive, and it is the defeat for the
multiple-comparisons exploit (C083). On fresh draws over 200 requests the false-promotion rate was measured at
4.86% against the 4.98% bound (P4 §27.1).

### D.4 Clustering and the effective sample size

Resolutions inside one release, one world or one wood basket are correlated. With m items per cluster and intraclass
correlation ρ, the Kish design effect is

`deff = 1 + (m − 1)·ρ`, and `n_eff = n / deff`.

- P4 uses m = 12, so deff = 1 + 11ρ.
- At ρ = 0.5 that is deff = 6.5: 600 resolutions carry the information of about 92.
- Every scored quantity declares its cluster (P2 §9). Gates are sized on n_eff, never on n.
- GATE-CAL-01 sizes R = max(50, ⌈20.5(1 + 11ρ_U)⌉) from a pilot's bound ρ_U (246 worlds without one), and its
  record states pass probabilities at ρ = 0, ρ_U and its own ρ̂ (P2 §10.9 governs).

### D.5 Anytime-valid monitoring of real-world forecasts

Real outcomes arrive one at a time, and everyone looks at them as they do. A fixed-n test that is checked repeatedly
loses its error control.

- **The tool.** Real-world skill is tracked with an e-process: a nonnegative supermartingale E_t under the null of no
  skill, with E_0 = 1.
- **The bound.** By Ville's inequality, `P(sup_t E_t ≥ 1/α) ≤ α`, so the lane may be checked after every resolution.
- **The price of looking at any time.** Roughly twice the fixed-n count at the same power. δ = 0.2 needs about 155
  resolutions fixed-n and about 270–325 anytime-valid, by e-process (C099, C066).
- **Consequence for the plan.**
  - Only sale-level auction lanes and FIA plot panels can reach n_req within 24 months (P2 §10.9; GATE-FCST-03).
  - Southern stumpage reaches about 12–55 effective resolutions on TTPT and 7–35 on LDAF by month 24 (ρ 0.8 to 0;
    C059): a monitor, not a skill claim (PM-6; GATE-MKT-01 as recast).

### D.6 Exact binomial gate arithmetic

A gate stated as "at most k failures in N trials" is checked with exact binomial tails, never a normal approximation.

- **Pass probability.** If the true failure rate is p, the gate passes with probability
  `P(X ≤ k) = Σ_{x≤k} C(N, x)·p^x·(1 − p)^(N−x)`. Each gate states this pass probability under a good system and
  under a bad one (§36).
- **One-sided upper bound (Clopper–Pearson).** `p_U(k)` solves `P(X ≤ k; p_U) = 1 − conf`.
  - Worked number (GATE-CAL-02): with N = 2,000 null runs, the 95% upper bound is ≤ 0.05 for up to 83 alarms.
  - `p_U(83) = 0.0496` and `p_U(84) = 0.0501`.
- **Small gates.** "20 of 20 planted exploits refused" bounds the miss rate below 0.139 at 95% (`1 − 0.05^(1/20)`).
  This is why exploit gates are re-run each milestone with fresh fixtures rather than read as a one-time proof.

### D.7 Proper scores

| Score | Definition | Use |
|---|---|---|
| CRPS | `CRPS(F, y) = ∫ (F(x) − 1{x ≥ y})² dx`; for an ensemble, `E|X − y| − ½E|X − X′|` | continuous forecasts: volume, price, growth |
| Interval score | `(u − l) + (2/α)(l − y)·1{y < l} + (2/α)(y − u)·1{y > u}` | registered prediction intervals |
| Brier | `(p − o)²` | binary events: sale clears, hurricane landfall in a basket |
| Skill | `1 − S/S_ref`, with S_ref a registered baseline (carry-forward, climatology, null growth) | every lane registers its baseline in the same transaction (P2 §10) |

The scores are strictly proper, so hedging toward the baseline cannot raise expected skill.

### D.8 Tail risk from joint draws

- **CVaR.** Portfolio loss CVaR at level q is the mean loss beyond its q-quantile. It must be computed from **joint**
  draws of every stand's loss under one event set.
- **Why marginals are refused.** Summing per-stand CVaRs, or assembling a portfolio from marginals, implicitly picks a
  dependence structure, so it can either overstate or understate tail loss. FFOREST-REF-123 refuses it (§21).
- **Beyond the record.** Tails beyond the historical record always carry the UU term (§7). A bootstrap cannot draw an
  event worse than the record; this is why confirmation worlds use a fitted clustered generator (ADR-GYM-10; D-2).

### D.9 Value of information

For a decision between acting at value V and a fixed alternative, the expected value of perfect information is
`EVPI = E[max(V, a)] − max(E[V], a)`.

- For V ~ N(μ, σ) at μ = a, `EVPI = σ·φ(0) = 0.3989σ`.
- KA-6: N(2000, 300) at ask 2000 gives $119.7/ac.
- Every measurement action (cruise, check-scale, lidar) is priced against this quantity on its registered error model
  (§14, §26).

### D.10 Exact attribution

- **What the waterfall reports.** A paired value difference `d = V_a − V_b` is decomposed into lever terms that sum to
  d exactly: harvest timing, merchandising, market timing, cost, risk and terminal terms. A waterfall that does not
  sum is refused.
- **How the terms are computed.** By sequential substitution in a registered order. An order-free variant uses
  Shapley averaging over orders, at K! cost. The registered order is reported with the result.
- **The interaction share.** Any interaction share above 25% means the levers do not decompose. Only the whole-chain
  score is then reported (KILL-AUTH-DECOMP; BET-GYM-4).

### D.11 Stand metrics used across parts

| Quantity | Formula (US units) |
|---|---|
| Basal area | `BA = Σ 0.005454·DBH²·TPA_i` (ft²/ac; DBH in inches) |
| QMD | `QMD = √(BA / (0.005454·TPA))` |
| Reineke SDI | `SDI = TPA·(QMD/10)^1.605` |
| Doyle log rule | `BF = (D − 4)²·L/16` (D = small-end diameter in inches, L in feet) |

- **SDI.** MaxDensity sets the self-thinning frontier, and validity boxes cap SDI, BA and DBH (R1 R-02).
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
| Claim | The universal typed value: quantity, unit, support, as-of, evidence class, knowledge state, measurand family, provenance (§7) |
| Evidence class | How a number is known, in standing order: Measured > Derived > ModelledCalibrated > {ModelledUncalibrated, Transferred, Elicited} > Assumed > Assertion (agent output is always an Assertion) (§7) |
| Knowledge state | known, estimated, unknown, conflicted, stale, not_observable, redacted, indeterminate, not_applicable; renderers show the state instead of a number unless known or estimated (§7) |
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
| Envelope | The JSON response shape of every verb: result, claims, refusal, next_actions, receipts, constant no-claim flags (§29) |
| Wedge | `Analog-SabinePine-01`, the M0–M1 micro-gym (§5.2) |

## Appendix H. Registries and persisted formats

### H.1 Registries

FrankenForestry keeps its vocabularies as data in `registries/*.toml`, not as constants scattered through code.
Every registry has one owning section, which defines the row schema. GATE-REG-01 checks each in both directions
(each row is cited, each cited ID has a row) and that every cited registry path has a row here; franken_accounting's
`exit_codes.toml`, `rounding_laws.toml` and `sod_policy.toml` are its own, read at a pin.
Code is generated from, or checked against, these files: the CLI, robot-docs, the MCP projection and the refusal
enum all come from them (ADR-SURF-01).

| Registry | Rows are | Owner | Generated or checked |
|---|---|---|---|
| `registries/verbs.toml` (FMT-VERBS-1) | every verb with arguments, world kinds, action class, envelope fields, refusals and fix commands | §29.4 | CLI, robot-docs, MCP tools; GATE-PARITY-01 |
| `registries/refusals.toml` | every `FFOREST-REF-nnn` with name, exit code, block, fix command and fix hint | §11, App. I | the refusal enum; GATE-ENV-01 |
| `registries/action_classes.toml` (FMT-ACLASS-1) | action classes with risk tier, veto window, quote life and mandate eligibility | §28.5 | `fforest-authz` |
| `registries/units.toml` | units, bases and definitional constants; every other factor is a `ConversionCard` | §8 | `fforest-core::units` |
| `registries/protocols.toml` | carbon and regulatory protocol editions, pinned by URL and SHA-256 | §22, §23 | renderers; edition-mix refusal |
| `registries/dialects.toml` (FMT-DIALECT-1) | source and field dialects: column → `Qty` unit, basis, support, vintage | §33, §24 | `fforest-ingest` |
| `registries/m0_week1_mirror.toml` | the Week-1 federal mirror set with `terms_sha256` | §33.8 | GATE-DATA-02 |
| `registries/resolvers.toml` | prospective resolution lanes with cadence, lag and baseline | §10, §33.9 | WP-13 resolver runner |
| `registries/measurements.toml` | purchasable measurements with registered error models and cost | §14 | the observation operators; VOI |
| `registries/baselines.toml` | the frozen baseline slate BL-0…BL-7 | §27.8 | gym admission |
| `registries/gates.toml` (FMT-GATE-1) | gate definitions (threshold, pass probabilities, milestone, armed kill, alias); records are FMT-GATEREC-1 ledger entries | §36.1 | the §36 table; GATE-REG-01; milestone close |
| `registries/lifts.toml` | lifted files with origin repo, commit, path and blob hash | §31.7 | GATE-LIFT-01 |
| `registries/allowlist.toml` | crates, directories and verbs unlocked per milestone | §31 | GATE-SCOPE-01 |
| `registries/kernels.toml` | kernels with determinism class and cost budget | §12, §27.14 | `check-det`; cost gates |
| `registries/upstream_asks.toml` | UA-* asks with "what forestry does until it lands" | §32, §34 | substrate drift record (GATE-SUB-02) |
| `registries/sources.toml` (FMT-DATASRC-1) | data sources with vintage, licence tier, paywall and observation flag | §33.7, App. E | `fforest-ingest`; `fforest data catalog` |
| `registries/requirements.toml` (FMT-REQSET-1) | obligation requirement sets: edition, binding, locator, applicability | §23.4 | `fforest-obligations` |
| `registries/signature_acts.toml` | acts that need a named human signature, per class and jurisdiction | §28.6 | `fforest-authz`; OPEN-AUTH-2 |
| `registries/attacks.toml` | the GATE-SEAL-01 battery: ≥ 20 attacks plus the M1 additions | §27.20, §35.3 | GATE-SEAL-01 |
| `registries/layers.toml` | each crate and boundary module's layer (S0, K, S1, …) | §31.5 | GATE-LAYER-01 |
| `registries/tax_rules.toml` (FMT-TAXRULE-1) | tax rule editions for after-tax scores (§194, §611, §631) | §25.4 | GATE-ACCT-01 |
| `registries/distribution_targets.toml` (FMT-DISTTGT-1) | owner-signed release targets, empty by default | §30.7 | G-RIDER; FFOREST-REF-269 |
| `registries/claim_ceiling.toml` | claim × milestone × condition gate, generated from §40.7 | §40.1 | G-CEIL-1 |
| `franken-stack.lock` (FMT-STACK-1) | one row per foundation: posture, closure, pin, `candidate` or `admitted` with evidence | §30.6 | GATE-SUB-01 |

### H.2 Persisted formats

A persisted format is a byte- or row-level contract that is stored in the ledger, the CAS or a registry. Each one is
versioned, and a version change is an ADR, never a silent edit. The table is generated from the part registers.

| Format / registry | What it persists | Section |
|---|---|---|
| FMT-CLAIM-1 | Canonical claim body (BLAKE3-addressed; bounded ProvenanceNode with a fan-in bound) | §7.4 |
| FMT-FCST-1 | Forecast record (with immutable OutcomeVintageRule) | §10.6 |
| FMT-SNAP-1 | Resolution-source snapshot manifest (sha256, vintage, terms hash) | §12.4 |
| FMT-LEDGER-1 | Ledger record and segment file (length-prefixed CRC32C frames) | §12.4 |
| FMT-CAS-1 | CAS object (4 MiB chunks, fanout 16, root last) | §12.4 |
| FMT-ANCHOR-1 | Anchor high-water-mark vector | §12.4 |
| FMT-CERT-1 | Certificate (inputs, code rev, toolchain, target, seed plan, class, output) | §12.4 |
| FMT-WITNESS-1 | External witness receipt | §12.4 |
| FMT-LB-1 | Landbase table byte layout with BLAKE3 root | 13.4 |
| FMT-BELIEF-1 | Persisted belief, family, card, update and roll-forward records | 14.4 |
| FMT-REGIME-1 | Persisted RegimeSpec, RegimeColumn digests, LegalityReceipt | 15.4 |
| FMT-PLANCERT-1 | Persisted ScheduleProblem, PlanCertificate, RowCheckReceipt | 16.4 |
| FMT-OFFER-1 | Persisted SaleContract, FixedOutletPrice, OutletOffer, QuoteBook | 17.9 |
| FMT-LOT-1 | Persisted Lot, CustodyEvent, DispatchReservation (wraps §28 Reservation), ReconciliationRecord | 17.9 |
| FMT-MILLCARD-1 | Persisted MillProcessCard, CostCurveCard, MillOptionCard, FibreBalance, KilnSurface | 18.9 |
| FMT-MKTOBS-1 | Persisted MarketObservation, TradeMeasure, ResponseFamily, MarketEvent | 19.9 |
| FMT-CAPPROG-1 | Persisted ValueOpinion, ContinuationSpec, CashflowLine, CapitalCandidate, CapitalProgram | 20.8 |
| FMT-DECCARD-1 | Persisted DecisionCard, OperatingPlan, PlanOfRecord, PlanLine, MandateCard, CompanyPeriod | 26.8 |
| FMT-EVENTSET-1 | EventSetManifest format (window, block years, sources, held-out keys, absent cells) | §21.6 |
| FMT-PROTOCOL-1 | protocol registry row in `registries/protocols.toml` (hash and locator, no bytes) | §22.4 |
| FMT-REQSET-1 | `registries/requirements.toml` row (set, edition, binding, locator, applicability, effects) | §23.4 |
| FMT-TAXRULE-1 | `registries/tax_rules.toml` row (citation, status, dates, filer kind, kernel) | §25.4 |
| FMT-FAKEY-1 | slot key `fforest1:…:g<gen>:p<part>`, sent as FA's `idempotency_key` (ADR-ACCT-03) | §25.3 |
| FMT-FAINTENT-1 | signed FA intent outbox record (slot key, money legs, workpaper, evidence, pin) | §25.4 |
| FMT-POLICY-1 | PolicyArtifact IR | 27.4 |
| FMT-CREQ-1 | ConfirmationRequest | 27.4 |
| FMT-RECEIPT-1 | Confirmation receipt, with determinism class and transcript root | 27.4 |
| FMT-WORLDSPEC-1 | Sealed world specification | 27.4 |
| FMT-TRANSCRIPT-1 | Campaign transcript hash chain over committed requests | 27.7 |
| FMT-ACLASS-1 | Action-class registry row | 28.6 |
| FMT-MANDATE-1 | Mandate | 28.6 |
| FMT-RESERVE-1 | Plan-line reservation with lease | 28.6 |
| FMT-EFFECT-1 | PreparedEffect | 28.6 |
| FMT-SCORECARD-1 | Author scorecard | 28.10 |
| FMT-ENV-1 | Envelope layout; flags and epistemic in §11; provenance inside epistemic | 29.6 |
| FMT-VERBS-1 | Verb registry row schema | 29.4 |
| FMT-STACK-1 | franken-stack.lock foundation rows | §30.6 |
| FMT-LIFT-1 | registries/lifts.toml lift and analogue rows | §31.7 |
| FMT-ALLOW-1 | registries/allowlist.toml milestone allowlists and WIP alarm | §31.8 |
| FMT-CARDPIN-1 | FrankenSim bundle pin manifest (path, blob id, BLAKE3, rows used) | §32.10 |
| FMT-SURF-1 | worker reduced-surface artifact (header, values, BLAKE3) | §32.8 |
| FMT-DISTTGT-1 | registries/distribution_targets.toml owner-signed target allowlist | §30.7 |
| FMT-ASK-1 | registries/upstream_asks.toml rows | §34.4 |
| FMT-DATASRC-1 | Persisted DataSourceRecord, LicenceSet, and MirrorReceipt manifest schema in fforest-core::data_contract | §33.4 |
| FMT-CORPUS-1 | Persisted ValidationCorpusManifest schema with synthetic bit, LicenceSet, and notice_bundle_sha256 | §33.4 |
| FMT-NOTICE-1 | Machine-generated per-export attribution NOTICE bundle for T2OpenAttribution sources | §33.4 |
| FMT-DIALECT-1 | registries/dialects.toml column-to-Qty unit, basis, support, CRS, and timezone contract | §33.4 |
| FMT-GATE-1 | registries/gates.toml gate definitions (threshold, pass probabilities, milestone, armed kill) | §36.1 |
| FMT-GATEREC-1 | GateMeasurementRecord ledger entry: definition digest, run index, command, build, verdict | §36.1 |

## Appendix I. Refusal catalogue

A refusal is a typed, non-zero outcome. It carries a stable code, an exit status, the condition that fired it and,
where one exists, a registered fix command. Each refusal teaches the caller what to do next (§29.7).

**Exit codes.** Spine §S10 fixes the exit codes; no part defines its own. They are adopted from franken_mining E026.
franken_accounting's own table differs and is translated at the bridge (§25.4).

| Exit | Meaning |
|---|---|
| 0 | OK. This includes an `Indeterminate` claim value, which is a successful result. |
| 2 | Usage |
| 3 | Domain-law refusal |
| 4 | Degraded: a partial result, with the reasons listed |
| 5 | Foundation I/O |
| 6 | Conflict or stale |
| 7 | Safety or authorization: a mandate exceeded or expired, a wall, a missing token, a signature act, or absent separation |
| 8 | Verification failure |
| 9 | Outcome unknown: an effect may have happened. Never retry blindly; close it with `effect reconcile --occurrence <id> --evidence <ref>` (§28). An `Indeterminate` claim is exit 0 or 4, never 9. |

Exit 1 is never emitted.

**Code blocks.**
- Each part allocates codes inside its own spine block, and Appendix I consolidates them.
- A retired code keeps its line and points to its replacement; a code is never reused.
- When two parts describe the same condition, the part that owns the subject keeps the code and the other cites it
  (R1 rulings).

The table below is generated from the part registers.

| Code | Name and condition | Exit | Section |
|---|---|---|---|
| FFOREST-REF-101 | ConservationResidual, generic; specialised owner codes fire instead | 8 | §9.5 |
| FFOREST-REF-102 | SupportMismatch | 3 | §9.5 |
| FFOREST-REF-103 | NonAdditiveAggregate | 3 | §9.5 |
| FFOREST-REF-104 | NonIdentifiable; names the separating measurement | 3 | §7.5 |
| FFOREST-REF-105 | BasisMismatch | 3 | §8.6 |
| FFOREST-REF-106 | LogRuleMix | 3 | §8.6 |
| FFOREST-REF-107 | UndeclaredUnitOrBasis | 3 | §8.6 |
| FFOREST-REF-108 | AvailabilityLookahead | 3 | §8.6 |
| FFOREST-REF-109 | UnregisteredConversion | 3 | §8.6 |
| FFOREST-REF-113 | MeasurandFamilyMix | 3 | §7.5 |
| FFOREST-REF-114 | ClaimWorldMismatch | 3 | §7.5 |
| FFOREST-REF-115 | MoneyBasisMismatch | 3 | §8.6 |
| FFOREST-REF-116 | CurrencyWithoutFx | 3 | §8.6 |
| FFOREST-REF-117 | DiscountBasisMismatch | 3 | §8.6 |
| FFOREST-REF-118 | CalendarBoundaryMismatch | 3 | §8.6 |
| FFOREST-REF-119 | LandbaseVersionMismatch | 3 | §9.5 |
| FFOREST-REF-120 | SubFuzzJoin: FuzzedPoint below coarse support; FIA plot-to-imagery is P5B 252 | 3 | §9.5 |
| FFOREST-REF-121 | UndeclaredRounding | 3 | §8.6 |
| FFOREST-REF-122 | AbsenceNotEvidence | 3 | §7.5 |
| FFOREST-REF-123 | TailFromMarginals: portfolio tail from marginals refused (G-RISK-2) | 3 | §21.7 |
| FFOREST-REF-124 | RightsBundleConflict: incompatible uses stacked (G-CARB-3) | 3 | §22.7 |
| FFOREST-REF-125 | RuleEditionMix: mixed or unregistered protocol edition (G-CARB-2) | 3 | §22.7 |
| FFOREST-REF-126 | Retired: see P2 §9.5 FFOREST-REF-101 ConservationResidual | 8 | §22.7 |
| FFOREST-REF-127 | PlacementOutsideMatchedClass: footprint placement refused (G-RISK-6) | 3 | §21.7 |
| FFOREST-REF-128 | TripleReconciled: triple collapsed to one figure (G-CARB-4) | 3 | §22.7 |
| FFOREST-REF-129 | PoolBlockBasisMix: tax block and GAAP pool bases mixed | 3 | §25.5 |
| FFOREST-REF-130 | LandbaseNotConserved | 8 | 13.6 |
| FFOREST-REF-131 | InvalidGeometry | 3 | 13.6 |
| FFOREST-REF-132 | UnregisteredCrs | 3 | 13.6 |
| FFOREST-REF-133 | Retired: SupportFinerThanFuzz → P2 REF-120 (exit 3) or P5B REF-252 (exit 7); R1 R-04 | 3 | 13.6 |
| FFOREST-REF-134 | AreaClassMerge | 3 | 13.6 |
| FFOREST-REF-135 | AmendmentBaseStale | 6 | 13.6 |
| FFOREST-REF-136 | TopologyUnknown | 3 | 13.6 |
| FFOREST-REF-137 | Retired: TransferredNotCertifiable → P5B FFOREST-REF-259 (exit 8) (R1 R-04) | 8 | 13.6 |
| FFOREST-REF-138 | TerrainSubgridMissing | 3 | 13.6 |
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
| FFOREST-REF-163 | Booking an unbookable route | 3 | 17.11 |
| FFOREST-REF-164 | Retired: see P4 §28.14 FFOREST-REF-313 and 327, P2 §12.5 FFOREST-REF-214 StaleBasis | 6 | 17.11 |
| FFOREST-REF-165 | Lot conservation broken; specialises P2 101 | 8 | 17.11 |
| FFOREST-REF-166 | Identified reconciliation gap; names the separating measurement | 4 | 17.11 |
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
| FFOREST-REF-178 | Timing-sensitive confirmation without a random-walk control | 3 | 19.11 |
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
| FFOREST-REF-191 | Capital candidate incomplete | 3 | 20.10 |
| FFOREST-REF-192 | Superseded parent digest | 6 | 26.10 |
| FFOREST-REF-193 | Mandate-eligible card without estimator | 3 | 26.10 |
| FFOREST-REF-194 | Slate changed without re-freeze | 6 | 26.10 |
| FFOREST-REF-195 | Required alternative or recourse missing | 3 | 26.10 |
| FFOREST-REF-196 | Retired: see P2 §8.6 FFOREST-REF-108 AvailabilityLookahead | 3 | 26.10 |
| FFOREST-REF-197 | Unpinned plan-line tolerance | 3 | 26.10 |
| FFOREST-REF-198 | QoE-flagged item in recurring metric | 3 | 26.10 |
| FFOREST-REF-199 | Task without mandate objective | 3 | 26.10 |
| FFOREST-REF-210 | NoClaimInDomain | 3 | §7.5 |
| FFOREST-REF-211 | NotObservable, only when a verb demands a number | 3 | §7.5 |
| FFOREST-REF-212 | OutsideAoa | 3 | §7.5 |
| FFOREST-REF-213 | CalibrationRequired | 3 | §7.5 |
| FFOREST-REF-214 | StaleBasis | 6 | §12.5 |
| FFOREST-REF-215 | ConflictedSources | 3 | §7.5 |
| FFOREST-REF-216 | RedactedInput | 3 | §7.5 |
| FFOREST-REF-217 | DanglingReference | 6 | §12.5 |
| FFOREST-REF-218 | DigestMismatch | 8 | §12.5 |
| FFOREST-REF-219 | ReplayDivergence | 8 | §12.5 |
| FFOREST-REF-220 | DeterminismClassInsufficient | 3 | §12.5 |
| FFOREST-REF-221 | UnregisteredForecast | 3 | §10.8 |
| FFOREST-REF-222 | RegisteredAfterAvailability | 3 | §10.8 |
| FFOREST-REF-223 | ForecastAmendmentForbidden | 6 | §10.8 |
| FFOREST-REF-224 | BaselineMissing | 3 | §10.8 |
| FFOREST-REF-225 | UnanchoredForGate | 3 | §10.8 |
| FFOREST-REF-226 | LanePowerInsufficient | 3 | §10.8 |
| FFOREST-REF-227 | Retired: ResolutionSnapshotUnpinned → P5B FFOREST-REF-258 (exit 6) (R1 R2-04) | 6 | §10.8 |
| FFOREST-REF-228 | HindcastAsProspective | 3 | §10.8 |
| FFOREST-REF-229 | PooledAuthors | 3 | §10.8 |
| FFOREST-REF-230 | MixedTestRegime | 3 | §10.8 |
| FFOREST-REF-231 | ScoreOutsideLossSpan | 3 | §10.8 |
| FFOREST-REF-232 | HandEnteredCalibration | 3 | §10.8 |
| FFOREST-REF-233 | EnvelopeFlagViolation | 8 | §11.5 |
| FFOREST-REF-234 | DisclosureGradeRefused | 3 | §7.5 |
| FFOREST-REF-251 | BannedSourceT4 (exit 7): T4 paid, TMS-tainted, ODbL, GEE, or SK SFVI source rejected | 7 | §33.6 |
| FFOREST-REF-252 | StatutoryConfidentialityJoin (exit 7): 7 U.S.C. § 2276 FIA de-fuzz, TPO inversion, or NWOS disclosure | 7 | §33.6 |
| FFOREST-REF-253 | MissingAttributionOrTermsHash (exit 7): T2 export without NOTICE or missing terms_sha256 | 7 | §33.6 |
| FFOREST-REF-254 | AbsenceCoercedToZero (exit 3): missing coverage or redacted cell coerced to numeric zero | 3 | §33.6 |
| FFOREST-REF-255 | SinglePixelImputationClaim (exit 3): single 30 m TreeMap pixel treated as observed truth | 3 | §33.6 |
| FFOREST-REF-256 | ModelPriorAsObservation (exit 3): is_observation=false source promoted to Measured claim | 3 | §33.6 |
| FFOREST-REF-257 | FiaEvalidAggregationError (exit 3): FIADB query without EVALID or summing across EVALIDs | 3 | §33.6 |
| FFOREST-REF-258 | SnapshotUnpinned (exit 6): resolution or FiaPairCorpus fit lacks pinned snapshot_sha256 (absorbs retired P2 227, P3A 713) | 6 | §33.6 |
| FFOREST-REF-259 | SyntheticFixtureInRealGate (exit 8): synthetic: true or Transferred Landbase in real gate | 8 | §33.6 |
| FFOREST-REF-260 | UnregisteredDialect (exit 3): inbound file lacks row in registries/dialects.toml | 3 | §33.6 |
| FFOREST-REF-261 | QuarantineRowDrop (exit 8): quarantine dropped rows (rows_dropped > 0); unit/log-rule pooling is P2 105/106 | 8 | §33.6 |
| FFOREST-REF-262 | CrossDomainCalibrationPool (exit 3): calibration pools streams across distinct regions | 3 | §33.6 |
| FFOREST-REF-263 | Retired: UnderpoweredCalibrationClaim → P2 §10.8 FFOREST-REF-226 LanePowerInsufficient | 3 | §33.6 |
| FFOREST-REF-264 | T3BoundaryBreach (exit 7): in-process GPL/TIPSY link or raw copyrighted T3 export | 7 | §33.6 |
| FFOREST-REF-265 | ParcelPiiUnstripped (exit 7): parcel owner name or mailing-address token detected after quarantine | 7 | §33.6 |
| FFOREST-REF-266 | RealEntityAttribution (exit 7): synthetic artifact names real company or Nation (absorbs retired P3C 411) | 7 | §33.6 |
| FFOREST-REF-267 | MissingRegisteredArtifact (exit 8): mirrored file or corpus member absent from CAS (blocks stand-in; replaces 551) | 8 | §33.6 |
| FFOREST-REF-268 | ResolverEndpointUnavailable (exit 5): scheduled resolver fetch failed or exceeded retry budget (replaces 554) | 5 | §33.6 |
| FFOREST-REF-269 | RiderConditionUnmet (exit 7): release omits/alters LICENSE:12–62 or targets off distribution_targets.toml (P5A G-RIDER) | 7 | §33.6 |
| FFOREST-REF-270 | VintageRevisionConflict (exit 6): retroactive source revision conflicts with bound OutcomeVintageRule | 6 | §33.6 |
| FFOREST-REF-301 | MNPI wall | 7 | 28.14 |
| FFOREST-REF-302 | Tenant or fund wall | 7 | 28.14 |
| FFOREST-REF-303 | Basket-side wall | 7 | 28.14 |
| FFOREST-REF-304 | Missing human authority token | 7 | 28.14 |
| FFOREST-REF-305 | Exceeds mandate | 7 | 28.14 |
| FFOREST-REF-306 | Mandate expired or revoked | 7 | 28.14 |
| FFOREST-REF-307 | Signature act reserved for a human | 7 | 28.14 |
| FFOREST-REF-308 | World mismatch | 7 | 28.14 |
| FFOREST-REF-309 | Veto window open | 7 | 28.14 |
| FFOREST-REF-310 | Plan deviation beyond tolerance | 7 | 28.14 |
| FFOREST-REF-311 | Authority separation not proven | 7 | 28.14 |
| FFOREST-REF-312 | Structuring over window | 7 | 28.14 |
| FFOREST-REF-313 | Reservation exceeds line or shared resource | 7 | 28.14 |
| FFOREST-REF-314 | Occurrence conflict | 6 | 28.14 |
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
| FFOREST-REF-401 | CounterfactualNotObservable: real counterfactual asked above its ceiling (G-CARB-1) | 3 | §22.7 |
| FFOREST-REF-402 | ContrastOnly: physics lane asked for an absolute probability (G-RISK-5) | 3 | §21.7 |
| FFOREST-REF-403 | StaleHazardLandscape: hazard product predates the unit's disturbance (G-RISK-4) | 6 | §21.7 |
| FFOREST-REF-404 | Retired: see P2 §7.5 UnbudgetedUnknowns, FFOREST-REF-490 | 3 | §21.7 |
| FFOREST-REF-405 | Retired: see P2 §7.5 FFOREST-REF-122 AbsenceNotEvidence | 3 | §21.7 |
| FFOREST-REF-406 | Retired: see P2 §11.5 NoClaimWording, FFOREST-REF-491 | 3 | §21.7 |
| FFOREST-REF-407 | Retired: see P2 §11.5 NoClaimWording, FFOREST-REF-491 | 3 | §23.5 |
| FFOREST-REF-408 | LegalConstraintPriced: legal constraint as a penalty (G-OBL-3) | 3 | §23.5 |
| FFOREST-REF-409 | PlanCrossesRequirement: plan crosses a law-bound requirement (G-OBL-3) | 7 | §23.5 |
| FFOREST-REF-410 | SovereignDataWithoutAgreement: untokened sovereign join (G-SOV-1) | 7 | §23.5 |
| FFOREST-REF-411 | Retired: see P5B §33.6 FFOREST-REF-266 RealEntityAttribution | 7 | §23.5 |
| FFOREST-REF-412 | DeterminationRequired: transition needs a named human role (INV-OBL-2) | 7 | §23.5 |
| FFOREST-REF-413 | RequirementInputUnknown: SMZ, species, boundary or operability `unknown` | 3 | §23.5 |
| FFOREST-REF-414 | ContractorQualificationUnverified: award on unverified certification or insurance | 7 | §24.5 |
| FFOREST-REF-417 | Retired: see P2 §8.6 FFOREST-REF-109 UnregisteredConversion | 3 | §24.5 |
| FFOREST-REF-418 | AgentExtractionNotReconciled: agent extraction used as evidence | 3 | §24.5 |
| FFOREST-REF-419 | Retired: see P2 §7.5 FFOREST-REF-104 NonIdentifiable | 3 | §24.5 |
| FFOREST-REF-420 | MachineCommandRefused: request to command equipment | 7 | §24.5 |
| FFOREST-REF-421 | Retired: see FFOREST-REF-315 (P4 §28.14; exit 6) | ? | §24.5 |
| FFOREST-REF-422 | Retired: see FFOREST-REF-314 (P4 §28.14; exit 6) | ? | §24.5 |
| FFOREST-REF-490 | UnbudgetedUnknowns: decision-facing claim without one admissible UU term (G-UU) | 3 | §7.5 |
| FFOREST-REF-491 | NoClaimWording: banned wording in system-authored prose (G-NOCLAIM-1) | 3 | §11.5 |
| FFOREST-REF-501 | FaBalanceNotAuthoritative: balance without an FA certificate | 3 | §25.5 |
| FFOREST-REF-502 | EvidenceTripleIncomplete: posting missing a triple member | 7 | §25.5 |
| FFOREST-REF-503 | PostingGranularityRefused: per-load or quantity-leg posting | 3 | §25.5 |
| FFOREST-REF-504 | FaUnavailable: FA environment or foundation failure; intent held | 5 | §25.5 |
| FFOREST-REF-505 | FaContractMismatch: FA usage/verification failure, pin drift or bad dry-run reply | 8 | §25.5 |
| FFOREST-REF-506 | FaOutcomeUnknown: no FA outcome; reconcile slot by key | 9 | §25.5 |
| FFOREST-REF-507 | FaRejected: FA refusal, conflict or safety, carried in `cause` | 3, 6 or 7 by FA exit | §25.5 |
| FFOREST-REF-508 | PolicyObjectMissing: computation needs an unadopted policy | 7 | §25.5 |
| FFOREST-REF-509 | UnverifiedTaxRule: `[U]` rule outside Sim | 3 | §25.5 |
| FFOREST-REF-510 | AfterTaxWithoutEntityGraph: after-tax figure without an entity graph | 3 | §25.5 |
| FFOREST-REF-511 | UnrealizedProfitNotEliminated: intercompany profit left in | 3 | §25.5 |
| FFOREST-REF-512 | MetricWithoutRulesVersion: QoE or bridge metric without `rules_version` | 3 | §25.5 |
| FFOREST-REF-515 | SecondRuntimeId | 8 | §30.9 |
| FFOREST-REF-516 | CxOutsideRuntime | 8 | §30.9 |
| FFOREST-REF-517 | FeatureGateInForestry | 8 | §30.9 |
| FFOREST-REF-518 | UnpinnedDependency | 8 | §30.9 |
| FFOREST-REF-519 | LiftDrift | 8 | §30.9 |
| FFOREST-REF-520 | SiblingTypeInFormat | 8 | §30.9 |
| FFOREST-REF-521 | Retired: see P5B FFOREST-REF-269 RiderConditionUnmet | 7 | §30.9 |
| FFOREST-REF-522 | ClosureCrossing | 8 | §30.9 |
| FFOREST-REF-523 | NotOnAllowlist | 8 | §31.9 |
| FFOREST-REF-524 | LayerBackEdge | 8 | §31.9 |
| FFOREST-REF-525 | ContractIncomplete | 8 | §31.9 |
| FFOREST-REF-526 | OracleToolUnpinned | 6 | §30.9 |
| FFOREST-REF-530 | CardPinMismatch | 6 | §32.11 |
| FFOREST-REF-531 | CardBasisUnmapped | 3 | §32.11 |
| FFOREST-REF-532 | CardIncompleteForLaw | 3 | §32.11 |
| FFOREST-REF-533 | SurfaceOutsideValidity | 3 | §32.11 |
| FFOREST-REF-534 | SurfaceProvenanceMismatch | 6 | §32.11 |
| FFOREST-REF-535 | WorkerClosureUndeclared | 3 | §32.11 |
| FFOREST-REF-536 | WorkerUnavailable | 5 | §32.11 |
| FFOREST-REF-537 | UpstreamCardNotLanded | 6 | §32.11 |
| FFOREST-REF-538 | SpatialObservationInCard | 3 | §32.11 |
| FFOREST-REF-551 | Retired: MissingRegisteredArtifact → FFOREST-REF-267 | 8 | §33.6 |
| FFOREST-REF-552 | Retired: ArtifactDigestMismatch → P2 §12.5 FFOREST-REF-218 DigestMismatch | 8 | §33.6 |
| FFOREST-REF-553 | OracleLanePreprocessorFailure (exit 5): Month 0–2 external GIS oracle or FVS subprocess failure | 5 | §33.6 |
| FFOREST-REF-554 | Retired: ResolverEndpointUnavailable → FFOREST-REF-268 | 5 | §33.6 |
| FFOREST-REF-560 | Retired: see P3C FFOREST-REF-505 FaContractMismatch | 8 | §30.9 |
| FFOREST-REF-561 | Retired: see P3C FFOREST-REF-505 (exit 8) or 506 | 8 | §30.9 |
| FFOREST-REF-562 | Retired: see P3C FFOREST-REF-506 FaOutcomeUnknown | 9 | §30.9 |
| FFOREST-REF-563 | FaLinkRefused | 8 | §30.9 |
| FFOREST-REF-570 | McpCliMismatch | 6 | §30.9 |
| FFOREST-REF-571 | McpEnvelopeLost | 5; 9 after an execute verb | §30.9 |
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
| FFOREST-REF-700 | NoClaimInDomain | 3 | 14.6 |
| FFOREST-REF-701 | GrowthStepResidual | 8 | 14.6 |
| FFOREST-REF-702 | PartialCycleUnsupported | 3 | 14.6 |
| FFOREST-REF-703 | UnpairedContrast | 3 | 14.6 |
| FFOREST-REF-704 | NonIdentifiable, names the separating measurement | 3 | 14.6 |
| FFOREST-REF-705 | UnlabelledBoardFeet | 3 | 14.6 |
| FFOREST-REF-706 | ProjectionIsNotEvidence | 3 | 14.6 |
| FFOREST-REF-707 | Retired: EvalidMix → P5B FFOREST-REF-257 (exit 3) (R1 R-04) | 3 | 14.6 |
| FFOREST-REF-708 | MechanismAxesDeclared | 3 | 14.6 |
| FFOREST-REF-709 | OracleOutputAsEvidence | 3 | 14.6 |
| FFOREST-REF-710 | DisaggregationMismatch | 8 | 14.6 |
| FFOREST-REF-711 | RollForwardResidual | 3 | 14.6 |
| FFOREST-REF-712 | PreferredFamilyUnsupported | 3 | 14.6 |
| FFOREST-REF-713 | Retired: SnapshotUnpinned → P5B FFOREST-REF-258 (exit 6) (R1 R-04) | 6 | 14.6 |

Blocks (spine §S10): 100–199 domain law and semantic; 200–299 evidence, data, licence, confidentiality, provenance,
staleness; 300–399 authority, mandate, walls, SoD, release; 400–489 claim limits (risk, carbon, obligations); 490–499
Part II claim-limit guards; 500–599 integration: FA bridge, FrankenSim worker, external oracles, MCP sidecar; 600–699
gym; 700–799 forest state, growth and inventory.
