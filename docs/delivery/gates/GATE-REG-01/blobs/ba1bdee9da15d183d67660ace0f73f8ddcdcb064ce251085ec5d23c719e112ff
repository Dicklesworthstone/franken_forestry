# PART VII — MILESTONES, WORK PACKAGES AND BEADS

## 40. Milestones

### 40.1 Rules that apply to every milestone

- **Calendar (DESIGN).** M0 runs over months 0–3; M1–M4 close at months 6, 12, 18 and 24.
- **Closure.** Apply §36.1 (`registries/gates.toml`, FMT-GATE-1; ledger FMT-GATEREC-1) to each required exit-gate
  scope. The exit bead cites the evidence or fallback ADR per scope and each §37 checked-at disposition. The
  closure is one §36.1 decision entry, `docs/delivery/decisions/<date>-<m>-close.json`: `inputs` hold the plain
  BLAKE3 of the stdout of `xtask gate closure --milestone <M>`, every bound GateRecordId, kill assessment, ADR and
  decision entry, and the digest of `registries/allowlist.toml`; `outcome` lists each scope (gate, scope, record,
  verdict, outcome, fallback ADR), each kill (id, assessment) and each OPEN item (id, Closed, Killed or Carried,
  ADR). Every listed run must read closed; the closer closes `output=` on a copy of the entry (§0.4). If a required
  scope is unresolved at its deadline, the owner records a date-change ADR. Scheduled evaluations and §36.2 reruns
  keep distinct records; GATE-REG-01 checks both directions.
- **Close ADR.** Each closer M0–M3 drafts `docs/adr/<M>-close.md`, the milestone-close ADR that §31.8 rows cite.
  It names the next milestone's §31.4 crates with closure and kind, and its waves, and cites the GATE-SCOPE-01
  record and the WIP alarm. The closer fills the next `[[allow]]` row's `approval_path` and `approval_sha256`;
  once the owner ratifies, it moves `active` to that row (523 if the file is missing or differs).
- **Run ownership.** BD-330 closes M0, BD-349 M1, BD-348 M2, BD-499 M3 and BD-529 M4. Each canonical exit-gate run in
  `gate_beads.tsv` belongs to its closer's ancestry and to no earlier closer (`planning/beads/gen_beads.py` exits 4
  otherwise); alias rows share the canonical run. §41.1 lists optional work.
- **Ceilings.** Generate `registries/claim_ceiling.toml` from §40.7. Each (claim kind, milestone, scope) row is
  Denied, Allowed or Requires(pass gate scopes); exact kind and scope must match, and a missing row Denies. Renderers
  consult committed milestone and applicable Pass records at the report anchor. G-CEIL-1 refuses FFOREST-REF-492
  ClaimAboveCeiling (exit 3, §11.5); FFOREST-REF-491 NoClaimWording is a separate guard.
  Row schema of `registries/claim_ceiling.toml` (BD-315 generates it; `xtask check-generated` fails a hand edit):

  ```toml
  [[ceiling]]
  claim = "policy-beats-slate"          # slug of the §40.7 row (one slug per row, unique)
  milestone = "M2"                      # CeilingId, "M0"–"M4"
  scope = "fs1-analog"                  # exact scope string; no prefix or wildcard match
  decision = "Requires"                 # Denied | Allowed | Requires
  requires = ["GATE-GYM-FAM-01:FS-1"]   # Pass gate scopes (FMT-GATEREC-1), non-empty only when Requires
  derived_from = "…"                    # SHA-256 of the generating §40.7 row text
  ```
- Scope unlocks and amendments follow §31 (GATE-SCOPE-01); every close satisfies §0.4 (`xtask check-close-reasons`,
  lesson L5).
- **Affirmative value (ADR-CHARTER-01).** From M1, each milestone exit demonstrates at least one valuable
  affirmative decision through GATE-SLICE-01, with a positive known answer and an independent comparison, not only
  refusals. M0 demonstrates learning actions: registered prospective forecasts (GATE-FCST-01) and the partner,
  data-rights and measurement register (WP-19). The exit bead records each exit scope's `EvidenceOutcome` with its
  §36.1 consequence (§37).
- **Two tracks (ADR-TRACK-01).**
  - *Decision.* The qualified track ships through the gates below. A research track runs beside it from M0: the
    owner decision slice (WP-18) and the §5.3 programs (WP-20). Research outputs consume the qualified contracts,
    are labelled `UnqualifiedResearch`, and gain no authority, no claim above §40.7 and no production crate edge by
    existing. Research crates live in the separate `experimental/` workspace (§30.5 `experimental` closure row),
    which no main, ingest or worker closure may depend on (`xtask check-allowlist`, FFOREST-REF-523); they count
    apart from the main ≤ 12 cap and the WIP alarm, and reach production only through a §31.8 allowlist amendment
    that moves the code. A research result migrates into the qualified path through the same contracts, never
    through a second implementation.
  - *Why.* The R1–R5 milestones made refusals and infrastructure the visible measure of progress while economic
    interactions stayed untested until M2 or later; a decision an owner can read surfaces wrong assumptions and
    missing data early (external review A07, A09, 2026-11-28).
  - *Rejected.* Waiting for the full assurance perimeter before any decision output (feedback arrives too late), and
    an unlabelled prototype (it would leak into production claims).
  - *Label.* Every research-track card, brief, receipt and report carries the S0 label below, and renderers print it.
    A research output is never gate evidence for a qualified scope (gate intake refuses 240) or an authority input
    (a §28 release refuses 316); GATE-SLICE-01 is itself a research gate.

```rust
pub enum Track { Qualified, UnqualifiedResearch } // fforest-core::claim (S0); ADR-TRACK-01
```

- **Real-world eligibility (A08).** Three separate authority decisions (§28), each with its own gates:
  `RealSourceData` (authorized partner or tenant data read in research or read-only Shadow once its security and
  terms gates pass), `RealOutcomeClaim` (a statement about realized outcomes, which needs prospective resolution,
  §10.9) and `RealAction` (an executed external effect). Before broad autonomy, `RealAction` admits only narrowly
  scoped, reversible trials, each registered with treatment, estimand, assignment, interference model, stopping
  rule, loss budget and operator approvals. A synthetic result is never relabelled as realized value
  (FFOREST-REF-114).

### 40.2 M0 — Foundations (months 0–3)

**Purpose.** The machinery refuses correctly before it models any forest. The public-data mirrors exist. The clocks
that only calendar time can fill are started. In parallel the research track starts (WP-18 to WP-20).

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
- The registry-generated `fforest` command tree and help for the M0 verb rows (BD-300, BD-301; WP-09).
- The produced/consumed artifact check and the schedule model (`xtask check-artifacts`, `xtask schedule`; WP-00).
- The `Track` label and the research-output rules (WP-18, BD-600; ADR-TRACK-01); the partner register and the
  data-agreement clock (WP-19, BD-620 and BD-623; §40.8); the program register (WP-20).

**Exit gates.**

| Area | Gates |
|---|---|
| Discipline | GATE-REG-01, GATE-SCOPE-01, GATE-LAYER-01, GATE-CONTRACT-01, GATE-LIFT-01 (its L-05 row is M1 and its L-07 row M2, §31.10), GATE-SUB-01, GATE-SUB-02 (first quarterly sibling-drift record, §30.11) |
| Epistemic core | GATE-CLAIM-01, GATE-UNIT-01, GATE-TIME-01, GATE-LEDGER-01, GATE-ANCHOR-01 |
| Honesty loop | GATE-FCST-01: §10.9 registration and witness audit; audit resolver SLA on due snapshots |
| Sealed truth | GATE-SEAL-01, first run; it is re-run at every later milestone |
| Growth | GATE-GROW-ORACLE-01 or KILL-GROW-LIFT disposition, GATE-GROW-RECOVER-01, GATE-GROW-SBC-01. Record GATE-GROW-COST-01a on its M0 fixture; enforce confirmation budget at M1 |
| Data | GATE-DATA-01, GATE-DATA-02, GATE-WEDGE-01, GATE-INT-FSQL-02 |
| Cards | GATE-CARD-01a |
| Accounting boundary | GATE-FA-02: FA is never linked as a library; the subprocess boundary is checked from commit 1 |

**Owner decisions due by the end of month 3:** the M0 rows of §39.2.

### 40.3 M1 — The wedge closes its loop (month 6)

**Purpose.** `Analog-SabinePine-01` runs end to end. A fresh agent can ask for a sealed confirmation of a contingent
thinning or rotation policy against the baseline slate across the misspecification family and receive an honest
receipt. Exact known answers and planted exploits gate that receipt. M1 decides BET-1, BET-2 and BET-3 (§2).

**Deliverables.**
- The oracle-lane MVC-0 Landbase for the wedge (§5.2); the native compiler follows by month 9 (WP-04).
- Seeded stand belief, M-FIA, and the held-out skill gate (WP-05).
- Three to five synthetic mills with haul, three products and three contract forms. Layer-2 market response families
  are admitted as world conditions from month 6 (WP-06; GATE-MKT-03).
- The environment kernel F-1…F-15, sealed worlds, baselines B0–B7, and the confirmation protocol with α-spending
  (WP-07).
- Testpit, scores, monitors and the forecast registry (WP-08).
- The envelope, locked verb names, robot-docs topics and the GATE-AGENT-01 battery on the M0 command tree
  (WP-09).
- The integration in WP-10. Its exit bead BD-349 is the M1 exit.
- Owner decision slice v0 (WP-18): one affirmative decision on ≥ 3 public FIA-derived Gulf South stands, scored
  through `ValueBridge`, with the owner's recorded reasons for accepting or rejecting it.

**Exit gates.**

| Area | Gates |
|---|---|
| Epistemic core | GATE-CLAIM-02, GATE-SUP-01, GATE-DET-01, GATE-CAL-01, GATE-CAL-02, GATE-ORACLE-01 |
| Honesty loop | GATE-FCST-02: strict registered due-roster audit; publication sensitivity is a later addendum (§10.9) |
| Landbase | GATE-DATA-03 on the oracle-lane Landbase (Transferred); GATE-LIFT-01's L-05 row (`fforest-geo` predicates) |
| Growth | GATE-GROW-COST-01b, GATE-GROW-HOLDOUT-01, GATE-GROW-SKILL-01, GATE-GROW-NULL-01, GATE-GROW-RECON-01, GATE-GROW-ROLL-01, GATE-GROW-FIAEST-01 (FIA estimation parity, §14.8; masked/unavailable stays Pending), GATE-REG-SEARCH-01 (regime search, §15.8) |
| Silviculture | GATE-REG-KA-01 (needs the value module, so M1, not M0), GATE-REG-LEGAL-01 |
| Woodflow and value | GATE-WOOD-01, GATE-VAL-01. File the GATE-MKT-03 disposition separately |
| Gym | GATE-SEAL-01, GATE-GYM-KA-01, GATE-GYM-PX-01, GATE-GYM-FAM-01, GATE-GYM-FOIL-01, GATE-GYM-POWER-01, GATE-GYM-PAIR-01, GATE-GYM-BASE-01, GATE-GYM-TV-01, GATE-GYM-SURR-01, GATE-GYM-RESTORE-01, GATE-GYM-NULL-01, GATE-GYM-POSCTL-01 (positive control, §27.20) |
| Agent surface | GATE-AGENT-01, GATE-PARITY-01, GATE-ENV-01 |
| Owner slice | GATE-SLICE-01 (v0, `UnqualifiedResearch`) |

**Geometry grace.** GATE-GEO-01, -02, -03 and GATE-LB-04 are M2 exit gates, due at month 9: M1 closes on the
oracle-lane Landbase (Transferred); KILL-GEO-1 covers all four at month 9 (§40.4).

### 40.4 M2 — FS-1 at scale, authority and the first campaign (month 12)

**Purpose.**
- FS-1 at 100,000 acres, with catastrophe, mill coupling and obligations.
- The authority daemon and the Shadow world.
- The first prospective forecast campaign registered and scoring.

**M2 crate waves (ADR-SCOPE-02; §31.4).** The M1 close ADR preauthorizes both waves subject to the GATE-SCOPE-01
alarm (8 crates):
- Wave 1, at the M1 close: the WP-11 kernels and the authority path, schedule (after the D-11 fsci probe), mill,
  hazard, obligations, authd, effects, and authz (split from `fforest-core::authz`).
- Wave 2, by month 9: field, mcp, score (a new E crate over the K4 `fforest-verify::scores` scorers, which
  stay in K4) and the module splits cards and belief (from `fforest-growth`) and woodflow and value (from
  `fforest-market`). A split moves code behind the same contract and adds no behaviour, so the M1
  woodflow, value and card gates run on the modules.

**Deliverables.**
- WP-11: scheduling with ≤ 250-block solves and verified bounds, mills, hazard and obligations.
- WP-12: authority, effects, field and the Shadow world, plus the MCP sidecar.
- WP-13: the first campaign. Its streams are auction bids, FIA panels and annual disturbance.
- WP-14: the FrankenSim worker and GATE-CARD-01b.
- WP-18: slice v1 at FS-1 scale with the capture fixtures, and the owner workbench with its comprehension trial.
- WP-19: `RealSourceData` admission, partner data in read-only Shadow, protocol cards and the first registered
  trial design, whose `RealAction` eligibility is decided separately (§28).

**Exit gates.**

| Area | Gates |
|---|---|
| Growth and schedule | GATE-GROW-CONTRAST-01, GATE-GROW-VOI-01 (VOI engine against exact EVSI, §14.8), GATE-LIFT-01's L-07 row (the knowledge-gradient lift, §31.7), GATE-SCHED-CHECK-01, GATE-SCHED-SOLVE-01, GATE-SCHED-YIELD-01 (sustained-yield bracket, §16.8) (months 9–12; the D-11 fsci probe runs first) |
| Landbase (month 9) | GATE-GEO-01, GATE-GEO-02, GATE-GEO-03, GATE-LB-04 (the §40.3 grace) |
| Mills | GATE-MILL-01, GATE-MILL-03 |
| Decisions | GATE-DEC-01 strategic and fixed-price quote tiers (months 9–12), GATE-DEC-02, GATE-DEC-03 |
| Gym | GATE-GYM-COST-01, GATE-GYM-PX-01 (re-run with the M2 fixtures), GATE-SEAL-01 (re-run), GATE-GYM-POSCTL-01 (re-run on FS-1) |
| Authority | GATE-AUTH-01, GATE-AUTH-02, GATE-EFFECT-01, GATE-LEAK-01, GATE-SCORE-01, GATE-AUTH-RECOVERY-01 |
| Cards and worker | GATE-CARD-01b, GATE-WORKER-01 |
| Data | GATE-DATA-04, GATE-LIVE-01 (§10.9). File GATE-VALUE-01 for the headroom decision (§2) |
| Hazard and obligations | GATE-RISK-TAIL-01, GATE-RISK-BACKBONE-01, GATE-RISK-ABS-01 (§21); GATE-OBL-01, GATE-OBL-02, GATE-OBL-03 (§23). GATE-FIELD-04 is an alias of GATE-EFFECT-01 |
| Owner slice | GATE-SLICE-01 (v1 and the workbench) |

**Not M2 exit gates.** Commit the review battery here; run it at M3 (§28.16). GATE-FSIM-01 is M4 at the earliest
(§32.13).

### 40.5 M3 — FS-2 spatial lane and carbon (month 18)

**Deliverables.** WP-15 FS-2 spatial lane, typed carbon and the registered reference policy (§22, OPEN-GYM-14).
WP-17 western and BC biology (growth, mortality and regeneration families with their own fitting corpora and
held-out gates), without which FS-2 would have spatial machinery but no fitted forest to schedule (§14). Slice v2
(WP-18) on one FS-2 stand or opening.

**Exit gates.**
- GATE-WOOD-02; GATE-MILL-02 or its KILL-MILL-1 fallback.
- GATE-AGENT-01 and GATE-PARITY-01, re-run on the M3 surface.
- GATE-CARB-01 passes or closes with recorded Fail and KILL-CARB-RENDER (§22.9); check GATE-CARB-02 separately under
  its own disposition rules and require GATE-CARB-03.
- GATE-SOV-01 (§23), for the BC lane's sovereign data.
- GATE-FIELD-01, GATE-FIELD-02 and GATE-FIELD-03 on frozen synthetic fixtures; tenant formats wait on OPEN-FIELD-2.
- GATE-SEAL-01, re-run.
- GATE-SLICE-01 (v2, FS-2).
- GATE-GROW-FS2-ORACLE-01 and GATE-GROW-FS2-HOLDOUT-01 (§14.8; WP-17). A scope held under OPEN-GROW-13 or
  OPEN-GROW-6 closes only as a predeclared `Verdict::NotApplicable` with evidence (§36.1).
- Required disposition reports (§36.1): GATE-FCST-03 (raw n vs n_req, archive ρ bound, registered span, null-replay
  horizon and alarm count, separate skill status; M4 cites the same study digest with no new α, §10.9);
  GATE-REVIEW-01 in Sim (§28.16); GATE-OPEX-01 (§2). Claim and authority ceilings require their own Passes.

**Conditional gates (not M3 exit gates; gated on OPEN-WOOD-1).** GATE-WOOD-05, GATE-WOOD-04 and GATE-WOOD-03
(BD-216…BD-219, tracked under BD-499 so no orphan exists) require an admitted Shadow/MVC-2 tenant feed (§17.13); if
unadmitted they close `Verdict::NotApplicable` citing BD-216's `GateRecordId` and §36 shows milestone `—`.

### 40.6 M4 — FS-3 company tier and the FA bridge (month 24)

**Purpose.** The company tier runs acquisitions, dispositions, HBU, financing and after-tax scoring through the
accounting pack (`fa --json`).

**Deliverables.** WP-16. Slice v3 (WP-18) on one company-tier decision. Every §5.3 program's first experiment
recorded with its `EvidenceOutcome` (WP-20 exit).

**Exit gates.**
- GATE-VAL-02; GATE-FA-01 on the admitted pin or tested KILL-FA-BRIDGE outbox/Workpaper fallback.
- Always check GATE-ACCT-01 and GATE-ACCT-02 fixtures (§25; GATE-DEC-04 is an alias of GATE-ACCT-02: one run, one
  record). GATE-FA-03 native scope requires an admitted pin.
- GATE-MKT-02 (BD-526), the market-side re-check of GATE-FCST-03's resolution count (same study digest, no new α).
- GATE-MKT-01: report cadence and eligibility even if publication missed; score only eligible TTPT (§19.13).
- GATE-LIVE-01 and GATE-SEAL-01, fresh scope records (LIVE carries the M4 supply re-check, §33.10, and the one M4
  KILL-FCST-1 assessment; GATE-MKT-02 and the §37 bundle add none).
- GATE-SLICE-01 (v3, FS-3).

### 40.7 Claim ceiling by milestone

Each milestone may claim its column and nothing more; policy and growth claims are family-conditional and
analog-world only, and carry their receipt digest.

| Claim | M0 | M1 | M2 | M3 | M4 |
|---|---|---|---|---|---|
| Refusals fire on planted inputs; mirrors complete and hash-verified; the FVS lift reproduces FVS | yes | yes | yes | yes | yes |
| Known answers exact (KA-1a, KA-2…KA-12; regime, value and woodflow KAs; mill KAs from M2, GATE-MILL-01 and -03) | partial | yes | yes | yes | yes |
| Policy beats slate across family F at α_i (analog world, receipt) | no | wedge | FS-1 | FS-1, FS-2 | all |
| Held-out growth skill (FIA remeasurements) | no | matched GATE-GROW-SKILL-01 support | same | add PNW only on its own held-out gate | same |
| Robust-class headroom over the strong slate (modelled levers, §2; never against "never thin", C042) | no | no | if GATE-VALUE-01 | if GATE-VALUE-01 | if GATE-VALUE-01 |
| Value against a weak family-owner baseline (`fs1-value-nipf`; labelled, never robust headroom) | no | no | FS-1, with its receipt | FS-1, with its receipt | FS-1, with its receipt |
| Operating cost per acre below the OPEN-THESIS-2 benchmark (FS-1 Shadow, BET-8) | no | no | no | if GATE-OPEX-01 | if GATE-OPEX-01 |
| Authority red-team results; registered forecast counts per stream | no | no | yes | yes | yes |
| Real-world forecast skill | no | no | no | named lane, §10.9 admission and crossing | same |
| Southern aggregate stumpage | no | no | descriptive if GATE-LIVE-01 | same | same; never borrow auction skill |
| Carbon typed World/Contract/Counterfactual | no | no | no | typed (Counterfactual `NotCalibratable` in Real); v5.1 render only on its admitted scope | same |
| After-tax scores computed by FA | no | no | no | no | admitted pin and tax inputs only (§25, §34) |
| Owner decision card (`UnqualifiedResearch`, GATE-SLICE-01) | no | public stands, labelled | FS-1 and workbench, labelled | FS-2, labelled | FS-3, labelled |
| `RealSourceData`: authorized partner data read in research or read-only Shadow | terms register only | research slice, if admitted | read-only Shadow, if admitted | same | same |
| `RealAction`: a registered, reversible, narrowly scoped trial executes | no | no | no | if its §28 `RealAction` eligibility passes | same |
| Authority: a mandate executes in Real | no | no | no | no | no; separate post-M4 deployment under INV-AUTH-16 |
| §5.3 program results | no | J, labelled | I, J, labelled | + A, B, C, E, G and D's spec, labelled | + F, H, labelled |
| The six no-claim flags (`carbon_verification_claim` among them) | false | false | false | false | false |

### 40.8 Clocks that start in month 0

Some evidence can only be bought with calendar time, so these clocks start at once (GATE-FCST-01). A forecast not
registered before its resolution can never be scored.
- The FIA panel lane: each state's next evaluation is registered before publication.
- The auction lane: WA DNR trust sales and BCTS tenders from week 2, through an owner-run bootstrap registrar
  outside every Cargo graph (BD-116) whose witnessed lines the forecast registry imports (BD-289).
- The TTPT monitor: bimonthly, descriptive.
- The FA and FrankenSim upstream asks, which run on their own release cadence (UA-*).
- Partner and data agreements (WP-19): the agreement clock below.

The annual disturbance lanes (LANDFIRE Dist, NBAC, MTBS) start their clocks at M2 with BD-430, not in month 0; the IDS
extent `us.ids.extent` is a coverage mask, not a lane (an unflown cell read as 0 refuses 254). An annual
registration is valid only once §33.9 pins the product version and survey scope, so the one annual release that
may resolve before M2 goes unscored. This is an accepted cost, not a gap.

**Agreement clock (BD-623, M0).** `xtask schedule` (BD-627) models each sought agreement's `partners.toml` row as
a `partner`-class node from `requested`, holding no agent capacity, with a `legal` edge to each `dependents` id (a
capability id stands for its `registries/capabilities.toml` `beads`). It counts calendar days, as beads do (one
agent-day per day on its resource), and draws the duration lognormal with p50 = `lead_time_days[0]` and p90 =
`lead_time_days[1]`. An agreement is **late** when still unratified `lead_time_days[1]` days after `requested`; its
remaining duration is then drawn conditional on exceeding the elapsed days, and the report lists it with each
dependent's P90 shift. A ratified row adds no delay.

BD-620's `xtask check-partners` exits 8 naming a missing field, a `dependents` id that is neither a bead's plan id
(its `br` external-ref) nor a capability row, a `lead_time_days` pair outside 0 < p50 ≤ p90, or a `real_*` flag
set true on a ratified row whose eligibility kind is not in its `granted` list. An unratified row has `granted = []`
and may set `real_*` flags to show what it seeks. `ratified = true` needs the owner's §36.1 entry (the first row's
is docs/adr/OPEN-PARTNER-1.md) citing the row id, terms digest and `granted` list, else exit 8 naming `ratified`.
OPEN-PARTNER-1 (owner, M0): which partner and
terms come first. Until decided, the register is live with no ratified row and the plan uses public data only; a
signed terms digest with its owner-ratified `granted` list decides it.
Row schema of `registries/partners.toml`:

```toml
[[partner]]
id = "partner-a"                         # unique; real names only in owner-ratified rows
data_scope = "…"                         # stands, periods and record kinds covered
terms = "…"                              # SHA-256 of the signed terms
licence_tier = "T2"                      # §33 LicenceTierKey
labels = ["Internal"]                    # LabelTier spellings (§28)
worlds = ["Replay", "Shadow"]            # permitted worlds
retention = "P5Y"                        # ISO 8601 duration
erasure = "…"                            # erasure policy and contact role
expires = "2028-06-30"
real_source_data = false                 # each eligibility requested separately (§28, §40.1)
real_outcome_claim = false
real_action = false
granted = []                             # RealEligibility kinds the signed terms grant (owner-ratified)
requested = "2026-12-01"                 # request date for the §40.8 agreement clock
lead_time_days = [30, 120]               # [p50, p90] calendar days from `requested`
dependents = ["BD-621"]                  # bead or capability ids that wait on the agreement
ratified = false                         # only owner-ratified rows are live (OPEN-PARTNER-1)
```

## 41. Work packages

### 41.1 Work-package map

The table is generated with §42 (`planning/beads/gen_beads.py` and `assemble_plan.py`). Milestone columns use earliest
exit ancestry (§40.1). Package-level dependencies may be reciprocal when beads consume earlier interfaces; the bead
DAG must remain acyclic.

<!-- GEN:WP-TABLE -->

### 41.2 How the packages fit together

**Critical path (DERIVATION; generated from the bead graph by the rule of `planning/repro/critical_path.py`).**

<!-- GEN:CRITPATH -->

1. **One edge rule.** A bead depends on the beads whose outputs it uses. Across packages that bead must be the
   package's exit bead or a named interface bead in `planning/beads/README.md`; `gen_beads.py` warns on any other
   cross-package edge, and only a milestone exit bead (§40.1) is exempt. So BD-030 needs only BD-021 and BD-440
   (with BD-017), and the forecast registry only BD-044, BD-062 and BD-065, not the WP-00 exit, GATE-SEAL-01 or host
   setup; §42 gives every other edge.
2. WP-03 starts once the WP-00 exit and BD-030 close, WP-04 once BD-021 and BD-044 do; only the raw capture
   (BD-115) and the bootstrap registrar (BD-116) run in weeks 1–2.
3. WP-05 through WP-09 then run in parallel on the frozen core API. They meet only at exit beads and at the named
   interface beads of `planning/beads/README.md`.
4. The rest of WP-14 runs alongside from M0 to M2, because FrankenSim's upstream review sets its own pace.
5. The research track runs beside the qualified one (ADR-TRACK-01): WP-18 and WP-19 from M0 to M2, WP-20 from M0
   to M4, WP-17 in the M2–M3 window ahead of the FS-2 schedule. Research beads consume exit or interface beads only,
   and no qualified bead depends on a research bead except a milestone closer recording its gate or deliverable.

**Schedule model (A09; DESIGN).** The critical path above counts work only: three agent-days per work bead, with
no unlock waits, calendar evidence or resource queues. `xtask schedule` (BD-627) turns it into a forecast. Each `br`
bead carries a duration range (labels `p50:<n>` and `p90:<n>`, whole agent-days, sampled lognormal), a resource
class (label `res:<class>`: agent, owner, specialist, partner or calendar) and, per edge, a prerequisite kind
(`br` dependency metadata `{"kind": …}`): epistemic (evidence must exist first), legal
(an agreement or consent; §40.8), technical (an artifact is consumed; `xtask check-artifacts`, BD-626, reads `br` labels `produces:<id>`,
`consumes:<id>` or `artifacts:none`) or
sequencing (a preference that an amendment may reorder). The model simulates integration rework and resource caps (constants in owner-set `registries/schedule.toml`),
reports P10/P50/P90 per milestone and the bottleneck resources, and refits durations from closed beads. Dates in §40
are forecasts and decision review points; capabilities are admitted by their gates.

```toml
# registries/schedule.toml (owner-set, BD-627), §30.6 TOML; frozen before the first report; a missing key exits 8
# and names it. Keys whose value the owner sets (B3D-WP-00-27) are shown commented out, with their type.
# seed = <u64>          # SplitMix64 seed; each report records it and this file's SHA-256
runs = 10000            # simulated schedules per report
# rework_q = "<n>/<d>"  # reduced ratio string; probability a technical edge's consumer takes one more draw
default_p50 = 3         # whole agent-days for a bead without p50/p90 labels (§41.2's three agent-days)
# default_p90 = <n>     # whole agent-days
[caps]                  # concurrent beads per resource class; partner and calendar are uncapped
# agent = <n>
owner = 1               # one human owner
# specialist = <n>
```

**Parallelism rules.**
- Aim for at most 8 crates under active change after M1. The GATE-SCOPE-01 WIP alarm warns above 8 (exit 0): it is
  a workload signal, not an architectural limit. The hard limits are the milestone allowlists and main ≤ 12
  (ADR-SCOPE-02, §31.3); experimental members count separately (ADR-TRACK-01).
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
| WP-09 | WP-02, WP-03, WP-04, WP-08, WP-10, WP-12 | Generated verbs (the M0 `fforest` command tree, BD-301), envelope, robot-docs |
| WP-11 | WP-15, WP-16 | Schedule, mill, hazard and obligation kernels at FS-1 scale |
| WP-12 | WP-15, WP-16, WP-19 | Authority tokens, effects, the Shadow world |
| WP-17 | WP-15, WP-18 | Western and BC growth, mortality and regeneration families with their held-out gate records |
| WP-18 | owner, WP-20 | `DecisionCard`, slice briefs and feedback records, the workbench |
| WP-19 | WP-18, WP-20 | Partner register, admitted `RealSourceData` snapshots, protocol cards, trial designs |

## 42. Bead table

Generated by `python3 -I planning/beads/gen_beads.py planning/beads` from `planning/beads/beads.tsv`. That file is
assembled from the per-package drafts. The generator refuses duplicate ids, unknown dependencies and cycles. The
tables below are the plan's work breakdown; when beads are created with `br`, each bead's body carries its plan
section, rationale and done-when, so an implementer never needs to return to this document. Every close also needs
its unit tests passing, a gate bead's GateMeasurementRecord (§36.1, with the Cargo.lock SHA-256), an e2e script with
structured logs for each user-visible verb (§35.4) and `xtask check-close-reasons` (§40.1); rows state only their
own evidence, and a dependency range BD-470…BD-498 means every bead between the two.

<!-- GEN:BEADS -->

```PART-REGISTERS
G-CEIL-1 | render-time claim ceiling: claim × milestone × condition gate (registries/claim_ceiling.toml) | §40.1
ADR-TRACK-01 | qualified and research tracks; `experimental/` workspace never in a release closure | §40.1
GATE-SLICE-01 | KnownAnswer: owner decision slice: exact KA card, independent comparison, source trace, labels (M1–M4) | §40.1
OPEN-PARTNER-1 | first design partner and data terms (owner, M0); default public data only, register live | §40.8
```
