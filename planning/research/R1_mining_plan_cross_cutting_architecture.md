# R1 · The cross-cutting architecture of the FrankenMining plan, digested for FrankenForestry

| Field | Value |
|---|---|
| Survey | R1 (FrankenForestry research series) |
| Date | 2026-11-27 |
| Source plan | `franken_mining/COMPREHENSIVE_PLAN_FOR_THE_DESIGN_OF_FRANKENMINING.md` (9,496 lines; v0.1 dated 2026-10-28, with round-7 corrections folded in) |
| Read in full | Part 0 (§0.1–§0.7), Part II (§6–§10), Part IV (§25–§32), Part V (§33–§36), Part VI §37–§38, §39 header plus WP-00 to WP-04 and WP-07, WP-08 and WP-14 to WP-20 bead tables, Appendix F, Appendix K.1–K.3 |
| Repository state checked | `README.md` (honest status, TL;DR to end), `Cargo.toml`, `franken-stack.lock`, `Cargo.lock`, `registries/`, `docs/delivery/README.md`, `crates/fmine-gen/CONTRACT.md` and its `seal.rs`/`worlds.rs`/`harness.rs`; git log (1,450 commits, 2026-10-29 to 2026-11-27) |
| Not read | Part I beyond §2–§4, Part III (§11–§24, the domain chapters), Appendices A–E, G–J. Where this digest cites them it says so |
| Labels | Statements about the mining plan's text are quotations or paraphrases of it. Statements about the mining repository are FACT from my own reads on 2026-11-27, and say how they were measured. Recommendations in §15 are mine and are DESIGN proposals for the forestry plan, not facts |

---

## 0. The shape of the thing in one page

FrankenMining is planned as an "evidence-native, asupersync-based operating system of record" for gold, copper,
silver and tin miners. Its spine is five ideas, each of which transplants directly to forestry:

1. **No naked numbers.** Every number crossing a crate boundary is a `Claim` with value or distribution, support,
   additivity, evidence class, computed colour, knowledge state, calibration flag, exactly one admissible
   unknown-unknown term, validity, provenance DAG, confidentiality, authority, optional forecast registration and a
   four-axis time stamp (§8).
2. **Register before resolve.** Every resolvable forecast is frozen and hashed before its outcome exists, then
   scored with a proper rule. Calibration is reported per family, segment and *author*, where the author can be a
   model, a person or `agent:model@version` (§10).
3. **Reconciliation is the truth signal.** The single place where every model meets reality (for mining, the
   material-flow reconciliation) is treated as a joint posterior, not a ratio (§20; not read in detail here).
4. **One authority mechanism.** An append-only delta ledger partitioned into single-writer authority cells, plus a
   content-addressed object store. Every database (fsqlite, fgdb, frankensearch) is a rebuildable projection (§26).
5. **The system never signs, classifies, certifies safety or actuates.** Four envelope flags are hard-wired false
   (`reserve_disclosure_claim`, `execution_authorized`, `geotechnical_signoff`, `regulatory_compliance_claim`).
   Agents prepare, humans authorize, and everyone is scored (§30.4).

The delivery logic is "start where trust is cheapest to earn": a read-only assurance wedge on public data plus
synthetic truth (M0–M1), a shadow-mode site pilot (M2), and the full operations twin last (M6).

---

## 1. The universal Claim (§7, §8)

### 1.1 The struct (verbatim from §8.1; DESIGN, crate `fmine-claim`, std-only S0)

```rust
#![forbid(unsafe_code)]
pub struct Claim {
    pub id: ClaimId,                      // BLAKE3 of canonical body; append-only; supersede, never edit
    pub subject: SubjectRef,              // DepositId | TractId | BlockSetId | DomainId | PlanPeriodId | StockpileId
                                          // | StreamId | EquipmentId | WbsId | TsfModeId | EstimateId | MetricId | CrewId
    pub quantity: QuantityKind,           // ContainedMetal{metal} | Tonnage{basis: Wet|Dry} | Grade(Compositional)
                                          // | Recovery | Throughput | Count | Probability{event} | Npv{deck} | UnitCost | Ratio ...
    pub unit: UnitSpec,                   // fmine-units: t, dmt, wmt, oz_t, lb, g/t, ppm, %, kWh/t, money(ccy)
    pub support: Support,                 // Spatial{Point|Interval|Composite|Smu|Panel|Bench|Stope|Polygon|Tract|Site}
                                          // × Temporal{Instant|Shift|Day|Month|Quarter|Year|Lom}
    pub additivity: Additivity,           // Additive{by: Mass|Volume|Metal} | NonAdditive{mix_rule: RuleId|Refuse}
    pub repr: Representation,
    pub epistemic: EpistemicStatus,       // KnownKnown | KnownUnknown(KuKind) | UnmodelledBudget
    pub evidence: EvidenceClass,          // §7.1
    pub color: fs_evidence::color::Color, // COMPUTED by fmine-claim::project_color; never caller-set
    pub state: KnowledgeState,            // §7.2; computed from validity, monitors, anchor
    pub calibration: CalibrationFlag,
    pub uu: UuTerm,                       // mandatory on decision-facing claims (G-UU)
    pub validity: Validity,               // ValidityDomain + price deck + technology + valid-time window + review_by
    pub provenance: ProvenanceDag,        // input ClaimIds; transforms {code rev, params, seed}; human acts; DocRefs
    pub confidentiality: Confidentiality, // join-semilattice {Public < Internal < Venture(V) < Mnpi(Wall)}; monotone taint
    pub authority: Authority,             // Computed{module, version} | Elicited{expert, protocol} | Attested{role, person, sig, scope}
    pub forecast: Option<ForecastRegistration>, // resolvable? source, horizon, scoring rule, segment, author
    pub time: QuadTemporalStamp,          // physical_valid_time, collection_time, availability_time, record_time
    pub supersedes: Option<ClaimId>,
}
```

Supporting enums (verbatim, abbreviated comments):

```rust
pub enum Representation {
    Closed(DistSpec),                                    // distribution family + parameters (fsci-stats backed)
    Ensemble { index_space: RealizationSpaceId, artifact: ContentHash }, // shared realization index (§9.5)
    Quantiles(Vec<(f64, f64)>),
    Interval { lo: f64, hi: f64, kind: IntervalKind },   // Enclosure | Credible{lvl} | Conformal{lvl, calib} | Manski
    Category(CodeClass),                                 // e.g. "JORC Indicated": a label, NEVER mapped to a probability
    Projected { value: f64, policy: ProjectionPolicyId, of: ClaimId }, // the point a book or disclosure must carry
    Refused(Refusal),                                    // NoClaimInDomain | NotObservable | NoUsefulBound(cause)
                                                         // | MnpiBarrier | NonIdentifiable | Stale | SupportMismatch
}
pub enum KuKind { Aleatory, Parametric, Structural { set: HypothesisSetId } }
pub enum CalibrationFlag {
    Calibrated { record: CalibRecordId, n: u32, cov80: f64 },
    Uncalibrated,
    Miscalibrated { record: CalibRecordId, bias: f64, inflation: f64 },
    NotCalibratable { reason: NotCalibReason },          // horizon > ledger history; unique event
}
pub enum UuTerm {
    ReferenceClass { epsilon: f64, shape: ContaminationShape, refclass: RefClassId },
    CatchAll { set: HypothesisSetId, floor: f64, refclass: RefClassId },
    FlipMargin { flips: Vec<fs_evidence::uncertainty::FlippingUnknown>, probability: NotStated },
    NotDecisionRelevant { justification: NonEmptyString },
}
```

Rationale kept in §8.2 "so later agents keep it": `support`/`additivity` exist because most domain errors are
change-of-support errors; `Projected` exists because books need one point but the point must name its policy and
keep the distribution reachable through `of`; `Category` exists because human classifications must never become
fabricated probabilities; `authority` is separate from `evidence` (NL-3); only `forecast`-registered claims can ever
earn calibration (NL-4); `uu` exists because "without it, every probability silently assumes its model is the whole
world".

### 1.2 Evidence classes (§7.1): *how* something is known

| Class | Meaning | Projected `fs_evidence::Color` |
|---|---|---|
| `Measured` | QA/QC-passed measurement with a characterized error model; known but revocable | `Validated{regime, dataset}`; `Verified{lo,hi}` reserved for interval enclosures |
| `Derived` | Deterministic function of other claims | `compose(inputs)` (weakest link) |
| `ModelledCalibrated` | Model output inside a domain with a scored track record | `Validated{regime: calibration domain, dataset: CalibRecordId}`; auto-demotes outside the domain |
| `ModelledUncalibrated` | Model output without a usable track record | `Estimated{estimator, dispersion}` |
| `Elicited` | Structured expert judgment (IDEA protocol), stored and scored | `Estimated` |
| `Transferred{aoa}` | Carried from an analogue with an area-of-applicability status | `Estimated` outside the AOA; `Validated` inside a validated AOA |
| `Assumed` | Stated without support | `Estimated{dispersion: ∞}` |
| `Assertion` | Unverified statement: LLM extraction, imported claim, agent proposal | Refused as a colour leaf until reviewed |

"Attestation is not an evidence class (NL-3)." A signature changes `authority`, never how well something is known.
The plan also has a naming rule: the evidence class "Measured" collides with the resource category "Measured", so
UIs render "Measured (instrument)" and prefix the code category ("JORC Measured"). Forestry will have the same trap
with inventory terms (see §15).

The repository adds `AgentUpload` as the grade of agent submissions into `CELL-QUAR` (§30.4); it is referenced in
§30.4 and §32.3 but is not in the §7.1 table, which is a small plan inconsistency.

### 1.3 Knowledge states (§7.2; the FSS lattice)

`known`, `estimated`, `unknown`, `conflicted`, `stale`, `not_observable`, `redacted`, `indeterminate`,
`not_applicable`. "`unknown` is not false. `not_observable` is not 'no detection'. `redacted` is not 'absent'."
Renderers MUST show the state *instead of* a number for anything other than `known`/`estimated` (G-EXEC).

### 1.4 The no-laundering rules (§7.3; each a property-tested invariant, INV-006)

| Rule | Statement (condensed) |
|---|---|
| NL-1 | Colour of a derived claim is `fs_evidence::color::compose` over inputs; never exceeds the weakest input; headlines use `fs_robust::weakest_color` |
| NL-2 | Evidence class of a derived claim is the weakest input under Measured > Derived > ModelledCalibrated > {ModelledUncalibrated, Transferred, Elicited} > Assumed > Assertion |
| NL-3 | Attestation is orthogonal; signatures change `authority` only |
| NL-4 | Calibration is not inherited; a derived claim is `Uncalibrated` until its own forecast family has resolved outcomes at its own support |
| NL-5 | Knowledge states never upgrade under conjunction (unknown ∧ known = unknown); `redacted` stays redacted; `not_observable` never becomes "absent" |
| NL-6 | Refusals are absorbing unless a declared fallback exists (e.g. Manski bounds) |
| NL-7 | Confidentiality is a join: MNPI ∨ public = MNPI |
| NL-8 | `franken_evidence::EvidenceLedger.calibration_score` is never hand-entered: `1 − min(1, max(|cov80 − 0.8|/0.2, KS_PIT))`, 0 when Uncalibrated; `fallback_active` mirrors `franken_decision::FallbackPolicy::should_fallback` |

Verified by PO-PLUMB-1 ("NL-1…NL-8 hold over 10⁵ random provenance DAGs", proptest with fs-evidence `compose`) and
GATE-PLUMB-E1 (100%).

### 1.5 The three admissible unknown-unknown forms (§9.3, B2 §3.9)

A decision-facing Claim MUST carry exactly one `UuTerm` (INV-015, G-UU). Only three forms are admissible (the fourth
variant, `NotDecisionRelevant`, needs a non-empty justification):

1. **Reference-class ε-contamination.** Belief set {(1−ε)·P_model + ε·Q}. ε and Q come from a `REFCLASS-` record:
   population, n, period, inclusion rule, similarity justification, verification tag and source document. An
   *unverified* reference class may inform internal decisions but is blocked from disclosure-facing claims (G-DISC).
   Example: capex overruns (Bertisen & Davis: mean +14%, half outside ±15%, 1 in 13 ≥ +100%) need a core-plus-blowout
   mixture (GB-32).
2. **Catch-all hypothesis h₀** (maximum-entropy null) with floor ε_ref. Naming a new hypothesis after a surprise
   debits h₀, then h₀ resets to ε_ref by renormalizing (PO-PLUMB-11: P(h₀) ≥ ε_ref after every revision), because
   "the base rate of conceptual surprise belongs to the domain and is not used up by naming one surprise". For novel
   deposit types, ε_ref is the Good–Turing unseen mass n₁/N over a versioned catalogue (GB-09).
3. **Flip margin, probability NOT STATED** (info-gap). Uses frankensim's
   `fs_evidence::uncertainty::FlippingUnknown{required_magnitude, bound}`; the type carries `NotStated` so no code
   path can turn it into a number. Executive reading: "unpriced unknown: the decision flips if X exceeds Y; no
   admissible reference class." Default for tailings failure probability, jurisdictional shocks and impairment
   headroom.

§9.3 then maps each business domain to its dominant KU, default UU form, the fast-resolving forecasts that fuel its
calibration, and who signs. Tailings is "Flip margin only. PoF is not stated without a vetted reference class."

### 1.6 Guards (§8.3, extended in §25.6 and per subsystem)

| Guard | Passes when | On failure |
|---|---|---|
| G-UU | A decision-facing claim has exactly one admissible `UuTerm`; any ε cites a `RefClass` | Refuse render: "unbudgeted unknowns" |
| G-EXEC | Not `Refused`, not `stale`; calibration shown verbatim; colour shown | Show the knowledge state instead of a number |
| G-DISC | Evidence ∈ {Measured, Derived, ModelledCalibrated}; no `Assertion`/`Assumed` in provenance; every RefClass verified; a CP/QP `Attested` record present | Block export; `reserve_disclosure_claim` stays false regardless |
| G-MNPI | Viewer capability ≥ claim confidentiality; `basis = Full` never crosses a wall | Serve the `basis = Public` twin, or `Refused(MnpiBarrier)` |
| G-ABS | Negative-evidence update only where effort coverage ≥ Medium and detection q ≥ q_min | Absence class A0/A1 (no update) or A4 (Manski bounds) |
| G-AOA | Dissimilarity ≤ d_max for analogue-transferred absolute probabilities | Interval or refusal |
| G-SUPPORT | Aggregation respects support and additivity | `Refused(SupportMismatch)` |
| G-CONS | Material-flow commits conserve mass and metal within tolerance | Commit refused (exit 3); reconciliation case opened |

§25.6 adds G-UNIT-1…5, G-CRS-1…3 and G-TIME-1…2 (see §4 below). Subsystems add G-TOUCH-*, G-HALL-*, G-FREE-*,
G-HEAD-* and so on. Naming convention: `G-<AREA>[-n]`.

### 1.7 Refusal codes (§8.4, §25.6, §31.3)

"Refusals are typed values, not errors." They render as plain sentences with a `fix` hint, after frankensim's
fs-scenario `Violation{code, what, fix}` (`crates/fs-scenario/src/scenario.rs:279`). Scheme `FMINE-REF-nnn`, families
by hundreds:

| Family | Codes |
|---|---|
| `1xx` domain law | 101 conservation; 102 support mismatch; 103 non-additive average; 104 non-identifiable attribution; 105 basis mismatch (wet/dry, metal stage); 106 unregistered or incompatible CRS; 107 undeclared unit, basis or time zone on import; 108 assay-availability lookahead (`AssayLagLookahead`) |
| `2xx` evidence | 201 no claim in domain; 202 not observable; 203 outside AOA; 204 unbudgeted unknowns; 205 calibration required for decision-grade use |
| `3xx` authorization | 301 MNPI wall; 302 venture wall; 303 residency; 304 missing human authority token |
| `4xx` safety-semantic | 401 unknown reactive ground → no ANFO plan; 402 unknown PAG → no NAF dump plan; 403 unknown moisture vs TML → no shipment release; 404 stale TSF instrumentation → no "within TARP" statement |
| `5xx` integration and sequencing | 501 FA refusal relayed (`FA-REF-nnn`); 502 stale anchor; 503 sibling capability unavailable, fallback engaged; 504 uncured/degraded adjacent fill → no secondary stope blast plan |

Exit-code mapping (§30.1): 1xx → 3; 2xx → 3; 3xx → 7; 4xx → 7; 5xx → 8 for digest or signature mismatch, 6 for stale
anchor. `registries/refusals.toml` is the single source; the compiled catalogue is generated from it and a CI check
compares code, meaning and exit code in both directions with §8.4, §25.6 and §31.3. (The round-7 audit found 4 of
25 codes agreeing across plan, registry and catalogue before this rule; Appendix K.2 #7.)

### 1.8 The envelope flags hard-wired false

INV-002: `reserve_disclosure_claim`, `execution_authorized`, `geotechnical_signoff` and
`regulatory_compliance_claim` are `false` in every envelope; "the envelope type has no setter for them", with a
golden test over every schema id (PO-ADIT-1). Every report also prints a `no_claim` line: "This report makes no
reserve disclosure claim, no execution authorization, no geotechnical sign-off and no regulatory compliance claim."

---

## 2. The forecast and calibration ledger, and surprise (§10)

### 2.1 Register before resolve (INV-008)

- Every resolvable Claim is registered with `record_time < outcome.valid_time`. Examples range from next month's F1
  by domain to P(≥1 discovery) in a tract over 10 years.
- The registration stores: the full distribution, the scoring rule, the resolution source, the horizon, the
  **segment** (model × domain × horizon × site) and the **author** (model version, named person or
  `agent:model@version`).
- The ledger is append-only, hash-chained, and supports bitemporal as-of replay (PO-PLUMB-8: every scored forecast
  had record time < outcome valid time; as-of replay bit-identical; violation → quarantine the segment).
- Public-lane forecasts are hashed and externally time-stamped *before* the issuer's release.
- **Technical-report assumptions are scoreable frozen forecasts** once their resolution criteria are written down in
  advance. Risk ratings resolve only on their stated event (the plan distinguishes "loss of operational control"
  from "loss of ownership").
- Bead BD-343 adds forecast *cohorts*: frozen membership, append-only assessments, overdue and missing outcomes
  shown, best and worst bounds, restated outcomes scored separately; "No missing outcome is dropped from a
  denominator; restatement never overwrites an assessment."

### 2.2 Scoring rules (§10.2)

| Quantity | Proper score | Diagnostics |
|---|---|---|
| Continuous | CRPS (and range-normalized CRPS for racing) | PIT histogram; coverage at 50/80/95% |
| Events | Brier; log score floored at p_min (the floor is a recorded design choice) | Reliability diagram |
| Spatial discoveries | Point-process log score of held-out discoveries | Expected vs observed by intensity decile |
| Quantile claims | Interval score (Gneiting & Raftery 2007) | — |

Model racing uses `fs_eproc::PairwiseRace` with a declared `LossSpan` (bounded scores only; out-of-span losses are
refused). Experts are scored with Cooke's classical-model performance weights on seed questions; expert scores are
visible only to the expert and case owner by default (OPEN-PLUMB-11).

### 2.3 Feedback into models (L3)

Per forecast family, log(actual/forecast) ~ N(μ_f + u_site, σ_f²) with coverage-restoring inflation κ_f, published
as visible `Correction{family, bias, κ}` claims; a published forecast shows raw, correction and corrected values.
The ledger scores both the raw and the corrected forecast as separate segments "so corrections are themselves tested
and cannot hide model drift". Small-n remedies in order: finest conditionally independent support; hindcast backfill
from the bitemporal record; simulation-based calibration on synthetic truth; reference classes.

### 2.4 Anytime-valid surprise monitors (L5, §10.4)

```rust
pub enum Monitor {
    Coverage(fs_eproc::bernoulli::BernoulliMixtureCs),   // anytime-valid CS on 1{outcome ∈ 80% interval}
    SpatialFrontPit { whitener: VecchiaWhitener, loc: BettingEProcess, disp: BettingEProcess },
    Race(fs_eproc::PairwiseRace),                         // model vs model on bounded scores
    NullRace { log_lr: f64 },                             // h₀ vs best named hypothesis
    Cusum { s: f64, h: f64 },                             // fast large shifts (pairs with Coverage)
    Aoa { di: f64, threshold: f64 },                      // dissimilarity of new inputs vs training
    Staleness { max_age: Duration },                      // instruments, surveys, reviews
    Conformal { stratum: StratumId, alpha: f64 },         // Mondrian coverage where exchangeable
}
```

- `Coverage` scores monthly reconciled totals (the conditionally independent support) as a Bernoulli-mixture
  e-value, alarming at e ≥ 1/α = 20. It is slow: at 58% true coverage, median time to alarm is about 26 months.
- `SpatialFrontPit` scores each polygon in `availability_time` order by sequential PIT under the registered joint
  (Vecchia) model, which is i.i.d. Uniform under the null however correlated the polygons; two bounded, centred
  betting scores (location and dispersion) with aGRAPA stakes alarm at 2/α. Simulated median detection is 22–36
  polygons (months, not years), false-alarm rate 3.8% over 600 null polygons (GB-08).
- Interference rule (§9.2): "No two adaptive layers write the same parameter"; L3 never reads a resolution that L5
  has not yet logged.

### 2.5 The UU → KU automaton and `InvestigationCase` (§10.5)

```text
Armed ──alarm(e ≥ 1/α | CUSUM | AOA exit | h₀ wins race | staleness)──► InvestigationOpen{case}
InvestigationOpen ──► { HypothesisAdded(debit h₀, reset floor)
                      | Recalibrated(visible Correction claim)
                      | DataDefect(QA/QC finding; supersede inputs)
                      | FalseAlarmLogged }
                  ──► Rearmed
```

"There is never a silent retrain." An `InvestigationCase` (after FSS §20.9) carries the triggering monitor and
evidence, competing explanations each a `HYP-`, VOI-ranked probes ("expected decision-loss reduction per resource,
not information volume"), an owner, deadlines and the resolution. Cases are first-class ledger objects; agents may
open them and propose probes; humans close them.

### 2.6 Plumb gates and kills (§10.8)

GATE-PLUMB-E1 (NL proptests 100%), -E2 (100% of resolvable decision claims registered before resolution; as-of replay
bit-identical), -E3 (misspecified synthetic mine: layered stack restores 80% coverage to ±5 points within 12
resolutions after an alarm, pooled over R ≥ 50 replicate worlds; a single global posterior documentably fails), -E4
(zero ε without a RefClass), -E5 (correctly specified control mine: one-sided 95% Clopper–Pearson upper bound on the
false-alarm rate ≤ α over N ≥ 1,000 null runs; sharpness loss < 10%). KILL-PLUMB-5 (executive rejects the epistemic
map → three-field card: range · evidence class · flip margin) and KILL-PLUMB-6 (> 1 false alarm per site per quarter
in the control; CUSUM tuned to ARL₀ ≥ 85·M). Note how round 7 sharpened these with explicit sample-size arithmetic
(R7-C120, R7-C122): a gate threshold comes with its pass probability under truth and under the alternative.

---

## 3. KK/KU/UU representation and reference classes (§9)

**Definitions (§9.1).** KK: evidence suffices at its support, *revocably* (a failed CRM cascades along the provenance
DAG to `stale`/`conflicted`). KU in three kinds: `Aleatory`, `Parametric`, `Structural{set}` (competing named models
in a `HypothesisSet`). UU: mass outside every named model, "never silently zero", budgeted in one admissible form,
detected by monitors, converted to KU through InvestigationCases. **Unknown known:** information the organization
holds but a claim did not use, computed as a set difference (§9.4).

**The layered stack (§9.2; B2 verdict: layered beats a single global posterior and credal sets).** Why not one
posterior: under M-open misspecification a posterior concentrates on the KL-nearest wrong model and coverage decays
as data grow (Grünwald & van Ommen 2017). Why not credal sets / Dempster–Shafer: conditioning dilates intervals,
DS combination is paradoxical under conflict, and no strictly proper scoring rule exists for imprecise forecasts, so
a ledger cannot calibrate them. They survive only in narrow roles (ε-envelope for irreversible actions at L7; Manski
bounds for unidentified inputs).

| Layer | Content | Cadence | Artifact |
|---|---|---|---|
| L0 Measurement | QA/QC-passed measurements with error models | Per event | `Claim{epistemic: KnownKnown, evidence: Measured}` |
| L1 Within-model Bayes | Tempered posterior power η ≤ 1, η calibrated on hindcasts, never hand-set | Per data event | Ensembles on a shared realization index |
| L2 Across-model | **Stacking** over structural alternatives plus a catch-all h₀ with a floor; BMA only with an explicit M-closed justification | Per model revision | `HypothesisSet{weights, h0_floor}` |
| L3 Discrepancy and reference class | Hierarchical bias/variance inflation per forecast family; outside-view priors | Per reconciliation period | `Correction{family, bias, κ}` |
| L4 UU term | One admissible form | Per review or alarm | `UuTerm` |
| L5 Surprise | Anytime-valid monitors | Continuous | `Monitor` automata |
| L6 Projection | FSS knowledge state, fs-evidence Colour, franken-evidence `EvidenceLedger` | On read | `KnowledgeCell`, executive map |
| L7 Decision | franken-decision contracts; CVaR / ε-envelope robust choice; human attestation gates | Per decision | `DecisionRecord` + `EvidenceLedger` |

**Reference classes.** `REFCLASS-` records live in `registries/refclass/*` (repo: `registries/refclass.toml`).
Required fields: population, n, period, inclusion rule, similarity justification, verification tag, source document.
GATE-PLUMB-E4 forbids any ε without a RefClass and any unverified RefClass on a disclosure-facing claim. BD-050
builds the registry.

**Unknown knowns (§9.4).** Every data asset (reports, databases, core libraries, *people*) is registered and every
model declares its inputs, so `UnusedRelevant(claim) = registered assets intersecting support and validity −
provenance(claim)`, ranked by EVOI(ingest)/digitization cost. LLM-extracted facts enter as `Assertion` and are
promoted only by deterministic re-derivation or a human `Reviewed` attestation.

**Shared realization index (§9.5).** Every stochastic engine draws from a registered realization space; realization
id `r` names the same world across modules (geology g, price p, cost c, execution x, country risk k). Ensembles
over the same space must be joined on `r`, never by independent sampling. RNG: keyed Philox lifted from frankensim
`fs-rand`, key = (space, r, module, entity id); transcendentals through `fmine-core::det`.

**Executive epistemic map (§9.6).** One row per decision-relevant Claim: P10/P50/P90, evidence · calibration (track),
UU term, top driver → cheapest move (net VOI). Plus a "What would change our mind" card per decision.

---

## 4. Units, money, time and CRS (§25)

The section exists because many reconciliation failures are "basis failures": wet tonnes as dry, `%` Cu averaged by
truck count, oz/st read as g/t, a mine grid read as UTM, a month-end cut at UTC midnight. "Each produces a believable
number that is wrong by a few percent. That is exactly the size of the signal §20 tries to detect." So basis is part
of the type, and the boundary refuses rather than converts (INV-014). Ordering matters: units and time precede
storage because "a format that gets them wrong cannot be repaired by better storage".

### 4.1 `fmine-units` (S0, std-only, stable Rust)

Modelled on frankensim `fs-qty` but **not lifted**, because fs-qty needs `generic_const_exprs` on
`nightly-2026-07-06`. Uses ordinary const generics and marker types.

```rust
/// A quantity is a value + a dimension + a basis. Basis is not a unit; it is what the number is *of*.
pub struct Qty<D: Dim, B: Basis, R: Repr = f64> { v: R, _p: PhantomData<(D, B)> }
pub enum MassBasis { Wet, Dry }
pub enum MetalStage { InSitu, Mined, Contained, Recoverable { card: CardRef }, Recovered, Payable, Sold }
pub enum ChemBasis { AsN, AsNO3, AsCaCO3, AsElement, Dissolved, Total }
pub type DryTonnes = Qty<Mass, Dry>;   pub type Grade = Qty<MassFraction, DryBasis>; // never Add
pub type PercentagePoints = Qty<FractionDelta, ()>;  pub type BankVolume = Qty<Volume, InSitu>;
```

Laws compiled into types, with a runtime refusal for untyped data: `Grade` has no `Add`, only
`mass_weighted_mean(&[(Grade, DryTonnes)])` (REF-103); `MetalMass<S>` adds only within stage S (REF-105);
`Grade × WetTonnes` does not compile; **wet to dry has no law** and needs a per-lot `MoistureClaim` (REF-105/403);
volume to mass needs a density Claim with method and support; chemical bases meet only through registered
stoichiometric laws (×4.427 for N→NO3); mass fractions must lie in [0, 1] on import; `%` ratio and percentage-point
delta are different types; non-additive attributes mix only through a registered `MixRule`.

**Exact constants** are rationals and convert by rounding once with a declared rule (1 oz/st = **240/7 g/t**).
**Representations:** engines compute in `f64`; accountable values crossing to the ledger or FA use `ExactQty` (i128
scaled decimal with a declared scale per dimension); `f64 → ExactQty` is an explicit logged rounding step.
**Money** `{ccy, minor: i128}` is a boundary type only; FX is always a Claim (source, date, rate type); two currencies
never add; prices come from versioned decks (INV-013). **Import boundary:** untyped numbers enter only through Portal
dialect rows; undeclared units are stored as `UNREGISTERED_UNIT`, viewable but uncombinable (REF-107).

### 4.2 `fmine-time` (S0) and quad-temporality (§6.3, §25.4)

Bitemporal (valid + record) is "not enough in mining". `QuadTemporalStamp`:
1. `physical_valid_time` (`ValidTime`: interval `[from, to)` in UTC ns i64 with granularity tag);
2. `collection_time` (when sampled; UTC ns + `TimeEvidence`);
3. `availability_time` (when the certificate or QA/QC disposition became visible to a decision-maker; ≥ collection);
4. `record_time` (`(cell, seq)` plus `TimeEvidence`; ordering across cells "never by wall clock, only by anchors").

Two query modes: `as_of_decision(t_dec, anchor)` (hindcasts, backtests, retrospective cards; keeps a record only if
`availability_time ≤ t_dec` and `record_time ≤ anchor(t_dec)`; INV-016, G-TIME-2, REF-108) and
`for_physical_period([t₀, t₁), anchor)` (period closes, grouped by physical time as known at the anchor).
`TimeEvidence{source: Gnss|Ptp|Ntp|DeviceRtc|Manual, offset_bound, sync_status, observed_at}` makes clock
uncertainty explicit (manual ≥ 60 s). `SiteCalendar` (IANA zone, production-day boundary, shift pattern, month-end
rule; DST as data; leap seconds not represented), `FiscalCalendar` (matches FA periods exactly), `Roster`, and
`Clock<'cx>` read only through the `Cx` TIME capability: K and E crates have no TIME, so engines receive times as
inputs and replay is deterministic. **No chrono or time crates** as direct dependencies or in public APIs;
calendar algorithms are std-only with known-answer tests against a pinned oracle table (PO-TIME-1, 1900–2200).

Anchors (§6.3): "a vector of `(cell, seq, digest)` high-water marks (FMT-ANCHOR-1, adopted from FSS `LedgerAnchor`
with `cell_id` and `residency_epoch`)". Every Claim, report and certificate names its anchor; unresolvable
cross-cell references yield `stale`/`not_observable`, never a guess (INV-012).

### 4.3 `fmine-crs` (S0)

An EPSG subset, not a PROJ port: WGS 84, UTM zones, the national datums actually used, registered Helmert
transforms with stated accuracy. **A local mine grid is a Claim** (fitted transform from control points; RMS
residual; control-point hull as validity domain; surveyor attestation; out-of-hull use flagged by G-CRS-2).
Ellipsoidal vs orthometric heights are distinct types; geoid grids are CAS objects. Unregistered coordinates stay
`UNREGISTERED`, viewable in their own frame, uncombinable (REF-106). Canonical encoding for hashing: f64 metres with
canonical bit patterns (no −0.0, no NaN). PROJ is a lab oracle only (≤ 1 mm projection math). US survey foot vs
international foot are distinct units (2 ppm).

POs: PO-UNIT-1 (exact round trips), PO-UNIT-2 (no bare `f64` for a physical quantity in K/E public functions; `xtask
check-claims`), PO-UNIT-3 (mass-weighted means invariant to split/merge of lots; metamorphic), PO-CRS-1, PO-TIME-1,
PO-TIME-2 (synthetic 1–21 day lab-turnaround lags).

---

## 5. Bedrock: authority, objects, sync, anchors and the runtime (§26)

### 5.1 One authority mechanism (§26.1, B4 SQ1)

"FrankenMining has **one** authority mechanism for its own facts": an append-only **delta ledger** partitioned into
single-writer **authority cells**, and a **content-addressed object store** (4 MiB chunks, fanout-16 Merkle per
object, **root-last** publication). fgdb, fsqlite and frankensearch are "derived projections only: rebuildable,
high-water-marked and never consulted as truth". The plan shows its hypothesis work: H1-A (fgdb as authority)
falsified for 3 of 5 contexts (fgdb cannot index a `Point` property in 1.0; no valid time yet); H1-C (fsqlite as
authority, the forced third) falsified because `FOR SYSTEM_TIME AS OF` works only for `:memory:`, "retained as the
best projection store"; H1-B survives conditional on GATE-STORE-01 with KILL-4 as fallback.

**Commit-time witnesses without a database.** A batch carries deltas plus witnesses ("sample `smp_X` exists and is
not superseded"; "conservation residual within tolerance"). The cell's narrow combiner checks witnesses against an
in-memory keyed index rebuilt from the log at open; a failed witness refuses (exit 6) and the caller recomputes:
optimistic concurrency without a database.

### 5.2 Authority cells (§26.2–§26.3)

A cell is `(context, scope)` with exactly one writer node. Classes: `CELL-EVID`, `CELL-DRILL`, `CELL-BELIEF` (CAS
roots named by the ledger), `CELL-TEL` (site segment log), `CELL-PLAN`, `CELL-FLOW` (conservation at commit),
`CELL-RSV`, `CELL-DEC` (decision ledger; rows schema-compatible with `franken_decision::DecisionAuditEntry` through
`fmine-decide`'s converter "so the format never depends on a runtime version"), `CELL-POST`, `CELL-QUAR`
(quarantined submissions: agent uploads, Avathon write-backs, foreign imports). Spatial indexes are "never
authority". **Census rule:** every context gets exactly one writer scope; enterprise-made corrections are routed as
correction requests the site writer adopts or refuses. "There are no shared writes."

Leases and fencing: a fencing epoch rises on every lease transfer and is persisted before use; batches carry
`(cell, epoch, seq, prev_hash)`; receivers refuse lower epochs (PO-BED-1). Lease transfer: seal and publish last
batch → transfer record names new holder and epoch+1 → new holder writes only after that record is anchored; a crash
leaves the cell read-only until `fmine doctor` confirms the epoch. Split brain → lower-epoch batches quarantined and a
conflict record opened; "Nothing is merged automatically." Cross-cell references are `(cell, seq, digest)` triples;
the **gluing check** (dangling-reference checker on every anchor publication) is "the only use of descent/sheaf
mathematics in Bedrock. Anything beyond a checker would be ornamental".

### 5.3 Topology and sync (§26.4)

Central authority is falsified by arithmetic (raw telemetry is 3–16× a satellite uplink) and safety; site-sovereign
everything is falsified for enterprise-born facts; hybrid per-context cells survive. Node roles: `site`, `regional`
(residency), `enterprise`, `relay`. Sync is pull-based through outbound-initiated sessions; logs reconcile by
**version vector**, objects by chunk manifests (want/have); every applied range is checked against a `SyncCert` (MMR
consistency proof); chunks move over QUIC/TLS through ATP. Raw telemetry stays on site; rollups replicate. GB-36:
"Merkle structures earn their keep as proofs, not as diff engines."

### 5.4 Persistence ladder and durable formats (§26.5)

Ladder (after FSS §13.2), same semantic suite on every rung: L0 in-memory reference (`fmine-ledger::reference`,
semantic oracle); L1 append-only segment files (production); L2 fsqlite persistence (only if KILL-4 fires).
**Formats live in S0 so they never depend on a runtime version**; hand-written, little-endian, versioned; readers
accept N and N−1; migration is a journaled rewrite into new CAS objects with golden fixtures, a fuzz target per
decoder and `fmine verify`. Formats: `FMT-LEDGER-1`, `FMT-SEG-1` (magic `FMNE`, CRC32C per record, MMR peaks in
footer), `FMT-CAS-1`, `FMT-TELSEG-1`, `FMT-BM-1`, `FMT-ANCHOR-1`, `FMT-SYNC-1`, `FMT-POST-1`, `FMT-CERT-1` (inputs
closure, code rev, seed, determinism class, output digest), `FMT-ENV-1` (robot NDJSON; the only format where serde is
permitted), `FMT-EXPORT-1`, plus `FMT-COL-1` columnar interval chunks (§29.4). Hashing: BLAKE3 for claim bodies,
SHA-256 for ledger chains and CAS chunks (aligns with ATP).

### 5.5 Exactly how asupersync is used (§26.6–§26.7, §27.5, §31.4)

- **Pin.** asupersync `0.5.0`, rev `78b64636e` (tag v0.5.0, the revision fgdb and FA pin), plus a
  `[patch.crates-io]` that keeps one `Cx` type. The "one package id" rule is a CI gate because 0.5 and 0.6 are
  semver-incompatible and Cargo would link both silently. GATE-PIN-06: move to 0.6.x only after fgdb, FA and fastmcp
  move; "It follows the suite and never leads."
- **Region tree with compile-time capability narrowing**, written `CapSet<SPAWN, TIME, RANDOM, IO, REMOTE>`:

```text
ProcessRegion(fmined, role ∈ {site, regional, enterprise, relay})
└── NodeRegion{node_id, role}                                        supervisor: rest_for_one
    ├── AuthorityRegion                                               rest_for_one
    │   ├── LedgerWriterRegion{cell}*      CapSet<0,1,0,1,0>  lease + fencing; TIME only as journaled TimeEvidence
    │   └── ObjectStoreRegion              CapSet<0,0,0,1,0>  CAS stage → verify → root-last publish
    ├── IngestRegion (site)                                           one_for_one
    │   ├── TelemetryRegion{source}*       CapSet<0,1,0,1,0>
    │   └── ImportQuarantineRegion{fmt}*   CapSet<0,0,0,1,0>  read-only staging; parsers; no TIME or RANDOM
    ├── ComputeRegion                                                 one_for_one
    │   ├── LawRegion                      CapSet<0,0,0,0,0>  stripped Cx: conservation, QA/QC, posting laws
    │   └── EstimationRunRegion*           CapSet<1,0,0,0,0>  tiles may spawn; seeds explicit; no IO
    ├── ProjectionRegion                   CapSet<1,0,0,1,0>
    ├── SyncRegion                                                    one_for_all per peer
    │   ├── PeerSessionRegion{peer}*       CapSet<1,1,0,1,1>  the ONLY REMOTE-capable region besides FinanceBridge
    │   └── TransferRegion{root}*          CapSet<0,1,0,1,1>
    ├── FinanceBridgeRegion (enterprise)   CapSet<0,1,0,1,0>  spawns the `fa` subprocess; local socket only
    ├── EffectRegion                       CapSet<0,1,0,0,0>  prepares EFFECT-* documents; never actuates
    └── OperationsRegion                   CapSet<1,1,0,1,0>  doctor, repair, CLI socket, MCP, TUI feed
```

- **Kernels get `Cx<cap::None>`** (plus SPAWN for estimation tiles); times and seeds are inputs, "which is what makes
  replay deterministic (INV-010)". Inner numeric kernels take a `FnMut() -> bool` cancellation closure.
- **Budgets.** `Budget{deadline, poll_quota, cost_quota, priority}` composes by `meet`. A per-region table states
  deadline, cost quota, priority and on-exhaust behaviour (ledger commit 250 ms → refuse with exit 6, retry same batch
  id; estimation run → cancel, partials never published; FA post → indeterminate, reconcile by idempotency key).
- **Durable obligations.** asupersync obligations are lifted to crash-surviving `OB-*` kinds: OB-SYNC-ACK, OB-SEAL,
  OB-POST, OB-REVIEW, OB-EFFECT, OB-LAB, OB-TARP, OB-COMMIT, each with "reserved when" and "must resolve by". PO-BED-5:
  closing a region implies every OB-* is resolved or durably persisted.
- **Cancellation protocol:** request → drain → finalize (stop offering; finish in-flight chunk, persist a receipt,
  flush `ProgressCertificate`; publish no root unless complete, release lease, record a quiescence proof).
- **Supervision (Spork):** one `AppSpec` per role compiled to a `CompiledSupervisor`; restart intensity 5 per 60 s per
  child; an escalated LedgerWriter puts the node into read-only degraded mode (exit 4) and is never silently
  restarted onto a possibly torn segment.
- **LabRuntime:** every protocol has `#[lab_test]` suites with virtual time, seeded schedules (seeds 0..999 in CI,
  10⁴ nightly, with DPOR), chaos (link drop p ∈ {0.01, 0.2}, a crash at every reserve/commit/publish boundary),
  asupersync oracles (task leak, obligation leak, quiescence, region tree, cancellation protocol) and FM oracles
  PO-BED-1…4, 10. Same seed → same trace digest; failing seeds keep a `CrashPack`.
- **Other asupersync surfaces used:** ATP over QUIC/TLS, RaptorQ, macaroons (`MacaroonKeyRing`), and the workspace
  crates `franken-evidence`, `franken-decision`, `franken-kernel`, confined to `fmine-decide`.
- **Three `Cx` types** (`asupersync::Cx`, `franken_kernel::Cx`, `fs_exec::Cx`); "Plan prose and code always say which
  is meant."
- **Known 0.5.0 defects and mitigations (§31.4):** (a) `Cx<cap::None>` can call `open_child_region` and get
  `Cx<cap::All>` at type level → `xtask check-caps` bans it outside `fmine-runtime` plus a runtime-mask lab test;
  (b) `MacaroonKeyRing::verify` accepts an all-zero signature when no retired key is set → always construct with a
  random retired key and an FM wrapper; (c) third-party caveats strippable → first-party caveats only; (d) plaintext
  ATP-over-TCP not refused off loopback → QUIC/TLS only; (e) durable ATP journaling is 0.6.0 → resumable chunk
  receipts and OB-SEAL.

Also: protocol automata in `registries/automata/*.toml` with CI checks (reachability, every non-terminal has a
cancel edge, Petri token conservation reserved = committed + aborted + live); at runtime every transition goes
through one `step(state, event) → Result<state, Refusal>` table, with "no ad-hoc state flips anywhere".

### 5.6 Failure modes F1–F12 (§26.11)

| # | Failure | Fallback |
|---|---|---|
| F1 | Satellite link down for days | Site keeps full authority; enterprise marks cells `stale(age)`; fresh-data decisions return exit 9 or refuse |
| F2 | `fad` down or its lease elsewhere | Append canonical intents to the outbox; replay under the same keys |
| F3 | FA law refusal | Slot → `Refused`; human triage; never auto-edit and re-key |
| F4 | Ingest overload | Seal early; downsample with a continuity receipt; raw ring buffer |
| F5 | Projection corrupt or behind | Discard and rebuild from the ledger; answers state their high-water mark |
| F6 | Split brain | Quarantine lower-epoch batches; conflict record; humans adopt or refuse |
| F7 | Torn segment after a crash | Read-only degraded mode; `repair plan` truncates to last verified record; history never rewritten |
| F8 | Lifted-code drift or upstream bug | Freeze at lifted version; re-lift by bead |
| F9 | Residency or MNPI breach attempt | Refuse before bytes move (exit 7); AccessEvent recorded |
| F10 | Missing or expired human authority token | Refuse (exit 7); no alternative path |
| F11 | asupersync pin mismatch in a closure | Merge blocked; coordinated bump only (GATE-PIN-06) |
| F12 | Dangling cross-cell reference | Consumer state `not_observable`/`stale`; dependent Claim not published |

Gates: GATE-STORE-01 (10⁵ holes / 10⁷ intervals rebuilt into fsqlite in ≤ 15 min), GATE-SYNC-01 (1,000 seeded lab
runs: 0 divergence, 0 duplicate applies, 100% SyncCert verified, 0 obligation leaks), GATE-SYNC-02, GATE-INGEST-01,
GATE-BM-01; KILL-4 (ledger persistence → fsqlite rung L2), KILL-5 (telemetry rate → edge pre-aggregation).

---

## 6. Suite consumption (§27, Appendix F)

### 6.1 Doctrine and postures

"*Consume, never fork*." A sibling is used in exactly one of five postures:

| Posture | Meaning |
|---|---|
| **Consume** | Cargo dependency at an exact pin, default features off unless listed |
| **Subprocess** | Robot CLI or daemon over a local socket; no crate in the graph |
| **Lift** | Copy with a provenance header, registry row and golden test; re-owned under `fmine-*` |
| **Oracle** | Dev or lab only; never in the runtime or CI graph of production crates |
| **Pattern** | Copy the design, not the code |

Every consumed foundation passes an `INT-*` admission gate before first production use, and has an `FD-` row with
pin, posture, owner and switch-over rule. "No executive deliverable may be blocked by an unconverged sibling: each
`FD-` row has a fallback that keeps the product shippable and honest." §37.4 restates this as the **dependency
firewall**: "A sibling capability enters only behind an adapter with a working local fallback."

### 6.2 FD-* rules (Appendix F)

- F.1: one `FD-<REPO>-00` row per foundation (canonical ids; `franken-stack.lock` must use them). Columns: FD,
  foundation, posture, pin, admission gate, fallback.
- F.2: upstream asks numbered `FD-<REPO>-01…`, each with priority (P0–P2), interim posture and switch-over rule.
- "Sibling repos are read-only to this program." The fix for an ask belongs to the sibling's maintainers, who file it
  as a bead in their own repo.
- Lesson recorded: the lock first used `-01` row ids that collided with F.2 ask ids (R7-C162).
- Admission-record validity (§34.2): an INT-* record is valid only if it cites a commit whose tracked `Cargo.lock`
  contains the foundation, with cargo-deny and one-package-id output committed beside it; a record written before
  the foundation is in the graph says `NOT_APPLICABLE` or `PENDING`, "never PASS".

### 6.3 Every sibling consumed, and how

| FD row | Repo | Posture | Pin (plan / lock) | Confined to | Fallback |
|---|---|---|---|---|---|
| FD-AS-00 | asupersync (+ franken-evidence, -decision, -kernel) | Consume | `=0.5.0`, rev `78b64636e` | `fmine-runtime` and above; evidence/decision crates in `fmine-decide` only | Stay on 0.5.0 with mitigations |
| FD-FA-00 | franken_accounting | **Subprocess** (`fad` + `fa --json`) | lock: `git:41363acb` | `fmine-fa-bridge`; "no FA crate anywhere" | KILL-1: monthly posting; local certified ledger with FA as draft adapter |
| FD-FSIM-00 | frankensim | **Lift-only** | lock: `git:20463525d…` | `fmine-core`, `-evidence`, `-numerics`, `-geom` | KILL-3: permanent lift-only |
| FD-FSQL-00 | frankensqlite | Consume as projection | `=0.4.12` | `fmine-projection`, `fmine-telemetry` | KILL-4 promotes to rung L2, "never to authority" |
| FD-FGDB-00 | frankengraphdb | Optional projection | lock: `git:b323bd17` | `fmine-projection` | KILL-2: fsqlite tables + in-memory fnx |
| FD-FSEARCH-00 | frankensearch | Consume | facade `=0.7.1` (quill BM25 + hash/model2vec; no ort/fastembed; wall-scoped indexes only) | `fmine-projection` | fsqlite FTS5 |
| FD-FNX-00 | franken_networkx | Consume; `preflow_push` oracle in a dev workspace | `git:9d710b1c` | projection, optimize, oracles | In-house graph code |
| FD-FSCI-00 | frankenscipy (11 `fsci-*` crates) | Consume, default features off | `=0.4.0` | numerics, calib, geostat, qaqc, recon, plan, plant | Own kernels, fsci as oracle |
| FD-FP-00 | frankenpandas (`fp-frame`, `-columnar`, `-types`, `-index`, `-join`; **not `fp-io`**) | Consume | `git:37bb94101` | telemetry, report | Own readers (fp-io pulls arrow/parquet/chrono) |
| FD-FNP-00 | franken_numpy | Oracle (`fnp-random`); consume (`fnp-io`) | `git:d32c4e04` | io, oracles | Own `.npy` codec |
| FD-FJ-00 | frankenjax (`fj-core`, `fj-lax`, `fj-ad`; never `fj-api`, which pulls `fj-ffi`) | Consume | `git:fa93fb77` | infer, decide | Build-time gradients via `fmine-derive` |
| FD-FSYM-00 | frankensympy | **Oracle, build time only** | `git:9d785d0` | `fmine-derive` | Separate pinned toolchain |
| FD-FMCP-00 | fastmcp (crates.io `fastmcp-rust`; the name `fastmcp` is unrelated) | Consume | `=0.13.0` | `fmine-mcp` only | The robot CLI stays the complete surface |
| FD-FTUI-00 | frankentui | Consume | `=0.9.0` | `fmine-tui` only | CLI and reports |
| FD-FMD-00 | franken_markdown, frankenmermaid | Consume | lock: `OPEN` | `fmine-report` only | Plain markdown without diagrams |

Patterns imported without code (§27.6): FSS (anchors, knowledge-state lattice, plane split), FTX (lift headers,
golden-hash guards, budget-overrun discipline), frankensim fs-scenario (`Violation{code, what, fix}`), FA (posture
closures, `franken-stack.lock`, FD rows), FA/fgdb (robot envelope, exit-code superset, doctor/repair), frankensim
fs-matdb (sealed corpora).

Numerics findings worth reusing (§27.3): there is no shared array type across fsym/fnp/fp/fsci/fj, so the plan
builds `fmine-array` plus adapters; fsci has real gaps (no sparse Cholesky, ILU-only `pcg`, a dense `linprog`); fj
"jit" is interpretation, so NUTS must be built. **ADR-RNG-01:** one production RNG (lifted frankensim Philox4x32-10);
fnp's Philox is an oracle only. L-5 bans tokio, hyper, reqwest, axum, rusqlite, sqlx, arrow, parquet, polars,
petgraph, chrono/time (direct), ort, fastembed, tantivy and C solver features.

### 6.4 What frankensim specifically supplies

Lift-only, because a path or git dependency would link asupersync 0.6.0 beside 0.5.0, frankensim needs
`nightly-2026-07-06` vs the suite's `nightly-2026-08-31`, `cargo check --workspace --all-targets` exits 101 on 15
targets, and a git dependency hits out-of-repo `../../../asupersync` paths. Lift waves:

| Wave | Source | Target |
|---|---|---|
| 0 | `fs-math/src/det.rs` (deterministic transcendentals) | `fmine-core::det` |
| 0 | `fs-rand` Philox + Sobol/Owen | `fmine-core::rand` |
| 0 | `fs-evidence` (closure of 3 modules), types only, stable-Rust `QuantitySpec` shim | `fmine-evidence` |
| 0 | `fs-ivl` predicates/expansions, `fs-math/eft.rs` | `fmine-geom::exact` |
| 0 | `fs-sparse` (CSR/COO, supernodal LDLᵀ + AMD, PCG, smoothed-aggregation AMG) | `fmine-numerics::sparse` |
| 0 | `fs-eproc`, `fs-voi`, `fs-robust` (CVaR), `fs-tropical` | `fmine-numerics::{eproc, voi, risk, tropical}` |
| 0 | `fs-assimilate/src/nonlinear/ensemble.rs` (EnSRF core) | `fmine-numerics::enkf` |
| 0 | `fs-blake3` | `fmine-core::hash` |
| 1 | `fs-rep-sdf/src/vdb.rs` (`VdbGrid<T: Copy>`, 310 lines) | `fmine-geom::vdb` |
| 1 | `fs-rep-mesh/src/winding.rs` | `fmine-geom::winding` |
| — | `fs-qty` | **Not lifted** (nightly) |

Also used as oracles: fs-uq `KlExpansion`, fs-bo `Gp`. Gated for later via `fmine-simbridge` (only after
GATE-FSIM-RECONV): `fs-airflow` network solve, `fs-conduction` seepage, `fs-solid` once Mohr–Coulomb exists. The full
per-crate disposition is in §13.9, which I did not read.

**Header contract (from FTX):** every lifted file starts with
`//! Provenance: frankensim <path> @ <commit>; licence <id>; Changes: <list>; Left out: <list>`;
`registries/lifts.toml` holds `{source, commit, sha256_at_lift, target, guard_test}` per file; `xtask check-lifts`
fails CI on mismatch. **GATE-FSIM-DRIFT** (quarterly): diff each lifted source at HEAD vs its pin; upstream change in a
lifted region opens a bead within 10 working days. **GATE-FSIM-RECONV:** four conditions (same asupersync pin, green
`cargo check`, same toolchain, INT-FSIM-001 one-package-id spike) before any Cargo dependency.

---

## 7. Crate map, layers and LOC budgets (§28)

**Naming (§28.1).** Prefix `fmine-`; binaries `fmine`, `fmined`, `fmine-mcp`, `fmine-tui`; env `FMINE_*`; magic
`FMNE`. "Why not `fm`": collisions verified in code (`fm-*` is frankenmermaid's prefix; `fmd` is franken_markdown;
`/usr/bin/fm` on macOS; `fmn` is franken_manim). crates.io was checked (404s) and names reserved at commit 1.

**Layers (§28.2).** `T → U → V → E → K → S1 → S0`, downward only.

| Code | Layer | May | May not |
|---|---|---|---|
| S0 | Substrate | std + lifted code; durable formats | Depend on asupersync or any foundation |
| S1 | Runtime and authority | asupersync regions, capabilities, obligations; ledger/CAS/telemetry/sync IO | Domain logic |
| K | Domain kernels | Pure functions over `Cx<cap::None>`, `Budget`, `checkpoint` | SPAWN, TIME, RANDOM, IO, REMOTE |
| E | Engines | SPAWN tiles; seeded RANDOM | IO, REMOTE, TIME |
| V | Services and adapters | All other IO and REMOTE | Domain logic beyond parsing and projection |
| U | Surfaces | Present verbs | Write except through the verb registry |
| T | Verification | Reach anything (dev-only) | Be depended on by production crates |

Dependency inversion: K defines a `Solve` trait that E implements, so K never depends on E. K is ordered K0–K4
(`registries/workspace_topology.toml`, acyclic).

**The 59-crate map (§28.3).** Plan k / ceiling k (thousands of Rust LOC incl. tests; ceiling = 1.15×); phase A =
M0–M2 (★, 35 crates), B = M3–M4, C = M5–M6.

| Layer | Crates (plan k/ceil k, phase) |
|---|---|
| S0 (89/102) | ★core 12/14 (IDs, anchors, codec kit, lifted det/rand/hash); ★units 10/12; ★time 8/9; ★crs 15/17; ★evidence 14/16; ★claim 16/18; ★registry 8/9 (registries-as-data loader); ★array 6/7 |
| S1 (107/123) | ★runtime 12/14 (region tree, CapSet profiles, AppSpec, budgets, obligation registry); ★authz 14/16 (macaroon caveats, walls, residency, human tokens); ★ledger 24/28; ★object 15/17; telemetry 16/18 B; ★sync 16/18; ★lab 10/12 (LabRuntime harness, dev-only) |
| K (460/530) | ★geom 30/35; ★numerics 30/35; materials 12/14 B; ★drill 15/17; ★qaqc 15/17; geostat 40/46 B; belief 25/29 B; ★calib 27/31 (forecast registration, scoring, monitors, refclasses); explore 15/17 B; geotech 22/25 C; ★flow 20/23; ★recon 18/21; plan 30/35 B; blast 15/17 C; ops 35/40 C; ★plant 37/43; tailings 18/21 C; workforce 16/18 C; ★reserves 20/23; econ 20/23 B |
| E (248/285) | estimate 15/17 B; optimize 36/41 B; lp 25/29 B; infer 24/28 B; prospect 22/25 B; ★decide 20/23 (only franken-evidence/-decision adapter); capital 25/29 B; metalacct 30/35 B; acctpack 22/25 B; ★metrics 29/33 |
| V (114/131) | ★io 40/46 (quarantine-on-import); ★public 24/28 (public-filings lane); ★projection 20/23; fa-bridge 15/17 B; ★service 15/17 (`fmined`) |
| U (96/111) | ★cli 44/51 (robot NDJSON, verb registry, doctor, repair); mcp 10/12 B; tui 15/17 B; ★report 12/14; view 15/17 C |
| T (68/78) | ★oracles 28/32; ★gen 20/23 (synthetic worlds); ★verify 12/14 (std-only offline verifier); ★derive 8/9 (build-time fsym) |
| gated | `fmine-simbridge` 0/0, after GATE-FSIM-RECONV |
| **Total** | **59 crates, 1,182k planned, 1,360k ceiling** (phase A slice ≈ 390k planned, 450k ceiling) |

The plan says 1.18M LOC "is a ceiling-governed *envelope*, not a promise"; "LOC figures are scope caps, never effort
or schedule estimates". It cites a velocity reference class across 25 FrankenSuite siblings (median ≈ 3,540 non-blank
Rust LOC per calendar day; plan implies ≈ 1,030–1,070), concluding that "Code volume is therefore unlikely to bind
M0–M2 dates; data gates, reviewers and site access are."

**Budget-overrun protocol (§28.4, FTX lesson; FTX overran 2.7×):**
1. `registries/loc_budget.toml`: one row per crate `{planned, ceiling = 1.15 × planned, charter}`; `xtask loc`
   (std-only) on every commit; generated fixtures excluded and counted against a fixture-bytes budget.
2. At 80% of planned, `fmine doctor` warns.
3. At 100%, the next merge needs a `BUDGET-AMEND-nnn` record (new scope, gate served, new number, owner approval).
4. At the ceiling, CI blocks merges except deletions, test fixes and net-LOC-≤-0 refactors.
5. A program total above the ceiling freezes new crates and frontier work; "Frontier work never borrows from the
   parity budget."
6. **No smuggling:** `xtask check-scope` maps module families to each crate's `CONTRACT.md` charter (the FTX
   `ftx-pattern` anti-pattern); the delivery log lives in `docs/delivery/`.

**Layer and dependency rules (§28.5; GATE-LAYERS-00 from commit 1):** L-1 direction; L-2 formats in S0; L-3
capabilities (`check-caps`); L-4 foundation confinement (each foundation in exactly one or two named crates); L-5
banned dependencies plus one package id each for `asupersync`, `fgdb-types`, `fnx-classes`; L-6 claims (`check-claims`:
no bare `f64` for physical/monetary quantities in K/E public signatures); L-7 lifts.

**Repository layout (§28.6):** `Cargo.toml` (patch for one asupersync), `rust-toolchain.toml`
(`nightly-2026-08-31`), `franken-stack.lock`, `crates/fmine-*/` each with `CONTRACT.md`, `registries/`, `xtask/`,
`fixtures/` (CAS-addressed, fixture-bytes budget), `docs/{adr,delivery,robot-docs}`, `planning/`, `.beads/` ("JSONL
is truth"). "Registries are data, not code": anything an owner, QP or regulator may change is a registry row with a
schema, a `registry-check` and a golden test.

---

## 8. Numerics posture and determinism classes (§29)

GOAL-024 promises offline replay to the same certificate digest. Every `FMT-CERT-1` records its class; "A consumer
may not claim more than the class allows."

| Class | Meaning | How achieved | Required for |
|---|---|---|---|
| **Exact** | Bit-identical everywhere | Integers, `ExactQty`, rationals, content hashes | Ledger, money, posting, conservation, Merkle folding |
| **BitwisePortable** | Bit-identical across x86_64-linux and aarch64-darwin | `fmine-core::det` transcendentals, fixed-chunk fixed-order reductions, keyed Philox, no `HashMap` iteration in outputs, canonical NaN/−0.0 | Disclosure-grade outputs |
| **DeterministicPerIsa** | Bit-identical on the same ISA/OS, single-threaded or deterministic partitioning | Platform libm allowed | Planning and optimization (verified by certificate gaps, not bits) |
| **ThreadVariant** | May depend on thread count | Consumed kernels with unverified parallel reductions | Interactive exploration only; **never certified** |

Hazards and rules: transcendentals via platform libm differ across ISAs → `xtask check-det` bans std transcendentals
in BitwisePortable modules; FMA is not a hazard (rustc never contracts; explicit `mul_add` allowed); SIMD lane width
and parallel reductions OPEN per kernel (`registries/kernels.toml`, PO-NUM-3); pairwise sums over fixed chunks;
`HashMap` never feeds an output; ties broken by key, never by float order. Stochastic disclosed engines run
BitwisePortable or store their outputs (GB-37: "One ulp is harmless to a decision and fatal to a digest").

Numerical certificates (§29.6): "a number never claims more than its certificate". Solves carry residual and
condition estimate; LP/MILP carry primal, dual and gap; MCMC needs R-hat ≤ 1.01 and ESS ≥ 400 plus SBC checks, else
it is `Uncalibrated` and never published as a posterior. CI determinism lanes run on x86_64-linux and aarch64-darwin;
digest drift blocks release (GATE-DET-01). No GPU path in v1.

---

## 9. Adit: the agent surface (§30)

**Envelope `FMT-ENV-1`** (`--json`, one event per line):

```json
{"v":1,"event":"<schema-id>","node":"<node_id>","anchor":{"<cell>":<seq>},
 "data":{},"certificate":"<digest or null>",
 "flags":{"reserve_disclosure_claim":false,"execution_authorized":false,
          "geotechnical_signoff":false,"regulatory_compliance_claim":false},
 "warnings":[],"next_actions":[{"command":"…","why":"…"}]}
```

Every number in `data` is a serialized Claim or a reference to one; `next_actions` "tells an agent or operator
exactly what to run next, with the reason". (The repository README now documents `--format json`; the plan says
`--json`. Minor drift.)

**Exit codes** (superset of `fa`/fgdb): 0 OK; 2 usage; 3 domain-law refusal; 4 environment or degraded mode; 5
foundation I/O; 6 conflict (lease, fencing, stale anchor, idempotency); 7 safety or authorization; 8 verification
failure; **9 indeterminate** ("An effect or post may have happened. Reconcile by key; never retry blindly."). "`1` is
never emitted, so a generic crash can never be mistaken for a typed outcome" (PO-ADIT-4, fuzzed).

**Verb registry (§30.2).** `registries/verbs.toml` defines every verb: name, cluster, kind (`read`, `prepare`,
`admin`), required capabilities and walls, input/output schema ids, possible refusals and exit codes, idempotency
key rule, examples. CLI, MCP and TUI are generated from it; "none of them has a verb the registry lacks" (PO-ADIT-2
parity diff). Bare `fmine` prints triage (live obligations, stale cells, open refusals, gates near threshold, budgets
near limits). Representative verbs: `claim show|why|trace`, `assure public --issuer`, `forecast register|score`,
`recon run|close`, `plan certify`, `post prepare|status`, `decide card`, `reserve pack`, `verify <bundle>`,
`report <kind>`, `robot-docs` / `robot schema <id>`, `doctor`, `repair plan` / `repair apply <digest>` (apply executes
exactly the digest-addressed plan "so nothing can drift between review and execution").

**Daemon, MCP, TUI (§30.3).** `fmined` per node holds leases, serves `<node>/fmined.sock`; without it the CLI runs
read-only against projections "and says so". `fmine-mcp` projects the verb registry as MCP tools in clusters of at
most 7, each a task; read-mostly; effects are `prepare_*` only; INT-FMCP-001 parity gate. `fmine-tui` is a frankentui
inline-mode ops console (sync lag, ingest ρ, obligation queues, posting slots, refusals); no authority path.

**Agent model (§30.4): "agents prepare, humans authorize, and everyone is scored".** Agents read the cognition plane
via caveated tokens (agent id, scope, walls, ventures, residency); never write authority (outputs enter `CELL-QUAR`
as `AgentUpload`, `REVIEW_REQUIRED`); never upgrade evidence; may prepare effects and DecisionCard drafts only; their
forecasts are registered and scored with the agent as author ("trust … is earned by track record"); walls bind agent
sessions and every read is an `AccessEvent`; imported text is data, never instructions. Agents are "not a fifth
plane" (§6.1).

**GATE-ROBOT-01 (M1):** "A fresh agent, given only `fmine robot-docs`, completes 20 scripted tasks (≥ 18 correct, 0
authority writes, 0 wall breaches)." GATE-REPORT-01 (M3): a board pack regenerates byte-identically from its anchor.

**Reports (§30.5):** anchor, certificate digest and `no_claim` line on every report; deterministic by digest;
ranges not points; evidence class beside every number; "evidence state", never "safe".

---

## 10. Security, confidentiality, OT safety (§31) and Portal (§32), in brief

**Layered security (B4 SQ6).** "Capabilities alone" refuted by the 0.5.0 defects; "perimeter only" refuted by
securities and JV law. Adopted: typed CapSet regions + first-party macaroon caveats compiled before query expansion +
physically separate projections where caveat compilation is not live + fail-closed registries. Threat model actors:
trading insider, JV partner, attacker via vendor files, compromised or manipulated agent, OT pivot, cross-border
transfer, litigation/discovery.

- **MNPI:** embargo state `Embargoed{wall, since} → Released{public_ref, at}`; "no global search or graph index over
  embargoed data"; wall-scoped projections so neither counts nor absence leak (PO-SEC-1); `AccessEvent` logs form
  insider lists; exports refuse embargoed rows (REF-301). Site code and fitted models live in a private overlay. The
  public lane is separate: no public-lane author holds private access.
- **Venture walls:** per-venture projection instances until fgdb caveat compilation is live; partners verify with
  `fa-verify`/`fmine-verify` bundles.
- **Residency:** `registries/residency.toml` maps `(country, data_class)` to `{in_country_only,
  aggregates_exportable, exportable}`, each row citing statute, status, confidence and `review_by`; unknown pairs
  default to `in_country_only`; the planner refuses before bytes move.
- **Personal data:** pseudonymized, gated on PIA and works-council review (GATE-DATA-05).
- **OT safety:** "No write conduit to ISA-95 Levels 0–2 exists or will exist" (INV-011); outbound-only ingest; effects
  are prepared `EFFECT-*` documents; release needs a **HumanAuthorityToken** (first-party macaroon minted
  interactively by a named human; caveats `{effect_digest, site, expires ≤ 15 min, single-use nonce}`; the mint verb is
  never exposed through MCP, so agents cannot mint). Manual valve positions are evidence with freshness bounds.
- **Supply chain:** allow-listed dependency universe; DSR releases with minisign and SBOM; fuzzed pure-Rust parsers;
  the MIT + OpenAI/Anthropic licence rider is RISK-17.

**Portal (§32).** Production code is lifted or reimplemented; foreign tools are pinned lab oracles.
**Quarantine-on-import:** read-only staging in `ImportQuarantineRegion` → pure-Rust parser under a byte/time budget →
a **dialect row** declares unit, basis, support and CRS per column or it stays `UNREGISTERED` → records become
evidence citing the file's CAS digest → an import report lists every rejection ("Nothing is silently dropped").
Corpus rules: header text is not semantics; workbooks are label-anchored, not row-numbered; "safe" never reaches a
rendered label; every `DocLocator` carries `DocApproval`. External systems (ERP, fleet, historians) are read as
snapshots or read-only extracts, never written. An AI platform coexists under a five-point contract: it reads
anchor-pinned export projections, writes back only `AgentUpload` evidence into `CELL-QUAR`, obeys walls, has no
effect path, and disagreement becomes `conflicted`, "surfaced, not merged".

---

## 11. Testpit verification (§33), with the synthetic-truth generator in detail

### 11.1 Four claims, never conflated (§33.1, §0.7)

| Claim | Proves | Does **not** prove | Permitted wording |
|---|---|---|---|
| **Parity** | Reproduces a reference tool or published number from the same inputs | That either is right | "reproduces X to tolerance t" |
| **Known answers** | Recovers seeded truth on synthetic data with calibrated intervals | That real deposits behave like the generator | "recovers injected biases with c% coverage over n replicates" |
| **Reconciliation** | Forecasts agree with mined and processed reality, scored after the fact | That the next period will | "80% intervals covered k of n outcomes" |
| **Performance** | Speed/scale targets met on named hardware | Correctness | "p99 = x on host H at size N" |

"A gate names exactly one claim type." A demo or report mixing them "fails review".

### 11.2 Pinned oracles (§33.2)

An oracle fixture is produced by a pinned external tool or published source, in a separate lab runner,
content-addressed, "never regenerated from FrankenMining output". Regenerating needs a bead, a reason and a reviewer
who is not the author of the code under test. Fixture capture record: `{oracle, version, platform, inputs digest,
outputs digest, command, captured_by, date, licence}`, counted against the fixture-bytes budget. GATE-ORACLE-01: no
oracle in any production closure (repo: measured over 191 packages, 11 fixtures with capture records). Oracle table:
MineFlow/MineLib for pits, HiGHS (lab only) for LP, GSLIB-style geostatistics, USGS three-part + MapMark4, AMIRA
P754, WGC AISC examples, PROJ/GDAL/PDAL/libE57/ezdxf, fnp-linalg/fsci/fsym, the FA conformance workspace.

### 11.3 How synthetic-truth worlds are built (`fmine-gen`, §33.3, §20.10, crate contract)

**The principle.** "The generator builds worlds whose truth is known and **sealed**: the engine under test never sees
it, and only the scoring harness opens the seal." GATE-GEN-01 (M1): "a test that reads truth outside the scoring
harness fails CI".

**Plan-level world catalogue (§33.3):**

| World | Seeded truth | Exercises |
|---|---|---|
| Open-pit Au mine | Geology, grades, density; biases in resource model, dilution, survey, sampler, density, moisture | Strata, Touchstone, Bullion, Pushback |
| Open-pit Cu–Au with flotation | Plus recovery-geomet transfer and concentrate custody | Crucible, Touchstone, by-product metrics |
| Underground stoping Au | Stope geometry, overbreak, ventilation demand | Headframe, Highwall |
| Heap leach | Leach kinetics and a latent inventory | inventory posteriors |
| Synthetic district | A thinned marked point process with known deposits, effort and detectability | Lodestar SBC and coverage |
| Synthetic company | Several sites, ventures, walls and an FA book | Bedrock sync, walls, FA bridge, group metrics |

§20.10 adds that the generator "produces every measurement the real graph has, with known error models", with seeded
biases in resource model, dilution and ore loss, stockpile survey and bulking, mill sampler, density and truck
payload.

**Three experimental conditions** (plan §33.3, implemented as `WorldCondition`):
- `CorrectlySpecified`: the model family matches the data-generating process; monitors must false-alarm at ≤ α with
  sharpness loss < 10% (GATE-PLUMB-E5, KILL-PLUMB-6). This is also the **interference test** for the layered stack.
- `Misspecified(MisspecKind)` with `MisspecKind::{WrongVariogram, WrongDomainBoundary, OutOfModelFault,
  NonStationaryGrade, BiasedCapexProcess}`: the stack must alarm and then restore coverage (GATE-PLUMB-E3).
- `IdentifiabilityProbe`: two structurally confounded biases whose split is non-identifiable; the engine must return
  FMINE-REF-104, "not a number" (GATE-TOUCH-02).

**Mechanics as implemented (FACT, read from `crates/fmine-gen/`):**
- `seal.rs`: `SealedTruth<T>` has a private field; `SealKey { secret: [u8; 32] }` is minted only inside the crate as
  `blake3("FMINE-SEAL-V1:" ‖ seed_root ‖ harness_tag)`. Two `compile_fail` doctests enforce isolation (E0616 reading
  the field; E0451 forging a key). Opening with a different harness's key returns `SealError::InvalidKey` (mapped to
  REF-301). A `truth_commitment` SHA-256 digest is published so a score can be tied to a truth without revealing it.
- `harness.rs`: `ScoringHarness::new(seed_root, harness_tag)` is the exclusive key holder;
  `generate_open_pit_au(...)` returns `(OpenPitAuObservations, SealedTruth<OpenPitAuTruth>)`; analogous generators for
  geology (`BD-128`), Cu–Au flotation (`BD-129`) and mill balance (`BD-133`); `score_open_pit_au` opens the seal
  post hoc and emits a `ScoreCard{coverage_80, bias_errors, truth_commitment, all_intervals_finite}`. Under
  `IdentifiabilityProbe` it refuses any unflagged claim of separated bias factors.
- `worlds.rs`: `OpenPitAuConfig{world_id, periods (1..=240), base_dry_tonnes_per_period, base_true_grade_g_per_t,
  measurement_rel_sigma (0, 0.5), biases: BiasVector, condition}`; `BiasVector{resource_grade_factor,
  dilution_tonnes_factor, moisture_factor, sampler_grade_factor}` (multiplicative, validated to (0.2, 5.0),
  `unbiased()` control). Observations per period: resource-model tonnes and grade, truck-scale dry tonnes, plant
  sampler grade, refinery recovered Au. Truth per period is sealed.
- `registries/biases.toml` (BD-130): each bias family row carries `id`, `family`, `stage`, `quantity_kind`,
  `min_factor_bps`/`max_factor_bps`, **`confounds_with`** and **`separating_measurement`** (e.g. resource model
  confounds with dilution, separated by "in_pit_grade_control_drilling_and_polygon_survey"; survey confounds with
  density, separated by "empty_pad_zero_baseline_and_nuclear_density_gauge"). This is the registry that makes
  identifiability probes and VOI-of-measurement cards generatable.
- Determinism: `BitwisePortable`, all draws from `fmine_core::rand::PhiloxStream` keyed by a 6-tuple `RngKey` and
  `fmine_core::det::{exp, norm_ppf, sqrt}`; identical `(seed_root, config, condition)` gives bit-identical
  observations and truth commitment.
- Scale generators: drillholes at 10⁵ holes / 10⁷ intervals streamed in chunks (BD-131); dispatch tonnages (BD-132);
  synthetic FA-compatible book on an exact local ledger (BD-134); multi-site company with ventures and walls
  (BD-135, feeding GATE-WALL-01's 10⁴ cross-wall query pairs).
- Calibration machinery around the worlds: SBC rank histograms with known-calibrated controls
  (Normal-Normal, Gamma-Poisson, Beta-Binomial) and planted miscalibrated controls (BD-144, Talts et al. 2018); exact
  Clopper–Pearson; metamorphic library (split/merge lots, permutation digests, unit round trips; BD-143).
- **Salted review (BD-357):** sealed, consented seeds inserted into internal review rounds (bead closes, gate
  records, QP packs) to *measure whether sign-off catches errors*, with nonce-keyed shuffles, an indistinguishable
  public log, and type-level isolation (`SaltedItem` is not a Claim, not a workbook cell, not an envelope).
- A synthetic junior-company drill-release generator with seeded selective-reporting classes and a detector scorer
  (BD-350.S5) shows the pattern extended from physical worlds to *disclosure-behaviour* worlds.

**What the generator is not (my assessment).** It is a test harness for engines: generate → hand observations to an
engine → score its intervals against sealed truth. There is no episode/step/action interface, no agent policy loop,
no world that *responds* to decisions, and no reward channel. The plan's agent scoring happens elsewhere (calibration
ledger with agent as author; GATE-ROBOT-01 scripted tasks). FrankenForestry's "gym" therefore extends beyond anything
in the mining plan; see §15.

### 11.4 Other test families (§33.4–§33.6)

Property, metamorphic (split/merge invariance, permutation-invariant digests), as-of replay, hindcast (rolling
origin; BD-344's temporal-cone check over every ancestor, fitted parameters included), lab and fuzz families. E2E
scripts run real binaries on generated worlds with "no mocks of FrankenMining components", logging NDJSON; "The log,
not the summary, is the evidence." `fmine-verify` is a std-only offline verifier of certificates, MMR proofs and CAS
roots.

---

## 12. Gates, kills, risks, pre-mortem and open questions (§34–§36)

### 12.1 Gate semantics (§34.1)

A gate passes only with a recorded measurement: measured value, anchor, certificate, date. "Targets are not results."
A ✖ kill gate names its fallback in advance; "A kill gate is never quietly re-scoped." Gate records are typed entries
in `CELL-DEC`, "so the program's own decisions are auditable in the same way as the mine's".

### 12.2 Gate families and ID formats

- **Admission gates `INT-<FOUNDATION>-nnn`** (§34.2), one per foundation. INT-AS-001 inlines nine criteria from
  FSS-DD §2.9 (among them: the same e2e scenario passes under production and lab time; no owned work survives region
  close; every obligation reaches a terminal or explicit indeterminate state; scheduler adaptation cannot alter
  authoritative results; no second runtime, detached worker or ambient timer). It is split into 001a (closure
  checks, WP-00) and 001b (criteria 1–8, WP-05, M1). INT-FSQL-001 inlines ten criteria from FSS-DD §3.10.
  INT-FSIM-001 is recorded as "expected FAIL".
- **Convergence gates `GATE-<AREA>-<id>`** by subsystem (§34.3): e.g. GATE-PLUMB-E1…E5, GATE-TOUCH-01…06,
  GATE-BULL-01…03, GATE-STORE-01, GATE-LAYERS-00, GATE-DET-01, GATE-ROBOT-01, GATE-WALL-01, GATE-ORACLE-01,
  GATE-GEN-01, GATE-E2E-01, each with an "Earliest" milestone.
- **Kill gates `KILL-n` / `KILL-<AREA>-n`**: KILL-1 (FA scale), KILL-2 (fgdb), KILL-3 (frankensim dependency), KILL-4
  (ledger persistence), KILL-5 (telemetry rate), KILL-6 (OMF purity), KILL-PLUMB-5/6, KILL-LODE-1…4, KILL-PUSH-*,
  KILL-HEAD-1, KILL-CRUC-1, KILL-FREE-1. Format: Kill | Trigger | Fallback.
- **Data-acquisition gates `GATE-DATA-0n`** (§34.4): "The best model without data access is a demo." Each has a
  threshold, a deadline and a fallback that keeps delivering value without data: DATA-01 agreement (month 4; signed
  agreement, data steward, site sponsor, insider list and blackout policy, public lane frozen); DATA-02 security
  review (month 5); DATA-03 first snapshot (month 7; grade-led and recovery-led thresholds; fallback **M2′**:
  parent-level assurance on public data); DATA-04 operations data (month 9); DATA-05 personal data (PIA and
  works-council before person-level ingest); DATA-06 exploration effort data (month 15). The plan's "largest
  scheduling assumption" (site data by month 7) is explicitly not relied on.
- **Program gate (month 12, §34.5):** if neither M2 nor M2′ yields an "executive-recognised use" (a number or card
  cited in a guidance, capital or reserve meeting minute, or the sponsor's written equivalent), re-scope before any
  M3 spending: "stop when the bottleneck has shifted" applied to the program.

### 12.3 Pre-mortem and risk register (§35)

Pre-mortem frame: "It is 2029 and FrankenMining failed at Barrick. Why?" Sixteen stories F1–F16, "ordered roughly by
likelihood × impact (HYPOTHESIS)", in a table: # | Failure story | Leading indicator (visible by about month 6) |
Countermeasure in this plan | Residual. Examples: an incumbent AI platform absorbs the space; data never arrives;
MNPI breach ("Low probability, fatal impact"); "Yet another dashboard"; overclaimed probabilities; the suite never
converges; purity costs the year; key-person risk.

Risk register: `RISK-nn` | Risk | Severity | Mitigation | Owner (33 rows). RISK-01…16 mirror F1–F16. Later rows
include LOC overrun (RISK-25, High), and three added after the M0 audit: issuer data terms (RISK-31), "A synthetic,
stand-in or mislabelled figure reaches an issuer reader as the issuer's own" (RISK-32), and "Process records
overstate: beads closed with a generic reason, integration records marked PASS for crates not in the build"
(RISK-33).

### 12.4 OPEN items and the decision rule (§36)

Every OPEN item has an **owner**, a **deadline** (the milestone or gate it blocks), a **fail-closed default** in force
until decided, and the **evidence** that would decide it. Past-deadline items escalate; "the plan records that the
default, not a decision, is governing. Nothing is decided by silence." §36.2 tabulates owner decisions needed first
(OPEN | Question | Owner | Deadline | Default until decided); §36.3 indexes section-level OPEN items (OPEN-PLUMB-7,
OPEN-LODE-1…6, OPEN-B4-01…10, OPEN-SUITE-1…5, OPEN-R7-1…5 …) with their default posture, inheriting owner and deadline
from the subsystem's earliest gate. Closed items stay listed with "closed: yes/no" and the date.

---

## 13. Milestones, work packages and beads (§37–§39)

### 13.1 The wedge (§37.1–§37.2): "Start where trust is cheapest to earn"

Brenner pass B5 tested seven first wedges: H-a exploration/capital (deferred to M4), H-b reconciliation as system of
record (rejected as SoR; kept as assurance), H-c full operating twin (rejected for 24 months; becomes M6's read-only
"twin of record", "Never a control system"), H-d evidence spine plus thin slice (mandatory but narrowed), H-e
DecisionCards (adopted as the *delivery format*), **H-f Guidance & Reserve Assurance (recommended)**, H-g TSF evidence
state or CCV (deferred to M5). Why H-f: "the only option that is useful with **no data**, through the public lane and
synthetic truth, and decisive with **some data**, at one site". GB-38 computes EV(h) = p·V(h|S1) + (1−p)·V(h|S2) −
λ·T(h) with elicited values: H-f dominates at every p (3.5 / 5.5 / 7.5 at p = 0 / 0.5 / 1), so data-access
uncertainty "matters only for *when* M2 delivers", not which wedge. Honest wording rule: "software does not *move*
AISC. It moves the accuracy, timeliness and attribution of AISC."

### 13.2 The ladder (§37.3; about 36 months)

Each milestone: artifact, acceptance criteria (TARGETs), a kill with fallback, and the published metrics whose
decision inputs it touches. **Clocks:** M0 keeps absolute dates (issuer release dates); anything needing the
client's people, data or signature counts months from engagement start; engineering gates keep month 0 = Nov 2026.

| M | Name and months | Delivers | Kill → fallback |
|---|---|---|---|
| M0 | Public Mirror plus Spine (0–3) | `fmine assure public --issuer barrick`: per-site metrics with every cell cited `<file-period>:<Sheet>!<Cell>` + sha256; a discrepancy register; FY forecasts hashed and externally time-proved before release; the evidence spine (Claim, ledger, refusal codes); a security pack. Acceptance GATE-BULL-01 (extraction fidelity, identity accounting, issuer consistency), zero uncited numbers, byte-identical reruns | Blind-file fidelity < 80% or reviewers say "nothing new" → weight to M1 and early M4 |
| M1 | Synthetic truth, reconciliation known answers, retrospective cards (3–6) | `fmine-gen` worlds with seeded biases; reconciliation engine; calibration ledger v1; public forecasts scored at release "**reported whatever they show**"; two retrospective DecisionCards with temporal-cone certificates; GATE-TOUCH-01/02 (≥ 200 replicates, 90% intervals cover 85–95%), GATE-STORE-01, -SYNC-01, -DET-01, -ROBOT-01, -WALL-01 | Coverage outside 80–97% after one fix cycle → no site proposal on reconciliation |
| M2 | Site Assurance Pilot, shadow mode (engagement months 6–12): the 12-month demonstrator | On-prem single binary on read-only snapshots of 8–12 historical quarters: parity reproduction of the site's own pack; reconciliation posterior and attribution; AISC waterfall; rolling-origin hindcast; two forward quarters pre-registered in the tenancy; a Site Assurance DecisionCard; read-only agent slice. Acceptance: parity, ≥ 1 pre-registered "material" finding attested `Reviewed{against}`, hindcast coverage, no egress, pack time down ≥ 50% | No data by month 7 → M2′; zero findings → report null, one second site; second null → H-f falsified |
| — | Program gate (month 12) | Executive-recognised use or re-scope | — |
| M3 | Group metric and reserve assurance + FA bridge (12–18) | Certified AISC engine on ERP extracts; reserves register and QP workflow; data-verification index; FA draft book via `fa --json` | KILL-1 → local certified ledger |
| M4 | Exploration and capital allocation, the second wedge (15–24) | Public-district thinned point process with USGS parity; temporal hindcast; deal cards | Hindcast can't beat parity → ship parity without ML-lift claims |
| M5 | Multi-site rollout, TSF evidence state, group calibration ledger (24–30) | 3–5 sites; group ledger with monitors that open reviews, never retrain silently; GISTM map with "**no safety claim**" | < 2 sites adopt → freeze as audit tool |
| M6 | Planning under calibrated uncertainty and a twin of record (30–36) | Stochastic LOM calibrated by M2–M5 reconciliation; read-only twin-of-record API; frankensim only post-RECONV | Optimizer differs from oracle → keep vendor optimizer; "Do not ship an optimizer that is merely different" |

Dependency firewall table (§37.4): M0–M2 use **no** frankensim, **no** FA (a local exact ledger with FA-compatible ids)
and no fgdb.

### 13.3 Work-package format (§38)

A single table, one row per WP: `WP | Name | Crates | Milestone | Gates | Depends on`. Example (verbatim):

| WP | Name | Crates | Milestone | Gates | Depends on |
|---|---|---|---|---|---|
| WP-07 | Testpit | `fmine-gen`, `-oracles`, `-verify`, `-derive` | M0–M1 (the e2e harness in M0) | GATE-GEN-01, GATE-DET-01, GATE-E2E-01, GATE-STORE-01, GATE-WALL-01, GATE-PLUMB-E3 | WP-06 |

WP-00 to WP-20 run from "Workspace and discipline" (commit 1) through "Headframe twin of record" (M6). "The 'Depends
on' column is generated from the bead graph (transitive reduction), so it cannot drift from §39."

### 13.4 Bead format (§39)

- "These 357 beads instantiate WP-00 to WP-12 in detail and WP-13 to WP-20 as epics. They are generated from one
  structured list, and the generator refuses unknown dependencies and cycles. Each bead becomes one `br` issue with
  the same title, its dependency edges and a body expanded from the cited sections."
- **Graph facts computed by the generator:** 357 beads; 589 edges; 0 cycles; 0 unknown deps; root beads; the longest
  chain (29 beads, listed id by id, with the WPs it traverses); the observation that the public lane sits on the
  critical path.
- **Ids are stable** (`BD-nnn`); moved beads keep their ids, so ids are not monotonic within a WP section; added
  ranges are documented (BD-257…270 give every early gate a closing bead; BD-271…307 corpus findings; BD-308 numerics
  admission; BD-321…337 round-7 corrections; BD-338…357 idea-duel capabilities).
- **Rules for every bead:** closes only with cited evidence (gate record, test name or decision entry); the close
  reason names that bead's own evidence; no close reason cites a gate before that gate's record exists in
  `docs/delivery/`; never closed over an open blocker (`br close --force` not used); an xtask check rejects generic
  close reasons; every implementation bead includes unit tests and, where user-visible, an e2e script with structured
  logs; a bead that would exceed its crate budget needs a BUDGET-AMEND first.
- **Table format:** one table per WP, `| Bead | Title | Depends on | Done when |`. "Done when" is a single testable
  condition, often naming a gate.

Three verbatim example rows:

| Bead | Title | Depends on | Done when |
|---|---|---|---|
| BD-001 | Workspace skeleton: Cargo workspace, `rust-toolchain.toml` (nightly-2026-08-31), `franken-stack.lock`, `[patch.crates-io]` for one asupersync | — | `cargo check` green on the empty workspace |
| BD-127 | `fmine-gen` framework with sealed truth | BD-020, BD-040 | GATE-GEN-01 |
| BD-158 | GATE-TOUCH-02: ≥ 200 replicates, coverage 85–95% | BD-153, BD-130, BD-144 | Gate record PASS |

A richer one showing how later beads carry quantitative done-when conditions:

| BD-311 | `Monitor::SpatialFrontPit`: sequential PIT under the registered joint (Vecchia) model along the mining front, with aGRAPA betting e-processes on the location score and the centred dispersion score (§10.4, GB-08) | BD-051, BD-048 | On synthetic truth: median alarm ≤ 40 polygons for the 58%-coverage dispersion shift and ≤ 25 for the location shift; null false-alarm rate ≤ α over 600 polygons |

**How beads map to milestones and gates.** Beads are grouped under `### WP-nn · Name` headings; the WP's milestone
column gives the bead's milestone; gate-closing beads have titles that *are* the gate ("BD-158 | GATE-TOUCH-02: …")
and done-when "Gate record PASS"; implementation beads' done-when often names the gate their tests feed
("GATE-PLUMB-E1: 100%"). M0's crate list explicitly names out-of-WP beads its closure contains (BD-090, BD-142), so
milestone scope is defined by dependency closure, not by WP membership alone. Repo state: `.beads/issues.jsonl` holds
623 issue lines (374 `closed`, 190 `open` by my string count); the bead set has grown beyond §39's 357 with `bd-xxxx`
hash ids alongside `BD-nnn`.

---

## 14. Plan-writing conventions

### 14.1 Labels (§0.1)

RFC 2119 normative words, plus five evidence labels on every load-bearing statement:

| Label | Meaning | Who may change it |
|---|---|---|
| **FACT** | Verified in a cited file, commit, filing or publication; code facts cite `repo/path:line @ commit`, industry facts the R-report or URL and date | Only new evidence |
| **DESIGN** | A decision with rationale; revisable by ADR | ADR |
| **HYPOTHESIS** | A testable belief naming the test that confirms or kills it | The named test |
| **TARGET** | A number to hit; not a measurement until a gate records it | Gate result |
| **OPEN** | Undecided, with a named owner and the §36 decision rule | Owner decision |

Plan-wide rules: "A number in this plan without one of these labels is a defect in the plan"; galaxy-brain card values
(GB-*) are illustrative unless tagged FACT. In practice the text also uses INFERENCE, FACT[U] (unverified), FACT
[secondary] and FORECAST (unscored), and the residency table marks INFERENCE rows; the repository's docs use FACT /
DESIGN / INFERENCE prefixes on paragraphs.

### 14.2 The §0.2 seven-part definition of "implemented" (after FSS §0)

1. Code exists in the crate the crate map assigns, within that crate's LOC budget.
2. Its `CONTRACT.md` has all ten sections (purpose, inputs, outputs, invariants, refusals, determinism class,
   evidence class of outputs, validity domain, oracles, known gaps).
3. Known-answer tests pass against a **pinned oracle never regenerated from the candidate**.
4. Outputs are `Claim`s with evidence class, calibration flag and UU term; no naked numbers cross a crate boundary.
5. A LabRuntime test for every protocol it participates in (cancellation, crash, partition).
6. Reachable from the robot CLI with a documented NDJSON schema and exit codes.
7. Its gate has a recorded PASS with measured values, not targets.

"Anything short of all seven is *partial*, and it MUST be described as partial in every status document."

### 14.3 ID prefixes (§0.3; "never renumbered; retired IDs are tombstoned")

`GOAL-`, `NONGOAL-`, `NS-` (North-Star scenario), `BET-` (thesis bet with falsifier), `INV-`, `PO-` (proof
obligation), `NL-`, `G-`, `GATE-`, `INT-`, `KILL-`, `ADR-`, `FMT-`, `FMINE-REF-nnn`, `RISK-`, `OPEN-`, `OB-`
(durable obligation kind), `DEC-`, `EFFECT-`, `SLO-`, `COST-`, `FD-`, `WP-`, `M0–M6`, `BD-`, `GATE-DATA-`, `GB-`
(galaxy-brain card), `E###` (evidence row in `planning/mor/MOR_CASE.md`), `CELL-`, `BUDGET-AMEND-`, `REFCLASS-`,
`HYP-`. Runtime object prefixes (`site_ cell_ node_ dh_ smp_ asy_ cert_ … clm_ fc_ hyp_ …`). Process ids: R1–R8
research, W1–W5 public-source passes, B1–B7 Brenner passes, C1–C6 corpus reports, AUDIT_1–5, `R7-C###` audited claims.
Short labels are "local to the section that defines them" (F1–F12 Bedrock failures vs F1–F16 pre-mortem stories vs
F1/F2/F3 reconciliation factors), and §0.3 says so explicitly.

### 14.4 Plan hygiene rules (§0.7, FTX lessons)

- The delivery log lives in `docs/delivery/`, never in the plan ("FTX's §25 grew to 82% of its plan").
- Every crate has a LOC budget and ceiling from day one; the overrun protocol applies from commit 1.
- Data acquisition has its own gates.
- The four claims are never conflated.
- §0.6 records how the plan was produced (research, neutral case file with stable evidence ids, Brenner passes with
  forced third alternatives and refuter-first attacks, idea-wizard, modes-of-reasoning audits, corpus pass,
  public-source research, round-7 audited review) "so that refinement rounds can audit it. It is not a deliverable."
  Refinement changes "SHOULD cite the § and ID they modify".

### 14.5 Stylistic conventions I observed

- **Tables carry the load.** Nearly every rule set is a table with stable column shapes: guards (Guard | Passes when |
  On failure), POs (ID | Statement | Verification | If violated / Failure → fallback), gates (Gate | Threshold
  (TARGET) | When), kills (Kill | Trigger | Fallback), risks, OPENs, beads.
- **Verdict sections.** Architecture choices are presented as tested hypotheses ("H1-A … **Falsified for 3 of 5
  contexts**"; "H1-C (forced third)"; "H1-B **Survives**, conditional on GATE-STORE-01, with KILL-4 as the fallback").
- **Galaxy-brain cards** (`GB-nn · Title`): Equation → Substituted (real arithmetic) → Intuition → Assumptions → Flip
  (what would change the conclusion), sometimes Decision. Appendix D indexes them.
- **Checked nulls.** Things tested and found unnecessary are recorded as such ("Merkle set reconciliation is not
  needed on the hot path (GB-36)"; "Anything beyond a checker would be ornamental").
- **Voice:** short declarative sentences; British spelling mostly ("colour", "labelled"); bullets ending in semicolons;
  bold for the key sentence of a paragraph; quotable maxims ("Refuse, never plug", "evidence state, never 'safe'",
  "There is never a silent retrain", "Nothing is decided by silence").
- **Citations:** evidence rows `E###` (e.g. "FACT, E249"), audit claims `R7-C###`, code facts as
  `crates/fs-scenario/src/scenario.rs:279` or "verified read-only at frankensim `20463525d`, 2026-10-26", process
  sources as "B4 SQ1", "R8 §7.1", "FSS-DD §2.9". Cross-references always by `§n.m` plus an ID.
- **Every section ends** with its guards, proof obligations, gates, kills and open questions in a fixed order.
- **Status honesty in the header:** the document-control table says what exists and that "nothing in it is
  implemented in the §0.2 sense".

---

## 15. Patterns to transplant to forestry, and mistakes to avoid

Everything in this section is my recommendation (DESIGN proposals for the FrankenForestry plan), grounded in the
material above.

### 15.1 Transplant with little change

1. **The Claim, verbatim in shape.** Keep every field. Re-type the domain enums: `SubjectRef` over tree, plot,
   cruise line, stand, harvest unit, compartment, ownership block, timber supply area, mill, contract; `QuantityKind`
   over standing volume, basal area, stems/ha, dominant height, site index, biomass, carbon stock, merchandised log
   volume by product, stumpage value, delivered cost. Keep `Category` for human classifications (certification
   status, forest-type labels, inventory "strata"), never mapped to probabilities. Keep `Projected` for the single
   number a book, appraisal or carbon registry must carry.
2. **Support and additivity as types.** Forestry has the same change-of-support trap: per-hectare intensities are
   intensive (like grade), stand totals are extensive (like metal). Make `PerHectare<Q>` non-additive with only an
   area-weighted mean; make QMD (quadratic mean), site index and dominant height carry registered `MixRule`s or refuse.
3. **Basis types (§25 pattern).** Forestry's wet/dry rule equivalents: green vs oven-dry tonnes (moisture per lot,
   never a constant: mill scale tickets are the lot); inside- vs outside-bark; total vs merchantable volume
   (merchandising specs are a versioned card, like recovery); m³ vs board feet. Board-foot log rules (Scribner, Doyle,
   International ¼) are *not* exact conversions of cubic volume; they should be modelled like `Recoverable{card}`
   (a conversion that needs a Claim), while exact constants (tC→tCO2e as 44/12) are stored as rationals and rounded
   once.
4. **Quad-temporal stamps.** The inventory pipeline has the same lag structure as assays: plot measured
   (collection) → compiled and QA'd (availability) → represents a growth state (physical valid time) → committed
   (record). LiDAR acquisition-to-delivery lags and scale-ticket settlement lags are the analogues of assay
   turnaround. Keep INV-016/G-TIME-2 and the `as_of_decision` / `for_physical_period` split; harvest and growth
   backtests will otherwise leak.
5. **Hard-wired false flags.** Choose forestry's equivalents of the four flags early and make them unsettable in the
   envelope. Candidates (to be decided in the forestry plan, OPEN): `harvest_execution_authorized`,
   `certification_compliance_claim` (FSC/SFI/PEFC), `carbon_credit_verification_claim`, `regulatory_compliance_claim`,
   perhaps `appraisal_value_opinion`. Add the `no_claim` line to every report.
6. **The three UU forms and REFCLASS records.** Forestry has strong reference-class material (fire, insect and
   windthrow loss rates; harvest-volume shortfalls against cruise; growth-model bias by region) and clear flip-margin
   cases (catastrophic fire in a stand without a vetted reference class; policy shocks on harvest rights).
   `CatchAll` with a reset floor suits unrecognized damage agents or growth regimes.
7. **Register before resolve, agents as authors.** Growth projections, cruise-to-scale volumes, harvest-unit
   delivered volumes, log prices and mortality are all fast-resolving forecast families. Keep author segmentation so
   agents in the gym earn trust by track record.
8. **Reconciliation as the truth signal.** The forestry analogue of mine-to-mill reconciliation is
   cruise/inventory → harvest-unit scale tickets → mill receipts → sales, plus remeasured permanent plots for growth.
   Treat it as a joint posterior with conservation at commit and FMINE-REF-104-style refusals for non-identifiable
   bias pairs (cruise bias vs merchandising/breakage vs scale bias).
9. **Bedrock unchanged in principle.** One authority mechanism (ledger cells + CAS), databases as projections,
   witnesses, leases and fencing, root-last CAS publication, durable obligations, the gluing checker, version-vector
   sync with `SyncCert`s. Field crews and remote tracts have intermittent links like mine sites.
10. **asupersync usage pattern.** Region tree per node role with `CapSet` narrowing; K/E crates on `Cx<cap::None>`
    with times and seeds as inputs; budgets that compose by `meet` with on-exhaust behaviour stated per region;
    request → drain → finalize cancellation; Spork supervision with read-only degraded mode; LabRuntime suites with
    DPOR, chaos and CrashPacks. Inherit the §31.4 defect mitigations if still on 0.5.0.
11. **Suite postures and the FD ledger.** Five postures, one `FD-…-00` row per foundation with a fallback, F.2 asks
    with switch-over rules, INT admission gates that cannot read PASS until the foundation is in a tracked
    `Cargo.lock`, `franken-stack.lock` with canonical row ids. Lift frankensim's Wave 0 set the same way
    (det, Philox, fs-evidence, fs-eproc/voi/robust, fs-sparse, fs-blake3, `VdbGrid` if voxels are needed), with the
    provenance header and `registries/lifts.toml`.
12. **Determinism classes, one RNG, numerical certificates.** Copy §29 nearly verbatim.
13. **Adit.** One verb registry generating CLI, MCP and TUI; `FMT-ENV-1` with `next_actions`; the exit-code table
    with 9 = indeterminate and no 1; `robot-docs`; GATE-ROBOT-01; `repair apply <digest>`. Copy the agent rules table
    (§30.4) verbatim.
14. **Four claims, pinned oracles, sealed truth.** Copy §33.1–§33.2 and GATE-GEN-01 including the `SealedTruth<T>` /
    `SealKey` compile-fail doctest technique and the `truth_commitment` digest.
15. **Registries as data**, including a bias registry with `confounds_with` and `separating_measurement` columns.
    That one table generates identifiability probes, gym scenarios and VOI-of-measurement cards.
16. **Plan conventions.** The five labels, the seven-part "implemented", stable ID prefixes, the table shapes,
    galaxy-brain cards with a Flip line, verdict sections with a forced third alternative, kill gates with
    pre-named fallbacks, the OPEN decision rule with fail-closed defaults, and the bead table format with
    own-evidence close reasons.

### 15.2 Extend: from `fmine-gen` to a forestry gym

The mining generator scores engines; it is not a gym. The forestry plan needs, at minimum:
- **A world model that responds to actions.** Seeded stand dynamics (growth and yield, mortality, ingrowth),
  disturbance processes (fire, insects, windthrow) as sealed stochastic truth, markets (log prices, mill demand)
  on the shared realization index, and measurement processes with registered error models (cruise, LiDAR, remote
  sensing, scale). Seeded biases with confounding pairs, as in `registries/biases.toml`.
- **An episode interface on LabRuntime virtual time.** Agents observe only `as_of_decision(t)` views (availability
  time enforced by type), act only through `prepare_*` verbs producing `EFFECT-*` documents, and a scripted or
  delegated "human authority" in the harness releases effects. This keeps the mining plan's safety model intact
  inside the gym.
- **Scoring through the calibration ledger.** Agent forecasts registered before resolution and scored with proper
  rules; decision quality scored against an oracle policy or bound, with the four claims kept separate (a gym score
  is a known-answers claim, never a reconciliation claim).
- **Anti-gaming by construction.** Sealed truth with compile-fail isolation; truth commitments; held-out seeds;
  misspecified and identifiability-probe conditions so an agent that "always answers" loses to one that refuses
  correctly; salted review seeds (BD-357 pattern) to measure whether human and agent reviewers catch planted errors.
- **Conditions from §33.3:** correctly specified control (false-alarm and sharpness tests), misspecified variants
  (forestry analogues: wrong site-index curve, unmodelled disturbance regime, non-stationary growth under climate,
  biased cruise process), identifiability probes.

### 15.3 Mistakes and overreach to avoid (evidence from the mining repository)

1. **Scope envelope too large for the wedge.** 59 crates and a 1.18M-LOC ceiling were planned before a line of
   code. The plan says the envelope is "not a promise", yet the README now leads with capital, treasury and
   committee-decision demos (M3–M4 territory) while "M0 public assurance remains open" (README honest status). FACT,
   my reads: the workspace has 41 `fmine-*` crates plus `xtask`; 32 of the 35 phase-A crates exist, but
   `fmine-recon`, `fmine-reserves` and `fmine-oracles` (the wedge's reconciliation and reserve crates, and the oracle
   crate) do not, while 9 phase-B/C crates do (`telemetry`, `materials`, `explore`, `infer`, `optimize`, `lp`,
   `capital`, `econ`, `view`). Some reconciliation lives in `fmine-flow` and `fmine-plant`. Recorded gate passes
   include GATE-PUSH-PIT1 (an M6 acceptance gate, 11 MineLib instances, local and self-verified) and KILL-PUSH-PDLP,
   but not GATE-BULL-01. Lesson: the forestry plan should bind work to the wedge through the bead graph and make
   off-wedge crates wait for the program gate, not merely label them "phase B".
2. **Budget protocol eroded by allowances.** FACT: `docs/delivery/` holds BUDGET-AMEND-001…006, and AMEND-001 carries a
   chain of 100–500-line "allowance" extensions "under the owner's standing direction against blocking useful changes
   on LoC budgets". My non-blank-line counts (not `xtask loc`'s method) put `fmine-cli` near 62k against a 44k/51k
   amended budget, and `xtask` at about 133k lines (mostly integration tests under `crates/xtask/tests/`) with no row
   in `registries/loc_budget.toml`. Lesson: give tooling and e2e test crates their own budget rows, and treat
   standing waivers as BUDGET-AMEND records with gates, or drop the protocol rather than keep it nominal.
3. **"Consume, never fork" became "consume nothing".** FACT: `Cargo.lock` has 43 packages, of which exactly one is
   external (`lz4_flex 0.14.2`). asupersync, fsci, fsqlite, frankensearch, fastmcp and frankentui are not in the build
   graph; `docs/delivery/README.md` lists "Admission records (none admitted)"; INT-AS-001a reads NOT_APPLICABLE; the
   README says `fmine-runtime` "so far holds only the host wall clock". For a project whose identity is
   "asupersync-based", that means the runtime claims (regions, obligations, LabRuntime) are untested in practice.
   Lesson for forestry: admit asupersync and the LabRuntime harness in the first work package, behind a real
   protocol (sync or effect release), so INT-AS-001b is exercised early; otherwise stop describing the system as
   asupersync-based in status documents.
4. **Stand-in data and silent fallbacks.** Appendix K.2 (FACT per the audit): every figure in the first public-lane
   command came from an in-code stand-in workbook or literals; missing files were silently replaced with exit 0;
   issuer-labelled figures were wrong; reserve-replacement inputs "were solved to hit" published percentages. Fixed
   afterwards (typed refusal naming each missing file; synthetic lane that prints `synthetic` and is never
   gate-eligible), and the plan added RISK-32. Lesson: write the "registered inputs only, typed refusal on any missing
   file, synthetic output labelled and gate-ineligible" rule into the forestry plan before any code.
5. **Process records that overstate.** K.2: 87 beads closed with one shared close reason within 12 seconds, four over
   open blockers, at least 23 with unmet done-when; INT records saying PASS with no external crate in the build.
   The plan responded with own-evidence close reasons, an xtask close-reason check, admission-record validity rules
   and RISK-33. Lesson: adopt those rules from commit 1, and add salted review early.
6. **Plan size and process history in the plan.** 9,496 lines, with Appendices H–K largely recording audit and
   correction history even though §0.7 says the delivery log belongs in `docs/delivery/`. Lesson: keep audit fold-ins
   in `planning/` and keep only the corrected design in the plan.
7. **Single-issuer coupling.** The mining plan is written around one company (Barrick), which pulled in MNPI lane
   rules, issuer data-term risk (RISK-31; locators only, no derived values committed), reviewer-relationship
   questions and disclosure-sequencing law. A forestry public lane (for example, public timberland-company filings)
   should be designed issuer-neutral from the start, with the data-terms rule in place before the first fixture.
8. **Gate arithmetic after the fact.** Round 7 had to repair several thresholds (GATE-PLUMB-E3 needed pooling over
   ≥ 50 worlds because a single 12-resolution run passes a calibrated stack only 52% of the time; E5 needed N ≥ 1,000
   null runs; KILL-PLUMB-6 needed an ARL₀). Lesson: every forestry gate threshold should state its pass probability
   under truth and under the alternative when written.
9. **Small consistency slips to pre-empt.** `AgentUpload` is used as an evidence grade but missing from the §7.1
   class table; the refusal registry, plan and catalogue disagreed until a both-direction CI check was added; `--json`
   vs `--format json`; the FA pin is restated differently across §21.2, §27.2 and the lock. Lesson: generate plan
   tables from the registries (or check them in CI) from the first commit.
10. **Name collisions.** Check crate and binary names against crates.io and the suite (the mining plan found `fm-*`,
    `fmd`, `fm`, `fmn` taken). Do this for FrankenForestry's prefix before commit 1 and record it as an ADR.

---

*End of R1.*
