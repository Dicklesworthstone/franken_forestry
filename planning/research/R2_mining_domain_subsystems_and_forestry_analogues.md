# R2: FrankenMining domain subsystems (§11–§24) and their forestry analogues

Research survey R2 for FrankenForestry · compiled 2026-11-27

**Sources read**
- `~/projects/franken_mining/COMPREHENSIVE_PLAN_FOR_THE_DESIGN_OF_FRANKENMINING.md`:
  - §0 and §5 (North-Star scenarios);
  - Part III, §11–§24;
  - Appendices B, C, D, E, I and K, plus a skim of H and J.
- `~/projects/franken_mining/planning/brenner/`:
  - B3 and B7 in full;
  - the first 150 lines of B1, B5 and B6.
- `~/projects/franken_mining/planning/duel/DUELING_WIZARDS_REPORT.md`, plus the five-at-a-glance table in `WIZARD_IDEAS_CC.md`.

**Conventions**
- Code font and quotation marks mark text copied from FrankenMining.
- The "Forestry analogue" paragraphs, the forestry columns and the Top 25 list are DESIGN proposals for FrankenForestry. They are not claims about FrankenMining.
- Where the mining plan has no item for a slot, this digest says so and leaves the slot empty. For example, Corebox and Highwall have no dedicated North-Star scenario.

## 0. Vocabulary the subsystems assume

Every subsystem leans on the epistemic core (Plumb, §8–§10) and the substrate (Bedrock).

**Claims and evidence**
- **Claim.** "No naked numbers. A number crossing any boundary is a `Claim`: value or distribution, support, evidence class, calibration flag, one admissible unknown-unknown term, validity and provenance."
- **Evidence classes.** `Measured`, `Derived`, `ModelledCalibrated`, `ModelledUncalibrated`, `Elicited`, `Transferred{aoa}`, `Assumed`, `Assertion`. Attestation changes who stands behind a number, never its evidence class.
- **Colour.** An output takes the colour of its weakest material input (`weakest_color`). No-laundering rules NL-1…NL-8 block upgrades downstream.
- **Unknown unknowns.** Every claim carries a KK/KU/UU split. The UU term is always shown as a flip margin, never as zero.

**Refusals and the four false flags**
- **Typed refusals.** Each refusal is a `{code, what, fix}` record with a stable code, such as FMINE-REF-101 (no plug), 102 (support mismatch), 104 (non-identifiable), 203 (out of validity), 301/302 (MNPI or venture wall) and 404 (stale instrument).
- **INV-002.** Four flags are hard-wired false in every envelope and have no setter: `reserve_disclosure_claim`, `execution_authorized`, `geotechnical_signoff` and `regulatory_compliance_claim`. "FrankenMining never classifies, signs, certifies safety, or actuates."

**Human acts and obligations**
- **Human acts are typed records:** `AttestedInterpretation`, `CompetentPersonAct`, `DisclosureAct`, `Reviewed{against}` and `HumanAuthorityToken`.
- **Durable obligations** (`OB-TARP`, `OB-COMMIT`, `OB-LAB`…) and **prepared effects** (`EFFECT-*`), which are "never actuated".
- **Register before resolve.** Every resolvable forecast is frozen and hashed before its outcome exists, then scored with a proper scoring rule (§10).

**Identifiers and labels (§0.3)**
- Stable prefixes are never renumbered: `NS- INV- PO- G- GATE- KILL- OB- EFFECT- BD- GB- REFCLASS- OPEN-`.
- Claim labels: FACT, FACT[U] (unverified), INFERENCE, DESIGN, HYPOTHESIS, TARGET and OPEN.

Each subsystem section runs doctrine → Brenner verdict → typed records → mathematics → guards (`G-`), proof obligations (`PO-`), gates (`GATE-`) and kill gates (`KILL-`) → galaxy-brain cards (`GB-`).

## 1. Subsystem digests

### 1.1 §11 Lodestar: exploration and Bayesian prospectivity

**(a) Skeleton.**
- 11.1 Decisions served, and the base rates that bound every output
- 11.2 Verdicts on method (B2)
- 11.3 Data model (`fmine-explore`)
- 11.4 The generative model
- 11.5 Decision outputs and their compiled artifacts
- 11.6 Discriminating experiment and hindcast protocol
- 11.7 The dual-basis posterior (MNPI)
- 11.8 Assumptions ledger
- 11.9 Galaxy-brain cards
- 11.10 Proof obligations, gates and kill gates

*Base rates.* About $218M of spend per discovery; 0.69 of value per exploration dollar; 2–3 Tier-1 discoveries a year; 15.7–17.9 years from discovery to production. The plan's rule: "A model that implies a materially better hit rate than these base rates over a broad area is presumptively miscalibrated."

*B2 verdicts.*
- Pixel ML: refuted as the object of record; kept as a cross-fitted covariate.
- Hierarchical marked thinned Cox process: the object of record, conditional on GATE-LODE-P4.
- Mineral-systems model: kept only as the noisy-AND factorization.
- POMDP: prospect scale only.
- MapMark4: the null, parity oracle and fallback.

**(b) Objects.**
- `DepositRecord{id: DepositId, geom, deposit_type: TypeProbs, marks: MarkRecord, discovery: Option<DiscoveryEvent{year, method, company, doc}>, aggregation_rule, provenance: ProvenanceDag}`. Marks are censored where sub-economic.
- `EffortRecord{id: EffortId, method, geom, valid: TimeInterval, spec: MethodSpec, source: DocRef, coverage: High|Medium|Low|Unknown}`.
- `CovariateField{ingredient: Source|Energy|Pathway|Trap|Preservation|Cover, realizations: RealizationSetId, ...}`. It is "never a single deterministic raster".
- Absence classes:
  - **A0:** not looked;
  - **A1:** looked, insensitive;
  - **A2:** looked, sensitive, nothing found;
  - **A3:** found, sub-economic;
  - **A4:** effort suspected but unrecorded (handled with Manski bounds).
- `IntensityPosterior{basis: Public|Full}`, `SearchMode::Cox | SearchMode::SingleTarget{anomaly}` and `SearchUpdate{mode, before, after, d_posterior, hypothesis_reweights, mass_moved_elsewhere}`.

**(c) Mathematics.**
- **Intensity.** log λ_k(s) = α_{k,τ} + Σ log p_{k,i}(s) + w_k(s). Here w is an SPDE–Matérn field with terrane partial pooling. Marks are spliced lognormal–GPD.
- **Detection thinning.** π = 1 − exp(−H), where H = Σ_j ∫ e_j q_j.
- **Likelihood.** ℓ = Σ log[λπf] − ∫∫ λπf. "The integral is where absence lives."
- **Discovery probability.** P(N≥1) = 1 − E_post[exp(−Λ)], with the expectation taken outside the exponential.
- **Value of information.** Preposterior nested Monte Carlo under common random numbers. The result is `Indeterminate` when it is unresolved at 2·SE.
- **Bayesian search update.** p′_i = p_i(1−d_i)/(1−Σ_j p_j d_j).
- **Portfolio selection.** CELF lazy greedy, with a (1−1/e) guarantee.
- **Design rule.** "Cover enters detection (q) and economics, never existence (λ)."

**(d) Guards.**
- Outside its domain the model returns `Interval{Manski}` or `Refused(NoClaimInDomain)`, never a point probability.
- PO-LODE-1: adding effort that finds nothing never increases λ_undisc.
- GATE-LODE-P4: ≥60% of area-weighted effort must be digitized at coverage ≥ Medium before any absolute probability leaves the lab.
- The hindcast freezes the model at T and scores (T, T+20]. "Fewer than about 15 in-tract post-T discoveries means the test cannot discriminate."
- MNPI rules:
  - the difference between the Public and Full bases is itself MNPI;
  - weights trained on MNPI are MNPI;
  - junior-equity decisions are barred from `basis = Full`.

**(e) North-star.**
- NS-08: Hindcast honesty.
- NS-09: Dry holes, honestly. "Probability fell from 0.20 to 0.06 … 0.09 under detection uncertainty … no probability was moved elsewhere."
- NS-07: Junior deal.
- GB-01's moral: "You only learn from looking where looking could have worked."

**(f) Most transferable idea.** Typed absence. A negative result enters only through a detection model, and unrecorded effort yields bounds, not a number.

**(g) Forestry analogue.** Three forestry problems share this shape.

1. *Forest-health detection.* Aerial detection surveys, ground plots and imagery for bark beetle, root disease or invasive species are `EffortRecord`s with a method-specific detection q. Mapped onto the absence classes:
   - an unsurveyed area is A0;
   - an off-season flight is A1;
   - a sensitive negative is A2;
   - a sub-threshold infestation is A3.

   The thinned likelihood and the two search modes carry over: `Cox` for a regional outbreak intensity, `SingleTarget` for a reported spot.
2. *Wood-basket supply.* Whether a parcel will actually offer stumpage is a thinning term on top of standing volume. Non-industrial private owners are the low-coverage tracts. "Willingness to sell enters supply, never existence" is the forestry version of the cover rule.
3. *Acquisition screening.* A base-rate rule should bound any model claiming better-than-historical outcomes.

Dual-basis MNPI maps directly onto timberland M&A walls.

*Material difference:* the target is alive. A pest population grows and spreads between surveys, so the intensity needs a temporal spread kernel, and an A2 negative decays with time. Mining's deposit is static.

### 1.2 §12 Corebox: drilling, sampling, QA/QC and assays

**(a) Skeleton.**
- 12.1 Records (`fmine-drill`, `fmine-qaqc`)
- 12.2 Processing laws
- 12.3 Sampling theory and measurement-error models
- 12.4 QA/QC as a sequential-evidence problem
- 12.5 Statistical sampling beyond drillholes
- 12.6 Guards, proof obligations and gates

Doctrine: "Corebox owns layer L0 … immutable, bitemporal observations with characterized error … It is also where MNPI is born."

**(b) Records.**
- `Survey`. "No survey" is a state. A magnetic survey stays `Suspect` until a gyro check.
- `Interval`. The logger is a human, a scanner or an ML model@version; ML logs are `ModelledUncalibrated`.
- `Sample`. Support is first-class.
- `AssayResult`. "Method = measurand"; censored values stay censored; `qaqc_regime` is None, Partial or Current; "Never merge methods silently".
- `QaqcInsertion`. Textbook rates are `PolicyDefault`, never compliance.
- `LabCertificate` or `LimsDirectNoCertificate`, imported as `ThirdPartySigned`.
- `GeotechLog`. Ordinal values are never averaged (INV-014).
- `TwinPair`. Pairs more than 5 m apart are `WeakTwin`.

**(c) Mathematics.**
- **Compositing.** Conserves Σ length×grade (PO-CORE-2).
- **Censoring.** Censored likelihoods (Tobit, Kaplan–Meier, ROS). Substituting DL/2 is refused (G-CENS).
- **Gy fundamental sampling error.** σ²_FSE = (1/M_S − 1/M_L)·c·f·g·ℓ·d³. The defaults K = 470, α = 1.5 are labelled `Assumed`.
- **Duplicate precision.** CV_AVR% = 100·√((2/N)·Σ(a−b)²/(a+b)²). `FieldDuplicateAbsent` makes the stage decomposition non-identifiable.
- **CRM rules.** Each rule names its SD basis and its test. It warns at k=2 and fails at k=3. "Bias magnitude with its interval is always reported beside pass/fail."
- **Monitors.**
  - A dispersion-collapse monitor opens an integrity InvestigationCase when results are too tight (a tampering signature).
  - An anytime-valid e-process runs per (CRM, lab, method).
  - A failure cascades down the provenance DAG and marks dependent results `Stale`.
- **Scope.** §12.5 extends these error models to payloads, weightometers and shipments.

**(d) Guards.**
- G-CORE-1 (G-TWIN): no twin correction enters a Public or disclosure basis without QP acceptance.
- G-CORE-2: an interval with no characterized error model is refused or labelled `ModelledUncalibrated`.
- PO-CORE-3: no method merge without a `MeasurandMapping`.
- PO-CORE-5: embargoed results never reach Public.
- GATE-CORE-01: 10⁵ holes / 2×10⁷ intervals rebuilt in ≤15 min.
- GATE-CORE-02: the e-process detects a 1 SD drift, and dispersion collapse is caught at 0.3 of the certified SD.

**(e) North-star.** None dedicated. Corebox feeds NS-05 and the §24.5 data-verification index.

**(f) Most transferable idea.** "Method = measurand". A measurement is defined by its procedure, and two procedures are never merged without an explicit mapping.

**(g) Forestry analogue.** Corebox becomes the cruise-and-scale layer.
- **Records:** plot centres, plot design (fixed-radius or BAF prism) held as support, tree tallies, height and defect subsamples, LiDAR and scale tickets.
- **Measurands.** "Method = measurand" is acute here. Board feet by Doyle, Scribner and International ¼-inch are different measurands. So are green tons, dry tons, cords and cubic metres. A `MeasurandMapping` must exist before any of them are summed, and it depends on log size.
- **Censoring.** Censoring occurs at merchantability limits.
- **QA/QC.**
  - Check cruises and hot-checks are the QA/QC insertions.
  - Cruiser bias is a hierarchical term per cruiser and stand type.
  - Dispersion collapse is the signature of fabricated tallies.
- **Weight error.** Scale-ticket weight carries moisture and tare error, the analogue of payload bias.
- **LiDAR.** LiDAR-derived heights are `ModelledUncalibrated` until they are checked against field heights.

*Material difference:* forest data goes stale biologically. A plot measured five seasons ago has a value that has moved, so staleness needs a growth-projection step, not only QA/QC invalidation.

### 1.3 §13 Strata: the Subsurface Belief Ledger

**(a) Skeleton.**
- 13.1 Verdict (B1)
- 13.2 Layers and authority
- 13.3 Type sketches
- 13.4 Change of support and the information effect
- 13.5 Scale: regenerate, don't store
- 13.6 Elements, deleterious elements, geometallurgy and geotechnics
- 13.7 Reconciliation and incremental update
- 13.8 Exploration-stage instantiation
- 13.9 frankensim mapping
- 13.10 Where material properties live
- 13.11 Certificates, guards and POs
- 13.12 Gates, failure modes, open questions

*B1 verdicts.*
- The kriged model is killed as authority. It survives as an `Estimator::DeclaredOk` projection with bit-for-bit parity.
- The ensemble is downgraded to "exchange currency".
- The generative belief object survives, with amendments: staged "cut" inference, a hypothesis set plus a catch-all, and procedure certificates.
- Event-sourced data plus recipes is merged in as the substrate. "Reproducibility is not validity."
- QP wireframes become `AttestedInterpretation`.

*Layers.*

| Layer | Contents | Rule |
|---|---|---|
| L0 | Evidence | Append-only and bitemporal |
| L1 | Signed interpretation | "Software never edits L1" |
| L2 | Property fields | Carry hyperparameter particles |
| L3 | Transfer cards | `CorrelationCard` with `ValidityDomain` |
| L4 | Projections | Not authority; each has a `ProjectionReceipt` |
| L5 | Twin geometry | Depletion epochs, design solids |

A QP snapshot is `(EvidenceCut, SpecHash, Vec<ProjectionReceiptHash>)` plus a `CompetentPersonAct`.

**(b) Types (verbatim).**
```rust
pub struct EvidenceCut { record_seq: u64, valid_time: TimeInterval, qaqc_policy: PolicyHash, exclusions: Vec<ExclusionActId> }
pub enum Additivity { Extensive, MassWeighted, VolumeWeighted, NonAdditive { blend: BlendRuleId }, Ordinal, Categorical }
pub enum Support { Point, Interval{len_m: f64}, Composite{len_m: f64}, Block{d: [f64;3]}, Smu{d: [f64;3]}, Panel(PanelId), Stope(StopeId), Bench(BenchId), Parcel(ParcelId) }
pub struct ProjectionReceipt { request: RequestHash, spec: SpecHash, code: CodeVersion, det: DetClass, merkle_root: [u8; 32], conservation: ConservationWitness, validation: ValidationStats, color: Color, staleness: Staleness, mnpi: MnpiLabel }
pub enum Staleness { Fresh, Stale { since: EventSeq, cause: StaleCause }, Superseded(RequestHash) }
```

Certificates:
- `TonnageGradeCertificate`
- `ConservationWitness`
- `RegenerationWitness`
- `ReconciliationWitness`
- `ClassificationSupportPack`: "Evidence **for** the CP act; never a class label".

**(c) Mathematics.**
- **Conditional bias (GB-11).** E[Z|Z*=z*] = m + b(z*−m). At slopes b = 0.8, 0.5 and 0.1, an estimate of 2.0 g/t implies an expected true grade of 1.8, 1.5 and 1.1. The slope must be "measured per domain against outcomes."
- **Change of support.**
  - Simulate at ≤ SMU/4.
  - Regularize in physical space: g_V = Σwρz/Σwρ.
  - Averaging in transformed space is refused (G-STRATA-11).
  - Density is a field.
- **Regenerate, don't store.**
  - Summaries are capped at ≤64 B per block.
  - Realizations are regenerated from `(SpecHash, r, tile key)`.
  - GB-10: storing costs 4 TB per version; regenerating takes 5.2 min.
  - The cache is never authoritative (G-STRATA-5).
- **Common random numbers (GB-12).** CRN cuts the SD of a difference from 14.1 to 3.2 koz, so about 20× fewer realizations are needed.
- **Updating (§13.7).**
  - Grade control is "an observation, not a peer model".
  - Residuals update the bias hyperpriors for each domain and period.
  - The model is refit when ESS < 0.3N.
  - A contradiction raises a surprise e-value, marks the volume `conflicted` and requires human re-interpretation.

**(d) Guards.**
- G-STRATA-1…11 include NonAdditiveAggregation, SupportMismatch, conservation error > 1e-9, hash mismatch → Corrupt, Extrapolated, surprise → conflicted and TransformSpaceAverage.
- PO-STRATA includes Krige's relation and "incremental ≡ from-scratch".
- Gates: G1 parity at 1e-6; G3 80% intervals cover 0.72–0.88; G5 an independent QP replays the model in ≤1 day.
- Fallbacks: `DeclaredOk` labelled `UncertaintyUncharacterized`, and "never a silent F-multiplier".

**(e) North-star.**
- NS-05: QP support.
- NS-11: Price-deck change.
- NS-12: Surprise monitor.

**(f) Most transferable idea.** Authority is evidence plus recipes. Every table or map is a receipted projection that an independent party can regenerate.

**(g) Forestry analogue: a Forest Inventory Belief Ledger.**
- **The layers:**
  - **L0:** plots, cruises, LiDAR, scale tickets and harvest records.
  - **L1:** stand boundaries and forest-type and site-class maps, signed by a forester.
  - **L2:** fields for stems, diameter distribution, height, site index and defect.
  - **L3:** growth-and-yield and taper equations as `CorrelationCard`s with validity domains (species, region, age, site, regime). Using a model variant outside its calibration data is G-STRATA-7 Extrapolated.
  - **L4:** stand and stock tables and merchandized volumes by sort, each with a receipt.
  - **L5:** harvest epochs, roads, landings and SMZ buffers.
- **`Support`** becomes tree, plot, stand, harvest unit, tract or wood basket.
- **`Additivity`** matters:
  - basal area and volume are extensive;
  - quadratic mean diameter, site index and grade mix are not;
  - merchandizing is a non-additive blend.
- **Conditional bias** shows up as stand estimates regressing toward the mean when they are checked against harvest scale.

*Material difference:* the belief is dynamic. Growth, mortality and disturbance change the state with no action taken. So:
- the growth model and its version belong inside the `BeliefSpec`;
- every projection carries a projection date;
- staleness gains a biological cause (for example a growth-horizon `StaleCause`);
- the ledger must represent ingrowth and regeneration, not only depletion.

### 1.4 §14 Highwall: geotechnics and ground control

**(a) Skeleton.**
- 14.1 Rock mass model
- 14.2 Open-pit slope design support
- 14.3 Underground ground control
- 14.4 Monitoring and TARPs
- 14.5 Hydrogeology, pore pressure and FoS sensitivity
- 14.6 Gates and kills (plus guards, POs, GB-39)

Doctrine:
- Highwall "computes, tracks evidence state, forecasts and scores. The geotechnical engineer and the EoR sign."
- A stale instrument is `not_observable`, never "stable" (FMINE-REF-404).
- A PoF is stated only with an admissible reference class.

**(b) Objects.**
- Hoek–Brown and Mohr–Coulomb strength cards, with `water_basis: dry_normalised | as_logged` so that "water [is] counted once". The Q card is `OutsideValidity` in open pits.
- "Model currency" is a field. The cited case is the Carlin GQ7CN failure on 11 Feb 2024, which rested on a 2008 geology model.
- Acceptance policy is data: `dac_basis ∈ {FoS, PoF, FoS+PoF}` with a nullable `pof_threshold`.
- TARP levels run Normal/L1/L2/L3. Each level has trigger predicates and required responses, held as OB-TARP obligations. The system never executes a response.

**(c) Mathematics.**
- **Stability methods.** Kinematic Monte Carlo, plus limit equilibrium (Bishop, Janbu, Spencer, Morgenstern–Price).
- **Probability of failure.** PoF = P(FoS < 1), stated only when the inputs are calibrated. Otherwise the output is a flip margin, such as "FoS 1.0 if r_u > 0.32".
- **Triggers** are three-valued: Triggered, NotTriggered or Indeterminate. "Indeterminate escalates like Triggered."
- **Failure-time forecasts.** Inverse-velocity forecasts exist only as registered, scored forecasts.
- **Pore-pressure sensitivity.**
  - J_u = ∂FoS/∂u_k, including the implicit m_α term. Without that term the result is 10–14% low.
  - Re-solve fully when the linearized |ΔFoS| > 0.02.
  - Rank piezometers by |J_u|·σ_u.
- **GB-39.** Mean FoS is 1.35. The PoF is:
  - 0.2% with strength uncertainty alone;
  - 5.6% once pore-pressure uncertainty is added;
  - 2.6% after two more piezometers are installed.

**(d) Guards.**
- G-HIGH-1: no pore-pressure provenance → refuse.
- G-HIGH-2: no reference class → no probability is stated.
- G-HIGH-3: card out of its validity box.
- G-HIGH-4: an uncalibrated time-of-failure forecast.
- G-HIGH-5: stale instrument → Indeterminate.
- PO-HIGH-6: PoF comes from realizations, not from a fitted distribution.
- GATE-HIGH-01: ±0.01 FoS on benchmarks.
- KILL-HIGH-1: if engineers reject probabilistic outputs, fall back to a deterministic FoS with flip margins.

**(e) North-star.** None dedicated. GB-39 serves as the acceptance narrative.

**(f) Most transferable idea.** The three-valued trigger. Missing evidence is `Indeterminate`, and Indeterminate escalates.

**(g) Forestry analogue.** Highwall becomes the physical-risk layer: wildfire, windthrow, drought, pests and steep-slope failure.
- **Slope stability.** Screening for roads and units on steep ground reuses FoS and pore-pressure sensitivity. Root-strength loss after harvest acts as a time-varying strength term.
- **TARPs.** They map to fire-danger and wind-event response plans. Triggers are fire-weather and drought indices, wind forecasts and trap counts. Required responses (shutdowns, crew moves) are obligations the system never executes.
- **Silent instruments.** A weather station or trap network that has not reported is `Indeterminate`, never "low danger".
- **Model currency** maps to the age of the fuels or stand map behind an estimate.

*Material difference:* forestry hazard is correlated across a portfolio over decades. One fire or hurricane can take a large share of an ownership. So this layer must feed joint catastrophe draws into Helm II and insurance decisions, not only a per-site evidence state. The system never calls a stand "fire-safe".

### 1.5 §15 Pushback: planning and optimization under uncertainty

**(a) Skeleton.**
- 15.1 Verdict (B3, PQ-3)
- 15.2 The three-gap ledger and the `PlanCertificate`
- 15.3 Hierarchy, horizons and timescale separation
- 15.4 Solver stack
- 15.5 Open pit, underground and transition specifics
- 15.6 Optimal ore mix at best unit cost
- 15.7 Grade control: dig lines under uncertainty
- 15.8 Schedule compliance as a forecastable, calibrated quantity
- 15.9 Guards, monitors, POs
- 15.10 GB cards
- 15.11 Assumptions, gates, kills, open questions

*Verdicts.*
- H3a, the deterministic chain: rejected as the decision basis but kept as the parity baseline ("VSS is undefined without it").
- H3b, stochastic optimization: conditional on a three-arm VSS gate.
- H3c, VOI: kept only for discrete commitments. A whole-mine POMDP was rejected because it wrongly abandoned 32% of multi-body cases.
- H3d, hierarchical certified gaps: the architecture.
- H3e, policy search over a frozen skeleton: adopted.

The ledger (verbatim):
```text
reported_value − true_value = (z_model − z*_model)       optimization gap   (certified by a verified dual bound)
                            + (z*_model − z*_population)  sampling gap       (SAA statistical confidence interval)
                            + (z*_population − z_truth)   calibration gap    (synthetic truth, then reconciliation history)
```
"The third term is often the largest in mining."

**(b) Types (verbatim).**
```rust
pub struct PlanCertificate { pub plan: PlanId, pub model: ModelDigest, pub opt_set: RealizationSetId, pub primal: Money, pub bound: Option<CertifiedBound>, pub opt_gap: Option<Ratio>, pub saa: Option<SaaGap>, pub vss: Option<VssCertificate>, pub execution: Option<ComplianceAdjusted>, pub calibration: CalibrationStatus /* Calibrated{ledger_ref} | Uncalibrated | Miscalibrated{correction} */, pub color: Color, pub refusals: Vec<Refusal> }
pub enum BoundKind { ClosureExact, BzLpRelaxation, Lagrangian { iters: u32 }, PdlpDualRepair, SaaStatistical { conf: f64, batches: u16 } }
pub struct ShadowPrice { pub constraint: ConstraintId, pub units: UnitExpr, pub dual: f64, pub valid_range: (f64, f64) }
```
Two further types:
- `VssCertificate` carries `vss_oos`, `vss_in_sample`, `optimism` and `truth_vss`.
- `CertifiedBound` carries `witness` and `verified_by`.

**(c) Mathematics.**
- **Hierarchy.** Strategic → tactical → short-term, with targets and prices passed down and attainment passed up. Cadences are separated by ≥12× and ≥4×, re-solves happen only on a trigger, and plan churn is a KPI.
- **Solvers.** `pitflow` (Hochbaum pseudoflow on i64), `bz`, `lag` (every iterate a valid bound), `pdlp` (certified by dual repair), a small `milp`, `stoch` (SAA, Mak–Morton–Wood bounds, VSS_oos), `blend`, `cutoff` and `compliance`. Commercial solvers run only in `fmine-oracles`; an external result is an `UntrustedCandidate` whose bound is ignored unless a dual witness verifies it.
- **Blend objective.** `max Σ_t δ_t [ Σ_{s,p} x_spt (NSR_sp − c^proc_p − c^haul_sp(t)) − Σ_s c^mine_s m_st − f_t ]`. Its eleven design choices include the curvature correction E[f(g)] − f(E[g]) ≈ ½f″σ².
- **Cut-off.** Lane's g_h = (h + (f+F)/H)/((p−k)y), with F = δ·V. "Lane is the seed, H3e refines and the LP is the arbiter" (PO-PUSH-15).
- **KPIs.** AISC is never the objective. It is a constraint whose shadow price is published.
- **Execution.**
  - Dig lines are set by expected loss.
  - Schedule compliance is modelled with sequence debt and a compliance kernel; plans are flagged "brittle".
  - GB-14: a VSS of $93M, of which the optimizer's optimism is $47M.

**(d) Guards** (evaluated in order; the first match wins).

| Guard | Condition | Result |
|---|---|---|
| G-PUSH-1 | A safety constraint would be priced | Refuse |
| G-PUSH-2 | Bound not verified | "heuristic, unbounded" |
| G-PUSH-3 | Gap > 5% | The word "optimal" is banned |
| G-PUSH-4 | VSS computed on the optimization set | Refuse |
| G-PUSH-5 | VSS CI includes 0 | Advisory only |
| G-PUSH-6 | Not calibrated | Colour ≤ Estimated |
| G-PUSH-8 | An `Assumed` top-3 input | Banner |
| G-PUSH-10 | Superseded slope | Stale |

PO-PUSH-14 is a metamorphic test suite. Each solver has a kill gate, and KILL-PUSH-CAL covers calibration.

**(e) North-star.** NS-16: Plan with gaps.

**(f) Most transferable idea.** The `PlanCertificate`. No plan value is shown without its three gaps, and nothing is called "optimal" without a verified dual bound.

**(g) Forestry analogue.** Harvest scheduling is the direct analogue: Model I/II LP or MILP with even-flow, adjacency/green-up, maximum-opening, road-access and mill-demand constraints.
- **Certification.** Adjacency makes the problem combinatorial, which is exactly where verified bounds and "heuristic, unbounded" labels matter.
- **The three gaps.** The ledger transfers verbatim. The calibration gap is probably again the largest, because a growth model projecting 30 years plays the role of the block model.
- **Rotation.** Lane's cut-off maps to Faustmann/LEV rotation and the option to defer harvest. δ·V is the same opportunity cost of time. The plan's "seed, refine, arbitrate" approach applies to rotation age.
- **Merchandizing.**
  - The blend LP becomes log-sort-to-destination allocation (sawtimber, chip-n-saw, pulpwood, biomass), with haul cost and mill specifications.
  - The curvature correction applies to non-linear price by log diameter.
  - Dig lines become bucking by expected loss.
- **Execution.** Schedule compliance becomes harvest execution under wet-weather shutdowns and logger capacity.

*Material difference:* horizons run 25–80+ years, so discounting and growth uncertainty dominate. Carbon and non-timber values add objectives. Never-priced constraints include regulatory buffers and certification rules, not only safety.

### 1.6 §16 Headframe: the operations twin of record

**(a) Skeleton.**
- 16.1 Doctrine
- 16.2 As-built geometry and survey epochs
- 16.3 Drill and blast
- 16.4 Load and haul
- 16.5 Equipment health, reliability and maintenance
- 16.6 Ventilation
- 16.7 Dewatering
- 16.8 Energy (`EnergyEnvelope`)
- 16.9 OT data ingestion
- 16.10 Guards, POs, gates, kills
- 16.11 GB cards

*B6 verdicts.* H6.1c was adopted (reservation-token DES + `EnergyEnvelope` + G-HEAD-7). H6.1a was kept as a ceiling and H6.1b was rejected.

*Doctrine.*
- "Twin of record, not twin of control."
- There is no write conduit to ISA-95 Levels 0–2 (NONGOAL-002).
- Actions are prepared `EFFECT-*` records.
- The twin keeps sensor, ingest and anchor time separately. Late evidence supersedes projections and never edits history.

**(b, c) Content.**
- **As-built geometry.** Survey epochs give volume enclosures. Depletion epochs are the F-factor denominators. Swell is an explicit uncertain parameter.
- **Drill and blast.** Measurement-while-drilling is "free geology" through a CorrelationCard; Kuz-Ram x50 = A·K^−0.8·Q^(1/6)·(115/RWS)^(19/30); PPV = k(D/√W)^−β by Bayesian regression; G-HEAD-7 / REF-504 refuses uncured fill.
- **Load and haul.**
  - FMS ingest models payload bias and uses a probabilistic load-to-polygon join. A load is "never assumed to come from exactly one block".
  - Time usage is reported on a declared basis: 95.7% availability can sit beside 28.1% utilization.
  - DES, match factor, finite-source queues and max-plus bounds are used. Dispatch is offline only.
- **Equipment health.** Weibull, NHPP and Cox PH models, with censoring honoured (G-HEAD-3). Maintenance is priced at the bottleneck dual.
- **Vendor predictions.** Scoring them as registered forecasts is "the differentiator".
- **GB-17.** A match factor of 1 gives 20 loads/h (−17%).

**(d) Guards.**
- G-HEAD-1: OT endpoint → refuse.
- G-HEAD-2: a KPI with no basis.
- G-HEAD-3: censored life treated as a failure.
- G-HEAD-4: stale instrument → not_observable.
- G-HEAD-6: uncalibrated payload.
- G-HEAD-7: REF-504.
- PO-HEAD-5: every vendor prediction resolves.
- KILL-HEAD-1: no FMS access by month 9.

**(e) North-star.** NS-17: Blast to mill. Part of NS-10.

**(f) Most transferable idea.** A twin of record, not of control: read-only ingestion, prepared effects, and vendor predictions scored.

**(g) Forestry analogue.** Headframe becomes the logging-and-haul twin.
- **Depletion epochs.** Harvested-area mapping (harvester GNSS traces, post-harvest imagery) forms the depletion epochs.
- **Production files.** Harvester production files are the FMS analogue. Each stem and log record is an observation with an error model. The load-to-stand join must be probabilistic when a deck mixes stands.
- **Haul.** Log-truck cycles, landing queues, mill-yard turn times and loader match factor reuse the queueing and max-plus mathematics.
- **Equipment.** Reliability with censoring applies to harvesters, skidders and trucks.
- **Operability.** Wet-weather and thaw road restrictions play the part of the ventilation and dewatering constraints.
- **Vendor predictions to score:** telematics productivity claims, satellite inventory products and fire-risk products.

*Material difference:* independent contractors run most operations, so the twin observes a supply chain of firms, not an owned fleet. Data access (KILL-HEAD-1) becomes a contract term.

### 1.7 §17 Crucible: processing, metallurgical accounting and refining

**(a) Skeleton.**
- 17.1 Doctrine
- 17.2 The flowsheet graph
- 17.3 Process models as cards
- 17.4 The geometallurgical chain
- 17.5 Metallurgical accounting (AMIRA P754)
- 17.6 On-site refining and product custody
- 17.7 Reagents, consumables and wear
- 17.8 What Crucible recommends
- 17.9 Guards, POs, gates, kills
- 17.10 GB cards

*B6 verdicts.* Adopted H6.2b (four-layer cards, RTD, curvature, two-sided windows) and H6.2d (P754 reconciliation with G-CRUC-6); rejected H6.2c, a CFD twin.

*Doctrine.* "The plant is where the subsurface belief meets money." Every prediction is a card with a validity domain (REF-203), control belongs to the DCS, and vendor claims are "registered before, scored after".

**(b) Objects.**
- **The flowsheet** is a typed directed graph with valid time. Its streams carry mass, assays, size distributions and error models. The same graph serves prediction, metallurgical accounting and reconciliation.
- **Process cards** cover Bond, mine-to-mill, flotation, CIL (with a preg-robbing card), heap leach R(t) and SX-EW.
- **Four card layers:**
  1. a test-work card;
  2. attested stage factors;
  3. caps and corrections;
  4. the route as a `ModellingDecision`.
- **Kept apart.** Capacity is two numbers (nameplate and demonstrated), and MCF_in is separate from MCF_out.

**(c) Mathematics.**
- **Residence-time kernel.** h(τ) = αδ(τ) + (1−α)·(N/τ̄)(Nτ/τ̄)^{N−1}e^{−Nτ/τ̄}/(N−1)!. It runs in throughput-volume coordinates, so feed and output are paired on the right clock.
- **Geomet chain.** Strata → Pushback → Crucible → Touchstone.
- **Metallurgical accounting (P754).** WLS/Bayesian reconciliation on the §20 engine, with χ² gross-error tests. The metallurgical accountant signs.
- **GB-41.** Shift-paired recovery reads 95.9, 81.7, 76.2 and 83.2% when the truth is 88%.
- **GB-19.** A coarser grind is worth +$9,466/h when the mill binds, but −$1,798/h when the mine binds.

**(d) Guards.**
- G-CRUC-1: out of the validity box.
- G-CRUC-2: block support → REF-102.
- G-CRUC-3: no plug.
- G-CRUC-5: a vendor claim with no pre-period forecast becomes an `Assertion`.
- G-CRUC-6: `TautologicalTonnageMcf`.
- GATE-CRUC-03: a public known answer within ±1 oz.

**(e) North-star.**
- NS-18: Feed forecast.
- NS-15: Agent query.

**(f) Most transferable idea.** Layered, validity-boxed process cards, with a residence-time kernel that pairs input and output correctly.

**(g) Forestry analogue.** Crucible becomes the mill.
- **Plants and streams.** Sawmills (headrig to kiln and planer), OSB and plywood, pulp and bioenergy; streams of logs, lumber by grade, chips, sawdust and bark, each with moisture and error models.
- **Recovery cards.** Lumber recovery factor, overrun, BF per ton, grade yield, chip ratios and pulp yield. Each needs a validity domain by species, diameter class, grade and mill configuration. Applying a large-log card to small plantation logs trips G-CRUC-1.
- **Card layers.** Mill studies fit the four layers, with the sawing pattern as the `ModellingDecision`.
- **Lag.** Log-yard, kiln and chip-pile delays make same-day pairing reproduce GB-41's error.
- **Capacity.** The nameplate-versus-demonstrated split fits sawmills and pulp mills directly.
- **Fibre accounting.** P754-style accounting closes logs in, products out and the change in inventory.

*Material difference:* a mill buys most of its logs on an open, local market. The chain often starts at the gate scale, and residual markets (chips to pulp, bark to energy) couple neighbouring mills.

### 1.8 §18 Freeboard: tailings, water and closure

**(a) Skeleton.**
- 18.1 Doctrine: evidence state, never "safe"
- 18.2 GISTM as a requirements-traceability engine
- 18.3 The TSF twin of record
- 18.4 Site water balance
- 18.5 ARD and geochemistry
- 18.6 Closure, rehabilitation and AROs
- 18.7 Guards, POs, gates, kills
- 18.8 GB cards

*B6 verdicts.* Adopted H6.3b (`RequirementSet`, `EsCommitment` with OB-COMMIT, three-valued OB-TARP) and H6.3d (B̄, PAG co-disposal pricing, three-measurand closure); banned the H6.3a dashboard; rejected H6.3c, FEM as sole authority.

*Doctrine.* "Missing data is not reassurance." InSAR's likelihood ratio is near 1 for failure modes it cannot see. "The historical lesson is workflow, not sensing", so the core artifacts are obligations and escalation.

**(b) Objects.**
- GISTM's 77 requirements and 219 criteria are held as registry data.
- There is a dossier for each facility × requirement, with one of these states: `current`, `stale`, `missing`, `conflicted` or `not_applicable{attested reason}`.
- The output is a draft for the Accountable Executive, signed as a `DisclosureAct`.
- A missing consequence class is NULL, never inferred.
- `RequirementSet` variants are {GISTM, ESMP, PermitCondition, IFC_PS, EP4, LocalContentAgreement}. Each carries a `DocApproval` of Draft{rev} or Approved{stamp}.
- `EsCommitment` fields: source locator, verbatim text, `firmness` (Will | Hedged{phrase} | ToBeDefined), impacts, owner role, phase, monitoring, trigger (`None` is shown, never hidden) and freshness. Each commitment becomes an OB-COMMIT obligation.
- Cells built from draft documents are capped at conflicted or stale.
- Valves render "position unknown", never "contained".

**(c) Mathematics.**
- **Pore pressure.** B̄ = Δu/Δσ_v.
- **PAG storage.** V_tailings + V_PAG + V_water,min ≤ V_permitted, with its shadow price passed to Pushback.
- **Water.** A stochastic water balance, with climate as an index dimension. Limits are typed by chemical basis and averaging time.
- **ARD.** MPA = 30.6·S, together with NAPP and NPR. Classification is by expected loss.
- **GB-22.** Block B is NAF by point estimate (NPR 2.18), yet P(PAG) = 0.13 against P* = 0.048.
- **Closure.**
  - A stochastic estimate built on REFCLASS priors.
  - Perpetual treatment is shown as a flip margin.
  - Progressive rehabilitation reduces the obligation only through an attested revision.
  - Three numbers — the regulator bond, the operator's IAS 37 provision and the stochastic estimate — are "rendered side by side … never reconciled as one quantity".
- **GB-21.** Exceedance rises from 0.37%/y to 1.13%/y, which is 15.6% over 15 years. Pumping is priced against CVaR, not AISC.

**(d) Guards.**
- G-FREE-1: "safe/stable/conformant" is refused. Source wording comes in only as an attributed `Assertion`.
- G-FREE-11: `UnmappedClosureInventory`.
- KILL-FREE-1: fall back to a read-only mirror.

**(e) North-star.** NS-13: "4 of 11 failure modes monitored; 2 piezometers stale more than 14 days; last independent review 7 months ago."

**(f) Most transferable idea.** Requirements are registry data and commitments are durable obligations with verbatim text, firmness and trigger. The output is an evidence state, never a compliance verdict.

**(g) Forestry analogue.** This is the strongest template for certification and regulation.
- **`RequirementSet` variants:**
  - SFI, FSC and ATFS standards;
  - state forest-practices acts and BMP manuals;
  - permit conditions;
  - habitat conservation plans and ESA commitments;
  - conservation easements;
  - carbon-protocol requirements.
- **Commitments.** `EsCommitment` with firmness fits easement terms and corrective-action requests.
- **Evidence-state map.** A map per requirement × ownership unit replaces a "compliant" dashboard. The auditor and the landowner sign.
- **Closure analogues:**
  - reforestation obligations;
  - road maintenance and decommissioning;
  - stream-crossing upgrades;
  - carbon reversal obligations.
- **The three-numbers rule** transfers directly. The buffer contribution, the accounting provision and a stochastic reversal estimate sit side by side, never merged.

*Material difference:* obligations attach to living systems. A satisfied reforestation obligation can be lost to fire, and permanence runs for decades. OB-COMMIT therefore needs re-verification cadences and re-opening triggers driven by disturbance.

### 1.9 §19 Muster: workforce, rosters and critical controls

**(a) Skeleton.**
- 19.1 Doctrine
- 19.2 Workforce model
- 19.3 Rosters and executability
- 19.4 Fatigue risk
- 19.5 Critical control management
- 19.6 Productivity, measured honestly
- 19.7 Labour budgets
- 19.8 Guards, POs, gates
- 19.9 GB cards

*B6 verdicts.* H6.4b and H6.4d were adopted. H6.4a (leaderboards) was banned, and H6.4c (raw ratios) was refuted.

*Doctrine.*
- Individual metrics are off by default.
- Fatigue data sits in a restricted lane.
- Safety is never priced.
- FrankenMining never computes pay.

**(b) Objects.**
- `Position`, `Person` (pseudonymous), `Roster`, `Competency`, `StatutoryAppointment`, `Agreement` (rule data, not code) and `Absence`.
- Local content is "a commitment with a denominator". Without a target it renders as "indicator without commitment".
- `ccv_` records take the states `verified-current`, `verified-stale`, `failed` and `not_verified`.
- A graph links material unwanted events → controls → evidence → incidents.

**(c) Content.**
- **Roster feasibility** (hours, appointments, competencies) feeds plan executability in Pushback.
- **Fatigue** uses a three-process model. Vendor fatigue models enter as `UntrustedCandidate`.
- **Verification quality.** CCV carries 5% of Barrick's incentive (84% actual in 2025, per the plan). "Zero non-conformances across 300 verifications" is flagged for audit: GB-43 puts P(X=0) at 1.2×10⁻⁵. "Failed CCV rates predict HPIs" is a registered hypothesis.
- **Productivity** uses partial pooling. Rankings without intervals are refused, and a change is evaluated by DiD or a staggered rollout registered beforehand.
- **GB-23** concludes: "hours and fatigue are not for sale."

**(d) Guards.**
- G-MUST-1…6. G-MUST-6 raises `Conflicted(TickAndFlickSuppressionAlarm)`.
- PO-MUST-1…4.
- GATE-MUST-01…03.

**(e) North-star.** NS-19: Roster risk.

**(f) Most transferable idea.** Measure verification quality, not completion. A perfect pass rate is itself an alarm.

**(g) Forestry analogue.** Logging is high-hazard work: manual felling, log handling, cable yarding and log trucking. Most of the labour sits with contractors.
- **Contractor records.** Muster maps to crews, competencies and certifications, including certification-scheme logger-training requirements.
- **Critical controls.** Verification covers felling, rollover and haul-road hazards.
- **Integrity.** The tick-and-flick alarm applies to contractor safety audits and BMP inspection forms.
- **Productivity.** Contractor productivity needs partial pooling over terrain, stand and equipment. Leaderboards without intervals are refused.

*Material difference:* regional contractor capacity can shrink, through an ageing workforce or firms exiting. Executability must therefore feed Helm II's capacity scenarios, and privacy extends to small firms.

### 1.10 §20 Touchstone: reconciliation, the truth signal

**(a) Skeleton.**
- 20.1 Material-flow graph
- 20.2 Conservation laws (INV-005)
- 20.3 Reconciliation as joint state estimation
- 20.4 F-factors as posterior quantities
- 20.5 Bias priors back upstream
- 20.6 Identifiability, attribution and the value of measurement
- 20.7 Forecast registration and disclosure-grade reconciliation
- 20.8 Stockpiles, heaps and inventory as latent states
- 20.9 The reconciliation certificate
- 20.10 Synthetic truth, known answers and gates
- 20.11 Guards and POs
- 20.12 GB cards

The plan's framing: "Reconciliation is the one place where every model in a mine meets reality … a joint state estimate with uncertainty over the material-flow graph, not … a ratio of two estimates. It is the wedge's engine."

**(b) Objects.**
- **Nodes:** in-situ, blasted, transport, ROM/stockpiles/heaps, plant, products, cross-complex and waste.
- **Edges** are typed with valid time. The graph is a state-space model over periods (G-TOUCH-3).
- **F-factor definitions** are registry data with site keys, such as `F1.barrick_kibali.conversion`, `MCF_out.barrick_africa` and `RCF.barrick_loulo`. G-TOUCH-4 renders the key, never the bare label.
- **`DiscrepancyRecord`.** Residual rows carry the grade `NOT_DEFINED`.
- **`StockpileVoxelTwin`.** Voxels of 2.5–5 m with parcel provenance and oxidation exposure θ_ox.
- **`ReconciliationCertificate`** sections: Inputs, Parity, Balance, Posteriors, Identifiability, Forecast scores, Attestation (`Reviewed{against}`) and Determinism.

**(c) Mathematics.**
- **Conservation.** Σin − Σout − Δinventory = 0, applied to extensive quantities only. Grades are derived.
- **"No plugs".** Published balancing rows become latent terms. Imports store cells verbatim, recompute them and file discrepancies.
- **Levels.** R0 parity ("we get your numbers first, and every difference is explained"); R1 WLS, x̂ = x − ΣAᵀ(AΣAᵀ)⁻¹Ax, with a global χ² test; R2 hierarchical Bayesian state space (Kalman, a bias per node per domain-period, Student-t errors); R3 model-integrated.
- **Compensation detector.** Catches offsets inside one factor: tonnes at 109% and grade at 94% give metal at 102%.
- **Intervals, not bands.** Intervals replace tolerance bands, which are practitioner lore. The bias-update table feeds Strata, Headframe, Crucible and Pushback.
- **Multiplier versus posterior** (verbatim): "a factor multiplier says 'multiply next month's GC estimate by 0.93'; a bias posterior says 'the GC model in domain 12 has over-estimated metal by 7% ± 2% over 9 periods, the bias does not depend on bench, and here is the evidence'."
- **Identifiability.** FMINE-REF-104 fires when |corr| > 0.8 and the split is dominated by the prior. The output then reports the sum that is determined and names the separating measurement with its VOI.
- **Worked numbers.**
  - GB-24: trucks corrected by −11,091 t; χ² = 0.185; F2 = 0.904.
  - GB-25: a correlation of 0.92 means attribution is refused. After an audit, b_gc = −7.1% ± 2.2%.

**(d) Gates and guards.**
- GATE-TOUCH-02: coverage of 85–95% over ≥200 synthetic replicates; kill outside 80–97%.
- GATE-TOUCH-04: a material finding ≥1% of contained metal, attested.
- GATE-TOUCH-06: public known answers.
- G-TOUCH-1…6 and G-TOUCH-CAVE.
- PO-TOUCH-1…6.

**(e) North-star.**
- NS-03: Monthly reconciliation.
- NS-10: Stockpile truth.
- NS-12: Surprise monitor.

**(f) Most transferable idea.** Reconciliation as joint state estimation with an identifiability refusal. The output is a bias posterior with an interval, never a silent multiplier.

**(g) Forestry analogue.** This is the single most valuable transfer.
- **The graph.** Standing inventory (cruise) → felled and bucked (harvester files) → roadside and landing decks → transport (scale tickets) → mill yard → products and residuals.
- **F-factor analogues:**
  - cruise-to-cut;
  - scale-to-mill;
  - mill outturn.
- **The same failure patterns appear:**
  - compensating errors (volume per acre high, acres low);
  - a mill scale that is itself an estimate;
  - decoupling through deck and yard inventories;
  - creep in weight-to-volume conversion factors.
- **Bias feedback.** Bias posteriors per cruiser, cruise design, stand type and region feed back into the inventory ledger.
- **Latent inventories.** Decks and yards are latent states with moisture loss and degrade. Sap-stain is the θ_ox analogue.
- **Identifiability.** When only weight is scaled, cruise bias and conversion-factor bias are confounded. The output names the separating measurement (a sample-scale study) and gives its VOI.
- **Contract form.** Pay-as-cut versus lump-sum stumpage changes who bears each reconciliation term.

*Material difference:* forestry must also close a growth-drain balance: inventory(t+1) = inventory(t) + growth − removals − mortality. Growth is an unobserved flow. It must be estimated jointly and can never be used as a plug.

### 1.11 §21 Bullion: accounting through FA, and the metric engine

**(a) Skeleton.**
- 21.1 Doctrine
- 21.2 FA facts
- 21.3 The bridge (transport, book topology, granularity, Merkle-folded detail and keys, evidence grading triple, interim postures, acceptance suite; KILL-1)
- 21.4 Chart and dimensions
- 21.5 Mining domain pack (17 parts)
- 21.6 Metric engine
- 21.7 Close orchestration and the human-review bottleneck
- 21.8 Guards, POs, gates
- 21.9 GB cards

*Doctrine.*
- FA is the only book of record.
- FrankenMining owns operational truth and estimates. FA owns the mechanical record, through `Workpaper`.
- There is no second posting universe.
- Judgment lives in named, versioned policy objects, each with an approver.
- "Agents prepare; humans authorize."

**(b) Bridge.**
- **Transport.** A `fa --json` subprocess plus a signed intent outbox.
- **Granularity.** One summary per (site, flow family `ore`/`wip`/`fg`/`cost`, month, book). Truck-, assay- and shift-level postings are prohibited (G-BULL-5), and detail is Merkle-folded under an MMR `source_digest`.
- **Idempotency keys** follow the grammar `fmine1:<book>:<slot_kind>:<site>:<family|step>:<period>:g<gen>`, for example `fmine1:BK-USD-IFRS:extsub:SITE-NV01:ore:2027-03:g0`.
- **The posting-slot automaton** (verbatim):
```text
Planned ─prepare─▶ Prepared{workpaper_digest, payload}
  ─import─▶ Imported{doc_oid}
  ─review─▶ Reviewed{attestation_vid}
  ─dry-run─▶ Planned@FA{plan_digest}
  ─commit─▶ Committed{EntryRef, cert}    terminal-live
            │exit 3/7 ─▶ Refused{FA-REF-nnn}  (human triage; never auto-modify)
            │exit 6   ─▶ Replan | ALARM (IDEMPOTENCY_CONFLICT ⇒ FrankenMining bug)
            │timeout  ─▶ Indeterminate ─reconcile by key─▶ Committed | Planned
Committed ─recompute differs─▶ Drift ─▶ Replace (open period) | Adjusting EstimateChange (closed period)
```
- **Evidence grading triple.** A Workpaper (`Generated`), plus a document the system did not produce itself, plus an independent human `Reviewed`.
- **Rule.** "Never fork FA, never build a GL."
- **The 17-part pack** includes NRV, DD&A by units of production, ARO, impairment, streams and royalties, JV accounting, non-GAAP metrics and the reserves register.

**(c) Metric engine.**
- **One authority per number.** `aisc(rules_version, inputs)` is one function applied to plan quantities and to FA-certified actuals (PO-PUSH-9).
- **Rules are versioned data** (WGC 2013/2018). Variants are named adjustment layers with reason codes. A gap that does not decompose into layers is refused (G-BULL-3).
- **LMDI.** With AISC = C/oz_sold and oz_sold = T·g·R·B·S, the logarithmic mean is L(x,y) = (x−y)/(ln x − ln y). The decomposition is exact and order-independent (PO-PUSH-10). On public data it is descriptive, not causal, and may report "sign not determined".
- **Worked numbers.**
  - GB-26: sequential orderings give +66.67 or +69.80 against LMDI's +68.23. Deferring sustaining capex flatters AISC by $41/oz.
  - GB-28: the human reviewer is the binding server in the close.
- **The public lane.** `fmine assure public --issuer barrick` requires a live-dependency proof (BD-338), byte-identical reruns and zero uncited numbers.

**(d) Guards.**
- G-BULL-1…6. G-BULL-6: no metric without a `rules_version`.
- PO-BULL-1…4.
- INT-FA-001.
- GATE-BULL-01 grades each identity in one of five states: consistent, explained, issuer discrepancy, undecidable, or refused.

**(e) North-star.**
- NS-01: AISC waterfall.
- NS-02: Reserve-replacement bridge.
- NS-14: Auditor replay.

**(f) Most transferable idea.** One versioned metric function for plan and actual, plus a summary-level posting bridge with idempotency keys.

**(g) Forestry analogue.**
- **Posting granularity.** FA stays the book. Post monthly summaries per (ownership unit, flow family such as `standing`/`deck`/`delivered`/`cost`, month, book), never per load ticket.
- **The domain pack differs materially:**
  - Under IFRS (IAS 41), standing timber is a biological asset at fair value less costs to sell. Valuation inputs (discount rate, price deck, growth model) become accounting judgments, held as named policy objects with approvers.
  - Under US GAAP, timber is carried at historical cost and depleted per unit harvested from a depletion pool. The depletion rate then depends directly on the inventory register.
  - The pack also needs capitalized silviculture, land-versus-timber allocation on acquisition, and the treatment of carbon credits.
- **Metrics.** The engine applies to delivered cost per ton, stumpage margin and EBITDA per acre, each with versioned rules. LMDI decomposes a margin change exactly into volume × mix × price × haul distance × cost.

*Material difference:* fair-value accounting books growth as income. The bridge must keep recognized biological growth separate from harvest cash, and the growth-model version becomes an accounting input.

### 1.12 §22 Helm I: DecisionCards and the value of information

**(a) Skeleton.**
- 22.1 Doctrine
- 22.2 Schema
- 22.3 Decision catalogue
- 22.4 Value of information
- 22.5 Robustness views on every card
- 22.6 Retrospective cards and the no-hindsight rule
- 22.7 Guards and POs
- 22.8 GB card

The crate is `fmine-decide`, built over `franken_decision` (LossMatrix, Posterior, FallbackPolicy, DecisionContract, DecisionAuditEntry).

*Doctrine.*
- The card is the unit of delivery, not a dashboard.
- The card has no authorization field.
- Its colour is the weakest material input.
- "A finding is not a decision" (the evidence-challenge packet, BD-349).

**(b) Schema (verbatim).**
```rust
pub struct DecisionCard { pub id: DecisionId, pub question: String, pub owner: RoleRef, pub as_known_at: AnchorRef,
    pub alternatives: Vec<AltStats>,  // always includes "do nothing" and, where relevant, "buy information first"
    pub loss: LossMatrixRef, pub flips: Vec<FlipCondition>, pub kpi_prices: Vec<ShadowPrice>, pub info_options: Vec<InformationOption>,
    pub uu: UuTerm, pub monitors: Vec<MonitorSpec>, pub kill_gates: Vec<KillGateSpec>, pub registered_forecasts: Vec<ForecastId>,
    pub color: Color, pub signoffs: Vec<SignoffRequirement>, pub refusals: Vec<Refusal> }
pub struct FlipCondition { pub input: ClaimRef, pub threshold: Quantity, pub direction: Dir, pub p_flip: Option<f64>, pub new_choice: AltId }
pub struct InformationOption { pub action: InfoAction, pub cost: Money, pub delay: Duration, pub evsi: Estimate<Money>, pub status: VoiStatus /* Positive | Negative | Indeterminate{se} */, pub flips_if: Vec<FlipCondition> }
```

**(c) Mathematics.**
- **VOI.** VOI = E_y[max_a E(U|a,y)] − max_a E(U|a). It is `Indeterminate` at 2·SE. "VOI is zero when no outcome of the test can flip the decision."
- **Robustness views on every card:** regret on the same scenario set, minimax regret and Wasserstein DRO, selection frequency over ≥200 bootstraps (<0.8 is "fragile"), and the UU margin.
- **Retrospective cards** are bitemporal ("AS KNOWN AT").
- **GB-29.** EV(build) is $100M; EVSI is $41.0M against $9.8M of cost and delay. EVSI drops to 0 if test accuracy falls below 73% or the prior reaches about 0.79. "Information has value only through the decisions it can change."

**(d) Guards.**
- G-HELM-1…7, including:
  - no do-nothing alternative → refuse;
  - laundering → refuse;
  - hindsight → refuse.
- GATE-HELM-01: two retrospective cards, at least one judged decision-changing.
- GATE-HELM-02: a χ² calibration test.

**(e) North-star.**
- NS-06: Expansion card.
- NS-04: Guidance setting.

**(f) Most transferable idea.** The card itself: mandatory "do nothing" and "buy information first" alternatives, flip conditions, an EVSI with an Indeterminate status, and no authorization field.

**(g) Forestry analogue.** Most management decisions fit the card:
- harvest now or wait, where waiting means growth, with price and disturbance risk as flips;
- thin, fertilize or release;
- salvage after a storm or fire, with degrade as a flip;
- choose a species or genotype to replant;
- buy a re-cruise or LiDAR before a sale or acquisition (the "buy information first" alternative);
- sell an easement or develop a carbon project.

"VOI is zero when no outcome can flip the decision" is a sharp tool against routine re-cruising. Retrospective cards fit post-harvest reviews and acquisition post-mortems.

*Material difference:* waiting earns a biological return, and rotations commit land for decades. "Do nothing" is therefore often a strong positive alternative, not a status-quo baseline.

### 1.13 §23 Helm II: the CapitalProgram and the scenario index

**(a) Skeleton.**
- 23.1 Verdict (B3, PQ-7)
- 23.2 Every capital alternative is one `CapitalCandidate`
- 23.3 The optimization
- 23.4 The shared scenario index
- 23.5 Priors that matter more than the solver
- 23.6 Executive pay metrics as constraints with published prices: the KPI price list
- 23.7 How a board sees it
- 23.8 Tier One screen, juniors and deal structures
- 23.9 Monitors, guards, POs, assumptions, gates
- 23.10 GB cards

*Verdicts.*
- NPV/IRR is a reporting column only.
- Mean-CVaR is the risk layer.
- Staged options were adopted. Gittins indices and regret guarantees were rejected, and "option-value laundering" is prevented.
- The per-share two-stage `CapitalProgram` is "THE decision object".

**(b) Types (verbatim).**
```rust
pub struct CapitalCandidate { pub id: CandidateId, pub kind: CandidateKind, pub stages: Vec<StageGate>, pub entity: EntityNodeId, pub cashflows: CashflowEnsemble, pub kpis: KpiEnsemble, pub tier_one: Option<TierOneAssessment>, pub adjustments: Vec<ReferenceClassAdjustment>, pub evidence: EvidenceSummary }
pub struct StageGate { pub cost: CashflowEnsemble, pub reveals: InformationSpec, pub recourse: Vec<RecourseAction>, pub approvals: Vec<PermitGate> }
pub struct CapitalProgram { pub entity_graph: CapitalEntityGraph, pub candidates: Vec<CapitalCandidate>, pub budget: Money, pub liquidity_floor: Money, pub cvar: CvarConstraint, pub kpis: Vec<KpiConstraint>, pub objective: PerShareNav }
pub struct ScenarioIndex { pub market: PricePathId, pub inflation: CostPathId, pub country: CountryPathId, pub geology: RealizationSetId, pub execution: ExecDrawId, pub climate: ClimatePathId }
```
Candidate kinds: sustaining, brownfield, greenfield, junior stake, earn-in, M&A (with build-versus-buy parity), stream or royalty sale, buyback (ΔNAV/share = C·(NAV_ω/P − 1)/shares) and dividend.

**(c) Mathematics.**
- **Objective.** Maximize E[ΔNAV_ω/shares_ω] subject to:
  - the budget;
  - a liquidity floor;
  - CVaR_α ≥ τ (Rockafellar–Uryasev);
  - KPI soft constraints.
- **Scale.** 50–500 candidates and 2,000 reduced scenarios, with a MILP gap ≤ 0.5%. "The bottleneck is input validity, not compute."
- **Joint draws.** Common random numbers run across candidates. Portfolio CVaR is computed only on joint draws.
- **Country risk.** A `CountryRegime` Markov chain {Stable, FiscalShock, SecurityDisruption, Suspension/Expropriation}, applied as cash-flow transforms.
- **Capex priors.** A reference class of 63 projects: mean overrun +14%, about half outside ±15%, about 1 in 13 at ≥+100%. GB-32 fits a mixture, 0.923·N(1.043, 0.20) + 0.077 at 2.3, because a lognormal does not.
- **KPI price list.** AISC and ROCE are soft constraints with published duals, rTSR is excluded and safety is hard. The Goodhart alarm M-HELM-8 fires when a KPI's shadow price exceeds 5% of E[NAV].
- **Worked numbers.**
  - GB-30: a stream sale is "tail insurance".
  - GB-31: "Buy information (the earn-in), not ounces."

**(d) Guards.**
- G-CAP-A: no reference-class adjustment → refuse.
- G-CAP-B: CVaR computed from marginals → refuse.
- G-CAP-C: selection frequency < 0.8 → "fragile".
- G-CAP-D: option-value laundering → refuse.
- G-CAP-E: Tier One definitions mixed → refuse.
- GATE-CAP-04: a bitemporal hindcast of ≥5 past approvals.
- GATE-CAP-05: 50 synthetic decades.

**(e) North-star.**
- NS-20: Capital program.
- NS-07: Junior deal.

**(f) Most transferable idea.** One candidate type for every use of capital, optimized per share on a single shared `ScenarioIndex`, with KPI shadow prices published.

**(g) Forestry analogue.**
- **Candidates:** timberland acquisitions and dispositions, higher-and-better-use land sales, conservation easements, carbon projects, mill capex, silvicultural intensification, roads, buybacks and dividends.
- **Stage gates** fit carbon projects (feasibility → listing → validation → issuance) and land entitlements.
- **The `ScenarioIndex`:** log and stumpage price paths per wood basket, housing starts and lumber prices, pulp demand, interest and cap rates, carbon prices and protocol rules, fire, hurricane and pest draws, local mill openings and closures, and growth-model realizations in place of geology.
- **Regimes.** `CountryRegime` becomes a regime chain for markets and regulation.
- **Priors.** Reference-class priors apply to mill capex and acquisition underwriting.
- **Goodhart.** The KPI price list protects against over-harvesting to hit short-term EBITDA.

*Material difference:* the asset grows, horizons are long, and the catastrophe tails are correlated. CVaR on joint draws is therefore essential.

### 1.14 §24 Hallmark: resource and reserve register and disclosure

**(a) Skeleton.**
- 24.1 Doctrine
- 24.2 Code status
- 24.3 The register model
- 24.4 Classification support pack
- 24.5 Data-verification evidence index
- 24.6 Renderers
- 24.7 Statement-to-statement reconciliation
- 24.8 Links to accounting and capital
- 24.9 Guards, POs, gates
- 24.10 GB card

*Doctrine.*
- "FrankenMining never classifies."
- The CP's decision is a `CompetentPersonAct`.
- "Store once, render many."
- The regulatory tailwind is "probable, not certain".
- The code table runs from JORC 2012 to S-K 1300; G-HALL-2 labels any code not yet in force "draft standard".

**(b) Types.**
- `EstimateStatement{id, deposit, effective, kind, snapshot: SnapshotTriple, price_deck, cutoffs, attributable: OwnershipRef, rounding, qp_relationship, rows, modifying_factors, cp_acts, mnpi, supersedes, ...}`.
- `StatementRow{source: InSituOpenPit|InSituUnderground|Stockpile|ProcessInventory, route, point_of_reference, metal_stage, tonnes, class, grades, metal, intervals}`.
- `OwnershipRef`, held bitemporally.
- `ModifyingFactorClaim::Tenure{instrument, expiry, renewal_state: Granted|Applied|Pending|NotApplied|Refused, depended_on_by}`.
- `CompetentPersonAct{person, rpo, relevant_experience, scope, decisions, support_pack, signature, date}`.
- `IssuerReserveRow`, which is an `Assertion{source: issuer}`.

**(c) Content.**
- **The support pack** contains:
  - kriging efficiency and slope;
  - spacing and distance to data;
  - P(within ±t), with ±15% at 90% labelled a heuristic;
  - hypothesis weights;
  - the reconciliation record.

  It is "never a class label or a thresholded class map" (G-HALL-1).
- **Renderers.** `render::jorc2012`, `jorc2026_draft`, `ni43101`, `sk1300`, `crirsco` and `internal` are pure functions (PO-HALL-1). Filing is a `DisclosureAct`.
- **Statement-to-statement waterfall.** The bridge from one statement to the next splits into depletion, model, deck, cut-off, conversion, M&A and ownership. It also trains conversion priors.
- **GB-33.** n_eff = N/(1 + (N−1)ρ̄). At ρ̄ = 0.02, P = 0.919 and the test passes; at 0.025, P = 0.883 and it fails.

**(d) Guards.**
- G-HALL-1…6. G-HALL-6 highlights tenure expiry.
- PO-HALL-1…3.
- GATE-HALL-01…03.

**(e) North-star.**
- NS-02: Reserve-replacement bridge.
- NS-05: QP support.
- NS-11: Price-deck change.

**(f) Most transferable idea.** Store once, render many. The support pack informs a human act but never classifies.

**(g) Forestry analogue.**
- **The register holds** inventory statements (merchantable volume by product, age class and site, tied to the snapshot triple), appraisals, annual-report disclosures, sustainable-yield statements and carbon registry statements (baseline, stocks, buffer, issuances, retirements).
- **Renderers.** Pure renderers serve internal, lender, annual-report and per-protocol verification formats.
- **Human acts.** The `CompetentPersonAct` analogue is the signature of a forester, an appraiser or a verification body. The software never asserts "merchantable", "certified", "verified" or "additional".
- **Tenure.** `Tenure` maps to lease expiries, cutting rights and easement terms.
- **Waterfall.** The forestry waterfall is the growth-drain bridge: growth, harvest, disturbance, model change, price, acquisition and disposition.

*Material difference:* carbon claims contain counterfactual quantities — baselines, additionality, leakage — that cannot be measured even in principle. They enter as `Assumed` or `Elicited` claims with flip margins, never as `Measured`.

## 2. The Brenner pass format

**Process context** (Appendices B and H). MOR case file (PQ-1…PQ-7) → Brenner passes B1–B7 → three fresh-eyes audits → corpus pass → W1–W5 public-source research → R7 modes-of-reasoning → idea duel.

Appendix B's register gives each pass as *Pass·question | Hypothesis | Verdict | Where it lives*:

| Pass | Question | Scope |
|---|---|---|
| B1 | PQ-1 | Subsurface representation |
| B2 | PQ-2, PQ-5 | Prospectivity and epistemics (credal sets refuted) |
| B3 | PQ-3, PQ-7 | Planning and capital |
| B4 | SQ1–7 | Architecture: authority, cells, FA subprocess, security |
| B5 | PQ-6 | The wedge, "Guidance & Reserve Assurance" |
| B6 | SQ1–SQ4 | Operations, plant, tailings and workforce, each with a forced third alternative |

**Anatomy of a pass** (from B3, B1, B5 and B6):
1. **Header.** "RUN_ID `fm-2026-10-28-a` · Brenner pass B3 (independent)", the inputs read, and the label legend.
2. **§0 "Bottom line" / "Verdict in one screen".** A table of # | Hypothesis | Verdict | Role.
3. **§1 Sibling-repo verification log.** V1…V11, with columns ID | Claim checked | Finding | Path | Label.
4. **§2 Framing.** What is optimized, mapped to the MOR loss list.
5. **§3 Hypotheses, refuter-first.** Each has Mechanism, Predicts, Falsifier, Discriminating tests, "Refuter-first (strongest case for …)", and a Verdict with confidence.
   - Forced alternatives are mandatory. B3 has "H3d … (forced alternative)" and "H3e … (second forced alternative)". B6 has a "*(Forced third alternative)*" per sub-question.
6. **Cheap discriminating tests.** ID | Test | Discriminates | Cost | Kill/keep rule.
7. **Alien-artifact compilation:** objective sentence, failure-cost asymmetry, an EV matrix (# | Family | Fit | I | C | E | Score | Decision), Rust type sketches, a guard table ("deterministic; evaluated in order; first match wins"), POs, an assumptions ledger (ID | Assumption | Class | Measured by | If false), fallbacks and galaxy-brain cards.
8. **Plan-ready material.** Crates, gates, risks, OPEN items and "Top six decisions for the owner".

B5 adds web checks and a pre-mortem: "It is 2029 and FrankenMining failed at Barrick. Why?"

**B7 is a disagreement register.** Its columns are DR | Topic | Positions | Decisive premise | Status and settlement | Plan effect. "A row is RESOLVED only when a lead check or a construction-free test decides it; otherwise it stays OPEN."

**Verbatim excerpt** (B3 §3.1, hypothesis H3a):

> **Falsifier.** On a synthetic-truth mine with calibrated ensembles, both hold: VSS_oos has a CI that includes 0; and (a)'s own P10–P90 (from its sensitivities) covers truth at nominal rates. … **Refuter-first (strongest case for a):** Published stochastic gains are mostly evaluated in-sample, on the same simulations. Simulations are unvalidated. With 30% compliance, plan precision beyond the execution noise floor is wasted. Deterministic MILP is certifiable and auditable. This is *partially accepted*: (a) remains mandatory as the baseline, because VSS is undefined without it.

**Galaxy-brain card format** (B3, verbatim):
```text
G1 lane_cutoff_with_stockpile
 Eq   g_m = h/((p−k)y);  g_h = (h + (f+F)/H)/((p−k)y);  F = δ·V
 Sub  p=$3,000/oz=$96.45/g, k=$6/oz, y=0.90 → (p−k)y=$86.63/g; h=$22/t; f=$60M/y; H=10 Mt/y; δ=8%; V=$2.0B → F=$160M/y
 Why  Early in life, the opportunity cost of time doubles the mill cut-off; the 0.25–0.51 g/t band is option inventory, not waste.
 Asm  Mill binds (else balancing cut-off); V iterated from the plan; grades are posterior means.
 Flip Recovery loss on the stockpile ≥27% (oxidation) or price −27% → parcel value ≤ placement cost → waste.
```
Guard-table row #1 (B3 §7.3): "Any E023 flag would be set, or a safety constraint would be priced | Refuse and route to a human. No card is emitted".

**For FrankenForestry.** `planning/brenner/` exists and is empty. Candidate pass questions: inventory under growth, harvest scheduling under growth and price uncertainty, carbon claims, wood-basket markets, and IAS 41 versus cost depletion. Keep the refuter-first paragraph, the forced third alternative, kill/keep rules on cheap tests, and the Eq/Sub/Why/Asm/Flip card; its Flip line is the habit most worth copying.

## 3. Idea-wizard and duel formats

**Appendix C: 30 → 5 → 15.** The criterion was "*obviously accretive and pragmatic for a Tier-One miner's top management*, not mathematical interest." All 30 ideas are listed, and every survivor is mapped to where it lives in the plan. Three of the best five, verbatim:

1. "**The registered forecast ledger (§10; BD-047–BD-049, BD-067–BD-068, BD-076).** Every forecast (resource tonnes and grade, plant recovery, guidance, capex) is frozen and hashed before the outcome and scored after. *Why it wins:* it is the only mechanism that turns "trust our model" into a track record a board, an auditor or a QP can check, and it costs almost nothing per forecast."
2. "**Reconciliation as joint state estimation (§20; BD-146–BD-162).** Mine-to-mill reconciliation is solved as a weighted, bilinear estimation over the material-flow graph, with identifiability analysis and gross-error tests, instead of ratio factors."
3. "**The public-lane mirror (§37 M0; BD-055–BD-076, BD-271).** Reproduce Barrick's own per-site disclosures from its own files, cite every cell, register every discrepancy and freeze forecasts. *Why:* it needs no data agreement, no site access and no integration, and it shows management something they recognize on day 90."

Ideas 4 and 5 are DecisionCards with flip margins and declared-estimator parity. The next ten run from the discrepancy register (#6) to the per-site F-factor registry (#15).

**The duel** (`DUELING_WIZARDS_REPORT.md`, round 7, 2026-10-29).
- **Agents.** Claude Code (Opus 5.5), Codex (GPT-6.1-Sol, xhigh) and Gemini (Gemini 4 Argon), run in NTM session `franken_mining--duel`.
- **Phases.**
  1. Study.
  2. 30 ideas each, keeping 5.
  3. Expand to 15.
  4. Six cross-scorings, each 0–1000.
  5. Reveal, reactions and rebuttals.
  6. Steelman each rival's first-ranked idea.
  7. Blind spots.
- **The ideate prompt** asks agents to "Come up with 30 ideas and then really think through each idea carefully … winnow that list down to your VERY best 5 ideas". Each idea must name:
  - the subsystems;
  - the user and workflow;
  - the first shippable slice;
  - a test (oracle, synthetic truth or public-filing reproduction);
  - what could kill it.
- **Scoring** is on smartness, usefulness, implementability, complexity versus advantage, and boundaries. "Be critical."

Claude's five at a glance (`WIZARD_IDEAS_CC.md`, verbatim):
1. "**Public Track Record.** Score the guidance, revisions, technical-report schedules and capex estimates the issuer has already published as pre-registered forecasts"
2. "**Proof-carrying discrepancies.** A consistency solver for published tables that is exact about rounding and emits Farkas certificates"
3. "**Spreadsheet Lifter.** Turn workbook formula graphs into typed, evidence-classed Claim DAGs"
4. "**Disclosure Lint.** Check every number in human- or agent-written prose against the Claim store"
5. "**Pilot Protocol Card.** A pre-registered pilot design and minimal data ask, built on a twin calibrated to public data"

**Outcomes.**
- **Consensus winners** (both rivals ≥700):

  | Idea | Mean score |
  |---|---:|
  | CC-02 Proof-carrying discrepancies | 892 |
  | COD-02 Rounding-aware contradiction finder | 852 |
  | CC-06 JV Mirror | 840 |
  | CC-04 Disclosure Lint | 810 |
  | CC-01 Public Track Record | 798 |
  | CC-10 Target Disclosure Auditor | 772 |
  | AGY-15 CounterfactualHindsightGuard | 755 |
  | COD-08 Forecast cohorts and outcome vintages | 718 |
  | CC-12 Comparability engine | 705 |

- **Killed.** AGY-08 CryptographicDataRoom (400 and 180), AGY-14 and AGY-03.
- **Meta-findings.**
  - Judge severity varied: Claude's mean score was 509, Codex 570, Gemini 767.
  - "Every consensus winner came back narrower and more testable than it went in."
  - All three #1 ideas concerned guidance: "securities filings are a timestamped forecast ledger that nobody, FrankenMining included, can backdate."

**Appendix K (round 7).**
- The R7 MOR checked 171 claims; 102 were VERIFIED.
- A reality check found the M0 slice running on an in-code stand-in workbook with a silent fallback. It emitted wrong Barrick figures, and 87 beads were closed within 12 seconds with one shared reason. The fix: refuse with FMINE-REF-502 naming all 18 files, plus a SHA-256 registry and a synthetic lane.
- K.4 adds eight B7 rules, among them "a finding is not a decision", "issuer reserve rows are assertions" and binding values to bytes and interpretation.
- K.5 adopts 20 capabilities (Capability / Subsystem and reader / First slice / Test / Kill or fallback / Bead). One is the live-dependency proof: "delete or blank each registered file; perturb each cited cell by one unit in its last place" (BD-338).

**For FrankenForestry.** Run the duel only after the plan has a first draft; its best output was narrowing ideas. The M0-slice lesson matters as much: a stand-in fixture that silently replaces real data is the failure the whole architecture exists to prevent.

## 4. Appendix E mathematics: what carries over

Key to the verdicts:
- **Direct:** reusable unchanged.
- **Adapted:** needs a forestry restatement.
- **No:** mining-specific.

| Method (Appendix E) | Forestry use | Verdict |
|---|---|---|
| Conditional bias; Krige's relation | Stand estimates versus harvest scale | Direct |
| Gy FSE | Chip and biomass sampling for moisture and bark; plot-design variance in its place for cruises | Adapted |
| WLS reconciliation, global χ² | Cruise → scale → mill reconciliation | Direct |
| F-factors | Cruise-to-cut, scale-to-mill, outturn | Adapted |
| Lane's cut-offs | Faustmann/LEV rotation; log-sort thresholds | Adapted |
| Pit closure / max-flow; Bienstock–Zuckerberg | Road-before-unit precedence in large LPs | Adapted |
| SAA gaps, VSS_oos | Stochastic harvest scheduling | Direct |
| Kuz-Ram, Swebrec, PPV; Bond work index; hoisting; NAPP/NPR; Mathews; B̄; heap percolation | — | No |
| Match factor, Little's law, queueing/max-plus | Loader–truck match; mill-yard dwell time; landing queues | Direct |
| P(PAG) expected-loss rule | Classify infested or salvage stands by expected loss | Adapted |
| PoF | Steep-slope stability | Adapted |
| Gutenberg–Richter | Heavy-tailed disturbance sizes, with the law fitted rather than assumed | Adapted |
| Discovery thinning; P(≥1) with the expectation outside | Pest and disease detection; parcel supply | Direct |
| Bayesian search update | Search after negative surveys | Direct |
| Good–Turing | Unseen species or pests in surveys | Adapted |
| Log score, CRPS, interval score IS_α = (u − l) + (2/α)(l − y)⁺ + (2/α)(y − u)⁺ | Forecast ledger (growth, price, harvest volume) | Direct |
| e-process alarm E_t ≥ 1/α; sequential PIT betting | Drift in cruisers, scales and models | Direct |
| EVSI | Re-cruise, LiDAR and check-scale decisions | Direct |
| CVaR_α = min_η{η + E[(L−η)⁺]/(1−α)} | Catastrophe-tail capital constraints | Direct |
| Staged option V = Σ p_s·max(0, V_s − K₂)/(1+r) − K₁ | Carbon projects, entitlements, harvest deferral | Direct |
| LMDI | Margin waterfalls | Direct |
| GEO | Product-equivalent tons with a named price basis | Adapted |
| Troy-ounce constant | Lesson: log-rule conversions vary with log size, so they are not constants | Adapted |
| Multi-support kriging; physical-space regularization | Fusing plot, LiDAR and stand-level data | Adapted |
| FoS sensitivity | Road and harvest-unit stability | Adapted |
| Two-sided windows; curvature correction | Mill specifications; non-linear diameter pricing | Direct |
| Tanks-in-series RTD | Log-yard, kiln and chip-pile lags | Adapted |

Appendix D's EV matrix adds direct carry-overs: beta-binomial anti-Goodhart audits (20.0), Merkle/MMR (8.3), LP duality (6.3), submodular selection of plots and sensors (6.0), real options (5.3), point processes for tree pattern and ignitions (3.0), and gated stochastic programming (3.0). Repeat mining's rejections: Gittins (0.7), credal sets (1.3) and pixel ML as authority (1.0).

**Gaps the forestry compendium must add** (none of these are in Appendix E):
- growth-and-yield and stand-dynamics models;
- Faustmann/LEV in full;
- Model I/II scheduling with adjacency;
- fire-spread and catastrophe models;
- carbon baseline, leakage and buffer arithmetic;
- hedonic stumpage-price models;
- spatial competition for wood baskets.

## 5. Where forestry breaks the mining template

1. **Biology grows.** Put the growth model in the `BeliefSpec`; treat growth as an unobserved flow, never a plug.
2. **Inventory is renewable.** Ingrowth and regeneration are first-class; the growth-drain ratio replaces reserve replacement.
3. **Horizons run decades.** The calibration gap grows, so the forecast ledger also needs short-horizon quantities (remeasurement, scale outcomes, prices).
4. **Markets are local wood baskets.** Haul distance bounds the market, and one mill opening or closing moves stumpage.
5. **Carbon is counterfactual.** Apply the three-numbers rule; software never asserts additionality.
6. **Fire, pest and storm losses are correlated.** Use joint catastrophe draws, treat salvage as a time-critical decision, escalate Indeterminate.
7. **Small-landowner supply.** Willingness to sell is a thinning term with elicitation and privacy; a single-owner mine has no analogue.

## 6. Top 25 transferable design moves for forestry (ranked)

1. **Reconciliation as joint state estimation** over cruise → harvester → deck → scale → mill, closing a growth-drain balance. Bias posteriors replace multipliers, and an identifiability refusal names the separating measurement (§20).
2. **A forest inventory belief ledger.** Evidence plus recipes is the authority; stand tables are receipted projections; forester-signed L1 is never edited by software; the growth model sits inside the spec (§13).
3. **The registered forecast ledger.** Freeze growth, volume, price and recovery forecasts before their outcomes; score them with proper rules (§10; Appendix C #1).
4. **DecisionCards** with "do nothing" and "buy information first", flip conditions, EVSI with an Indeterminate status, weakest colour and no authorization field (§22).
5. **Hard-wired false flags.** Proposed forestry flags: `inventory_disclosure_claim`, `execution_authorized`, `certification_conformance_claim` and `carbon_verification_claim`. Foresters, auditors and verifiers sign (INV-002).
6. **Typed refusals** `{code, what, fix}` with stable codes, in place of clamps or silent defaults (§0.3).
7. **A three-gap `PlanCertificate`** for harvest schedules. "Optimal" is banned without a verified bound, and VSS is measured only out of sample (§15).
8. **Method = measurand.** Log rules, weight bases and volume units never merge without a size-dependent `MeasurandMapping` (§12).
9. **Validity-boxed, layered cards** for growth-and-yield, taper and mill recovery, refused outside the box (§13 L3, §17).
10. **`RequirementSet` / `EsCommitment` evidence-state maps** for certification, BMPs, easements, HCPs and carbon protocols. Never "compliant" (§18).
11. **A shared `ScenarioIndex` with common random numbers.** Price per wood basket, rates, carbon, catastrophe and growth draws are shared by every module (§23.4; GB-12).
12. **A per-share `CapitalProgram`.** CVaR on joint draws, selection-frequency fragility and a published KPI price list with a Goodhart alarm (§23).
13. **Visible reference-class priors** on every capital and acquisition candidate. G-CAP-A refuses without them.
14. **Three-valued triggers.** A silent station or trap network is `Indeterminate`, and Indeterminate escalates like Triggered (§14, §18).
15. **Typed absence classes and detection-thinned likelihoods** for pest and disease surveys and for landowner supply (§11).
16. **Bitemporal "as known at" queries,** with retrospective cards under a no-hindsight rule for acquisitions and harvest reviews (§22.6).
17. **One metric function per KPI with a `rules_version`,** plus exact LMDI waterfalls for margin per ton (§21.6).
18. **The FA bridge.** Monthly summaries, the idempotency-key grammar, the posting-slot automaton, and named policy objects for IAS 41 judgments (§21.3).
19. **A twin of record, not of control,** over contractor operations, with telematics and vendor predictions scored as registered forecasts (§16).
20. **Hard constraints never priced.** Safety, SMZ buffers and green-up rules are guard #1, and the first match wins (G-PUSH-1).
21. **Synthetic-truth forests and an offline verifier,** with interval-coverage gates and kill bands, as in GATE-TOUCH-02 (Testpit).
22. **Integrity monitors** for tick-and-flick and dispersion collapse, on cruise tallies, audit forms and inspections (§12.4, §19.5).
23. **Store once, render many.** One inventory and carbon register with a pure renderer per audience and protocol; human acts are typed records (§24).
24. **A public-lane mirror** of listed timberland issuers' disclosures, with a live-dependency proof and a discrepancy register. Its value depends on how much stand-level data forestry issuers publish, which R2 has not checked (§21.6; K.5).
25. **Dual-basis MNPI and venture walls** compiled into queries for acquisitions, JVs and fund mandates (§11.7; Appendix C #12).

**Runners-up:** regenerate-don't-store, residence-time kernels, expected-loss classification, compliance kernels, the three-numbers rule for carbon, and the Brenner/duel process itself.
