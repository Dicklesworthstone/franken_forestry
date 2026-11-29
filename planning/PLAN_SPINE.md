# PLAN SPINE — FrankenForestry (binding conventions for every plan writer)

Status: DRAFT v0.1 (2026-11-28). Owner of this file: lead operator. Every section writer of
`COMPREHENSIVE_PLAN_FOR_FRANKEN_FORESTRY.md` must follow it; deviations go back to the lead, not into prose.

## S1. Names (ADR-NAME-01)

- Product: **FrankenForestry**. Repo: `~/projects/franken_forestry`.
- Crate prefix **`fforest-`**; binary **`fforest`**; daemon binaries `fforestd` (optional service), `fforest-authd`
  (authority, own OS user) and `fforest-sealer` (sealed truth, own OS user; bin target of `fforest-gym`). Refusal codes **`FFOREST-REF-nnn`**. Gate ids `GATE-<AREA>-nn`; kill ids `KILL-<AREA>-<n>`.
- Why: crates.io name `ffor` is an unrelated crate (checked 2026-11-28: `ffor` 0.0.7 "primitive counter library";
  `fforest`, `fforest-core`, `franken-forestry` → 404). `ffs-` is frankenfs. Brenner passes B3–B7 wrote `ffor-*`;
  the plan renames every `ffor-X` to `fforest-X` and `FFOR-REF-` to `FFOREST-REF-`.

## S2. Labels and tags (inherited from franken_mining, unchanged)

- **FACT** verified, with `path:line`, command, or MOR_CASE `E###`. **DESIGN** proposed. **HYPOTHESIS** testable,
  untested. **TARGET** measurable goal. **OPEN** unresolved, always with an owner, a deadline milestone and a
  **fail-closed default**. **[U]** literature not verified locally (context, not proof).
- Evidence anchors: MOR_CASE ids `E###`; Brenner hypotheses `H-B<n>-<x>` (bead ids `bb-***`); cross-exam `X<n>`;
  MOR audited claims `C###`; idea-wizard ideas `IW-nn`.
- Every number in the plan carries its basis: units, support, and whether it is FACT, DERIVATION (inputs shown) or
  ASSUMED. No naked numbers in the plan either.

## S3. ID families used in the plan

| Family | Form | Example |
|---|---|---|
| Architecture decisions | `ADR-<AREA>-nn` | ADR-GYM-03 |
| Invariants | `INV-<AREA>-n` | INV-CX-1 |
| Guards | `G-<NAME>` | G-OBL-3 |
| Refusals | `FFOREST-REF-nnn` (1xx domain law, 2xx evidence/data, 3xx authority/policy, 4xx safety-semantic, 5xx integration, 6xx gym) | FFOREST-REF-604 |
| Gates | `GATE-<AREA>-nn` | GATE-GYM-PX-01 |
| Kills | `KILL-<AREA>-<n>` with a pre-named fallback | KILL-GYM-FAM |
| Bets | `BET-<n>` (program) / `BET-<AREA>-n` | BET-B1-2 |
| Open items | `OPEN-<AREA>-n` (owner, deadline, fail-closed default) | OPEN-DATA-3 |
| Risks | `RISK-nn`; pre-mortem causes `PM-n` | PM-2 |
| Work packages | `WP-nn` | WP-04 |
| Beads (plan) | `BD-nnn`, table `| Bead | Title | Depends on | Done when |` | BD-014 |
| Formats | `FMT-<NAME>-n` | FMT-ENV-1 |
| Upstream asks | `UA-<REPO>-n` | UA-FSIM-2 |
| Milestones | `M0`…`M4` (M0 = months 0–3, M1 = 6, M2 = 12, M3 = 18, M4 = 24) | M2 |

## S4. Plan outline and section ownership

Part 0 Document control · Part I Thesis · Part II Epistemic core · Part III The forest end to end ·
Part IV The gym, agency and the agent surface · Part V Substrate, suite, FrankenSim and data ·
Part VI Verification, gates, kills and risks · Part VII Milestones, work packages and beads · Appendices.
(Section-level outline: §S8 below, filled after B2 and the cross-exams land.)

## S5. "Implemented" (seven parts; inherited)

A capability is Implemented only when all hold: (1) code merged; (2) CONTRACT.md states inputs, outputs,
invariants, refusals and no-claims; (3) unit tests and at least one known-answer or oracle test; (4) its gate record
exists with arithmetic and the command that produced it; (5) it is reachable from a registered verb (or is a
library used by one); (6) its claims carry evidence class and provenance; (7) a fresh agent can use it from
`fforest robot-docs` alone. Anything less is "exists", "scaffolded" or "planned" — say which.

## S6. Style

Decisions, not essays. Short paragraphs; tables for registers. Each subsystem section follows: What it owns →
Decisions (ADRs with one-line reasons) → Types and interfaces (Rust sketches marked DESIGN) → Invariants →
Refusals → Verbs → Gates/kills → OPEN → What it does not claim. Cite Brenner/MOR anchors for every load-bearing
choice. Rename `ffor-` → `fforest-` everywhere.

## S7. Program-level choices already settled (from Brenner verdicts; cross-exam may amend)

1. Six dependency postures: Consume, Lift, Data, Worker, Oracle, Pattern (B1).
2. Exactly one asupersync package id (`=0.7.0`) in the main closure, owned by `fforest-runtime`; kernels never see
   a `Cx` (B1 INV-CX-1…4).
3. Geometry is a compile step: an ingest closure compiles a sealed, coordinate-free **Landbase** (B1 H-B1-F).
4. matdb: upstream only physical-property card data + oracle tests; biological/economic cards in the downstream
   `fforest-cards` corpus; forestry data-consumes seed-v1 at a pinned commit (B1 H-B1-H).
5. The gym's scored unit is a **ConfirmationRequest** over a hashed **PolicyArtifact** vs a baseline slate, CRN-
   paired on sealed wood-basket worlds across a misspecification family, α_i = α/[i(i+1)], receipts only (B3).
6. Decisions are compared as feasible contingent policies against time-stamped offers and reserved capacity
   (DecisionCard / PlanCertificate), not as point optima (B4 H-B4-E).
7. Wedge: 10–25k-acre East Texas / West Louisiana loblolly wood-basket micro-gym (`Analog-SabinePine-01`) +
   tabular PNW/BC economic bench; full FS-1 at M2, FS-2 at M3, FS-3/FA at M4 (B5 H-B5-E).
8. Risk/carbon/obligations: every number is World, Contract or Counterfactual; hazard from a sealed historical
   event-set backbone with a UU tail; physics only as bounded contrasts; legal constraints never priced (B6).
9. Agency: one protocol in four worlds (Sim, Replay, Shadow, Real); autonomy per action class only where
   consequences resolve inside the mandate review period; slow decisions authorized as a ratified PlanOfRecord;
   signature acts per-effect; CLI canonical, MCP a thin out-of-process projection (B7).
10. Scope control by WIP (≤ 8 open crates), phase-gated crate creation, not LOC ceilings (B1 SCOPE-1…4).

## S8. Section-level outline (DRAFT; final numbering fixed at integration)

- **Part 0 Document control** — §0.1 how to read (labels, anchors, tags) · §0.2 how this plan was produced
  (MOR_CASE, Brenner B1–B7 + X1–X7, idea wizard, MOR audit; account-switch incident disclosed) · §0.3 decision
  register (ADR index) · §0.4 "Implemented" · §0.5 change control and plan-size discipline (no audit history in the
  plan body; history lives in `planning/`).
- **Part I Thesis** — §1 what "solving timberland management" means here; the paradox and its resolution ·
  §2 program bets with falsifiers · §3 readers and users, worked journeys · §4 goals, non-goals, anti-goals ·
  §5 flagships FS-1/2/3 and the wedge `Analog-SabinePine-01` · §6 what was learned from franken_mining (rules).
- **Part II Epistemic core** — §7 Claim, evidence classes, knowledge states, measurand families
  (World/Contract/Counterfactual), absence classes A0–A4, UU forms · §8 units, bases (SG, moisture, log rules),
  money, time (`ForestTime`, rational days, as-of) · §9 spatial support and the Landbase contract · §10 forecast
  registry, proper scores, monitors, the honesty loop · §11 guards, refusals, exit codes, no-claim flags ·
  §12 ledger, CAS, provenance, determinism classes, replay.
- **Part III The forest end to end** — §13 Landbase compilation (ingest closure) · §14 forest state, growth and
  inventory belief (B2) · §15 silviculture and regimes · §16 harvest scheduling and PlanCertificate · §17 woodflow:
  procurement, sale forms, merchandising, logging, haul, dispatch · §18 mills and conversion (sawmill, kiln worker,
  OSB, pulp, residues) · §19 wood-basket markets and price observation · §20 valuation and capital allocation (LEV,
  DCF, HBU, acquisitions, dispositions) · §21 disturbance and risk (event-set backbone, contrasts, insurance) ·
  §22 carbon and ecosystem markets · §23 obligations: regulation, certification, consultation, sovereignty ·
  §24 field operations and the twin of record · §25 accounting, tax and the FA bridge · §26 DecisionCards, the
  PlanOfRecord and the company tier.
- **Part IV The gym, agency and the agent surface** — §27 the gym (unit of work, env kernel F-rules, worlds and
  misspecification families, baselines, lanes, detectors, known answers, planted exploits, budgets, determinism) ·
  §28 agency and assurance (four worlds, action classes, mandates, ladder, plan-of-record, delegation chain,
  scorecards, COI/MNPI, quarantine) · §29 the agent surface (verb registry, CLI, envelope, triage, robot-docs, MCP
  projection, GATE-AGENT-01).
- **Part V Substrate, suite, FrankenSim and data** — §30 postures, closures, pins, one `Cx` · §31 crate atlas,
  layers, WIP scope control · §32 FrankenSim and matdb expansion program (UA-FSIM-*) · §33 public-data lane
  (sources, mirrors, licence tiers, confidentiality, validation corpora MVC-0/1/2) · §34 franken_accounting bridge
  and upstream asks (UA-FA-*).
- **Part VI Verification, gates, kills and risks** — §35 verification doctrine (four claims never conflated;
  pinned oracles; known answers) · §36 gate register with arithmetic · §37 kill criteria and fallbacks ·
  §38 pre-mortem and risk register · §39 OPEN register.
- **Part VII Milestones, work packages and beads** — §40 milestones M0–M4 with exit criteria · §41 work packages ·
  §42 bead table.
- **Appendices** — A Brenner register (H, verdicts, cross-exam dispositions) · B idea-wizard outcomes · C MOR audited
  findings · D math compendium · E public-data catalog · F licensing and confidentiality register · G glossary ·
  H registry schemas (verbs, action classes, refusals, lifts, sources, dialects) · I refusal catalog.

## S9. Crate atlas (ruled; see ADJ_lead_X1-X7.md). Modules first, crates when a boundary is earned.

Control (ADJ X2 SCOPE ruling): milestone-locked crate + verb allowlists enforced by `xtask check-allowlist`
(GATE-SCOPE-01); main workspace ≤ 12 crates through M1; WIP alarm ≤ 8 crates under active change after M1.
A "module" below is a `mod` inside the named M0–M1 crate, written with the future crate boundary (own
CONTRACT section, no back-edges) so the split at its unlock milestone is mechanical.

| Workspace | Crate (M0–M1) | Modules at M0–M1 → later crates (unlock) | Owns |
|---|---|---|---|
| main | `xtask` | — | allowlist, lifts, caps, registry generation, gate records |
| main | `fforest-core` | `ids`, `units`, `time`, `money`, `refusal`, `kernelctl`, `authz` (→ `fforest-authz` M2), `lift`, `sha256`, `canonical`, `registry`, `data_contract` | ids, `Qty` and bases, `ForestTime`, money basis, refusal registry types, KernelCtl, WorldKind/action-class/mandate types |
| main | `fforest-claim` | `claim`, `measurand`, `absence`, `uu`, `guards` | Claim, evidence classes, knowledge states, World/Contract/Counterfactual, A0–A4, UU forms, NL rules |
| main | `fforest-ledger` | `cas`, `ledger`, `witness`, `replay`, `forecast_registry` | append-only ledger, CAS, author segmentation, register-before-resolve |
| main | `fforest-runtime` | — | sole asupersync `=0.7.0` owner; regions, budgets, cancellation; kernels never see `Cx` |
| main | `fforest-landbase` | `manifest`, `coverage`, `terrain`, `network`, `amend` | sealed coordinate-free Landbase (30 m grid + exact polygon coverage + terrain + network) |
| main | `fforest-growth` | `state`, `families`, `inventory` (→ `fforest-belief` M2), `regen`, `fit`, `cards` (→ `fforest-cards` M2) | forest state, growth/mortality/regeneration families, inventory belief, card corpus reader |
| main | `fforest-market` | `woodflow` (→ M2), `value` (→ M2), `market`, `contracts`, `regime` | bucking/merchandising, haul, sale/contract forms, wood-basket market, LEV/DCF/continuation |
| main | `fforest-gym` | `gen`, `env`, `policy`, `baselines`, `arena` (→ split M2) | sealed worlds, env kernel, policy artifacts on a frozen interpreter, baselines, confirmation requests |
| main | `fforest-verify` | `testpit`, `scores`, `monitors`, `gates`, `forecast` | known answers, oracles, planted exploits, proper scores, e-processes, gate records |
| main | `fforest-cli` | `verbs` (generated from `registries/verbs.toml`), `envelope`, `robot_docs` | binary `fforest` |
| main (bin) | `fforest-sealer` | bin target of `fforest-gym`, not a separate crate | separate-OS-user process holding sealed worlds, seeds and scorer secrets (INV-P1) |
| ingest | `fforest-geo` | `crs`, `vector`, `raster`, `cog`, `gpkg`, `shp`, `las` | CRS subset and formats (ingest closure only) |
| ingest | `fforest-ingest` | `mirror`, `sources`, `licence`, `confidentiality`, `quarantine`, `dialects`, `compile` | mirrors, licence tiers, confidentiality, quarantine → compiled Landbase + corpora |
| M2 unlock | `fforest-schedule`, `fforest-belief`, `fforest-mill`, `fforest-hazard` (event set, damage, contrast lane, survey/absence, insurance module), `fforest-obligations`, `fforest-authz`, `fforest-authd` (bin, separate OS user), `fforest-effects`, `fforest-field`, `fforest-mcp` (own closure), `fforest-cards`, `fforest-woodflow`, `fforest-value`, `fforest-score` | | |
| M3 unlock | `fforest-carbon`, `fforest-bench-pnwbc` (spatial PNW/BC lane) | | |
| M4 unlock | `fforest-capital` (acquisition/disposition/HBU), `fforest-fa-bridge` (subprocess `fa --json`), accounting pack | | |
| worker | `fforest-fsim-worker` (separate workspace, nightly-2026-07-06, FrankenSim path deps) | M2+ | kiln, char/pyrolysis, stem-to-board studies → reduced surfaces and cards |

## S10. Refusal code allocation (writers allocate inside their block; Appendix I consolidates)

| Block | Meaning | Owner part |
|---|---|---|
| 100–199 | domain law and semantic: units, bases, measurand mixing, tails from marginals, rights bundles, rule editions | II, III |
| 200–299 | evidence, data, licence, confidentiality, provenance, staleness. Sub-blocks: 201–249 P2 (§7–§12); 250–299 P5B data lane (§33, App. F) | II, V |
| 300–399 | authority, mandate, walls, SoD, release (B7 301–312 keep their numbers) | IV |
| 490–499 | Part II claim-limit guards (UnbudgetedUnknowns, NoClaimWording) | II |
| 400–489 | claim limits: counterfactual not observable, contrast-only, stale landscape, sovereign data, legal constraint priced, unbudgeted unknowns, no-claim flags | III (risk/carbon/obligations) |
| 500–599 | integration. Sub-blocks: 501–514 P3C FA-bridge content (§25); 515–549 and 560–599 P5A (substrate, worker, oracles, MCP transport); 550–559 P5B: only 553 OracleLanePreprocessorFailure (external oracle) is live; 550–552 and 554–559 are retired (data-lane codes live in 250–299) | III, V |
| 600–699 | gym: invalid/ineligible request, insufficient power, unreleased outcome, sealed-truth access (B3 601–610 keep numbers) | IV |
| 700–799 | forest state, growth and inventory: out of validity box, unsupported family, support mismatch | III (§14) |

Exit codes (adopted from franken_mining E026 by B7; franken_accounting's own exit table differs — its 4 is
"environment" and it has no 9 — and is translated at the bridge, §25.4): 0 OK; 2 usage; 3 domain-law refusal; 4 degraded (partial result,
reasons listed); 5 foundation I/O; 6 conflict/stale; 7 safety/authorization (mandate exceeded/expired, wall,
missing token, signature act, absent separation); 8 verification failure; 9 outcome unknown — never retry
blindly (includes an unacknowledged outbox delivery: "an effect may have happened; reconcile by occurrence id with evidence").
An `Indeterminate` claim value is a successful result (exit 0 or 4), not exit 9. Never 1. Writers cite exit codes by number and name only from this table.

## S11. Hard invariants every part must respect (program level)

- INV-P1 (P00 unknown 1): sealed truth, world seeds and scorer secrets live in a separate process under a
  separate OS user (`fforest-sealer`), never in files readable by the agent account; GATE-SEAL-01 attacks it.
- INV-P2: no number without units, support, as-of time and evidence class (no naked numbers).
- INV-P3: Sim/Shadow/Replay receipts never satisfy a Real release guard.
- INV-P4: forecasts are registered before their resolution data exist (register-before-resolve).
- INV-P5: kernels are pure functions of (inputs, KernelCtl); same inputs + same build + same determinism class →
  identical outputs.
- INV-P6: legal constraints are constraints, never priced (G-OBL-3); compliance, certification, consultation
  and verification are never asserted by the system (six hard-wired false flags).
- INV-P7: one asupersync package id in the main closure.
