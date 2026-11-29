<!-- R3 extract 'P3C' from plan_after_R2.md (sha256 0a62a4162c994679); 1060 lines. The §42 bead table is not included: read planning/beads/beads.tsv. -->

## 21. Disturbance and risk

### 21.1 What it owns and decisions served

**Owns (DESIGN).** The disturbance path of every sealed world and every Shadow or Real risk claim: event set,
calibration and confirmation generator; stand damage and the physics contrast lane; typed survey absence; salvage and
transmission kernels; insurance terms and loss measurands. Home: `fforest-hazard` (spine §S9). M2 ships `eventset`,
`damage` and `survey` with the UU tail and joint CVaR; `contrast`, `insure`, transmission kernels and salvage epochs
follow at M3. Before M2 the gym runs an age-only hazard (KA-2), and the M0–M6 wedge has no catastrophe
layer (H-B5-B).

**Decisions served** (owner scope §19, `deep_research_prompt.md:139–143`): fuel treatment and prescribed fire;
age-class and geographic diversification; salvage timing, contracts and degrade deadlines; insurance versus retention;
catastrophe liquidity; road and outlet redundancy; and the risk requirements that gate promotion (§27). Effects on
timber, access, contractors, mills, customers and later supply stay separate channels (E216; §21.5), never one
"loss" number.

**Sources** (coverage, licences and caveats: App. E.2–E.5): MTBS, LCMS v2025-11, CanLaD v1.1, IDS with survey
extent, HURDAT2, Storm Events, WRC burn probability (FSim) and LANDFIRE LF 2025.

**Tail arithmetic** (DERIVATION; illustrative rates, not a measured ownership;
`planning/brenner/deliverables/scripts/b6_risk_probe.py`, sections P§n; X6 A-01 verified). **Independence.** FS-1 is
449,651 pixels of 30 m. Independent pixels at 0.005/yr give P(annual burn ≥ 5%) ≤ 10^−13,897. The same area arriving
as 5,000-ac fires gives 0.0952 (P§2). **The record.** From 41 landscape-years, the 90% interval for annual-loss q95
runs from X₍₃₇₎ past the record (P§3). A 1%/yr event appears at least once with P = 1 − 0.99⁴¹ = 0.338. **The mean.**
At 1%/yr, 0.99³⁰ = 74% of 30-year episodes have no major event (P§10). **Correlation.** Five regions at ρ =
0.3 give n_eff = 5/(1 + 4 × 0.3) = 2.27 (P§8). Disturbance-product release lags (LANDFIRE, NBAC, MTBS) are P2
§10.4's.

### 21.2 Verdicts on method

In §21.3's *Rejected:* lines. Mining's risk machinery (H-B6-A) is only substrate: triggers, PoF form, A0–A4.

### 21.3 Decisions

- **ADR-RISK-01 — History calibrates; a fitted clustered generator confirms.** Confirmation worlds come from a fitted
  multi-hazard generator with held-out region and event lineage. *Why:* a 30-year episode drawn from 41 years uses
  21.5 distinct years (P§4), so ten discovery episodes see 1 − (1 − 21.5/41)¹⁰ = 99.94% of the record (X6 E-01), which
  breaks freshness (INV-GYM-6; ADJ X1 #5). *Rejected:* a raw historical bootstrap as the generator (H-B6-D), for
  that reason; incumbent products as per-stand rates (H-B6-B), kept as CAL/VAL marginals.
- **ADR-RISK-02 — One common window, 2–3-year blocks.** Joint draws use 1984–2025 landscape-years only, as contiguous
  2- or 3-year blocks. Pre-1984 HURDAT2 informs only the hurricane marginal prior. *Why:* single years scramble
  drought → beetle → salvage lags (E216), and splicing 175 track years onto about 41 raster years severs the joint
  index (X6 E-01). *Rejected:* independent per-stand loss draws (IW-08), which keep the marginals and drop the
  dependence that makes the tail (refused, 123).
- **ADR-RISK-03 — Every tail carries UU.** A loss claim beyond the record maximum carries `ReferenceClass{ε}` (a
  REFCLASS row) or a `FlipMargin` (E023). *Why:* the 42-year record (41 for LCMS and CanLaD) gives q95 no
  distribution-free upper bound: even for independent years its maximum covers q95 with only 1 − 0.95⁴² = 0.884
  (0.878 at 41), and 59 years is the minimum (1 − 0.95⁵⁹ = 0.952). *Rejected:* a point return level from a fitted
  tail, whose shape the record cannot pin.
- **ADR-RISK-04 — Physics enters only as bounded contrasts.** Rothermel, Van Wagner and windthrow mechanics yield
  paired A-versus-B `ResponseModifier`s on one draw, `Estimated` at best. *Why:* ignitions, weather and the record
  drive frequency, and fuels are "calibrated, not measured" (R6 §1.3). A gameable physics hazard would repeat E090.
  *Rejected:* bottom-up physics as the generator (H-B6-C).
- **ADR-RISK-05 — Canopy wind lives downstream,** as a log-law profile u(z) = (u*/κ) ln((z − d)/z0) above the
  canopy, κ = 0.41, with d = 0.67h and z0 = 0.10h from each stand's §14 top height h, so thinning and growth move
  the profile [U: per-cover ratios are X6 A-05's ask]. *Why:* fs-atmo caps z0 at 1.0 m
  (`frankensim/crates/fs-atmo/src/lib.rs:49`, enforced at `:108–112`; `93cb0d8678`), and any stand above 10 m
  exceeds it (ADJ X2): FS-1's 15–25 m loblolly has z0 = 1.5–2.5 m. *Rejected:* fixed d ≈ 16–38 m and z0 ≈ 2.5–5 m,
  which fit 25–55 m canopies and ignore thinning.
- **ADR-RISK-06 — Absence is typed and decays.** A survey negative updates belief only inside its extent and season.
  It enters as A2 and decays to A1 after one season by default, because pests spread (B6 §3.1; R2 §1.1(g)).
  *Rejected:* "no polygon" read as no damage (E270).
- **ADR-RISK-07 — Transmission is a registered assumption until scored.** These kernels are versioned and `Assumed`,
  with flip margins: disturbance → market (glut, then shortage), → contractors, → access and mills, and → insurance
  capacity; default intervals are OPEN-RISK-6. *Why:* no calibrated free estimate exists, and Southern stumpage
  cannot power a claim inside 24 months (ADJ X4; PM-6). *Rejected:* kernels fitted to the record, which has too few
  events per channel; omitting transmission, which is how a catastrophe reaches cash (E216).
- **ADR-RISK-08 — Insurance exists only as declared scenarios.** Terms are Contract claims. Premium and capacity are
  `Assumed`, with flip margins. *Why:* "exclusions, limits and deductibles frequently make retention of material risk
  unavoidable" (report:199), and no free premium data were found (B6 §3.7). *Rejected:* a fitted premium model,
  and loss treated as fully transferred.
- **ADR-RISK-09 — Promotion is decided on joint-draw tails:** CVaR₀.₉₀ and P(breach of a declared loss threshold) over
  the sealed tail family (B6 §6.6). *Why:* 74% of episodes are eventless, so mean returns reward skipping mitigation.
  *Rejected:* mean return, for that reason.
- **ADR-RISK-10 — Salvage is a timed decision.** A disturbance opens an `Event` epoch (§27) whose degrade deadlines
  (stain, insects, char) are §17's `DegradeRule` curves. Salvage work orders and destinations are prepared effects
  (§24; IW-08). *Why:* salvage value falls by days held, so timing is the decision. *Rejected:* salvage as an
  automatic post-event harvest.

### 21.4 The backbone and the confirmation generator

**Calibration and discovery lane (DESIGN).** **Records.** §21.1's sources on 1984–2025 (42 years), in the pyrome or
ecoregion section containing the ownership (ADJ X6). LCMS and CanLaD start in 1985, so their 1984 cells are A0.
**Blocks** (DERIVATION). 42 years give 41 moving 2-year or 40 moving 3-year blocks (21 or 14 non-overlapping). Both
lengths run, and a ranking that flips between them is flagged `block-sensitive`. **Uses.** The lane fits the
generator. It also builds obfuscated discovery fixtures, each with an unobfuscated twin for the
`memorization-sensitive` detector (H-B3-G). **CAL/VAL.** Products are CAL/VAL only. Mean annual burned fraction per
region must sit inside the WRC/MTBS band, and NIDRM is a prior, never an observation (H-B6-B).

**Confirmation generator** (`ClusteredHazardGenerator`). Parts: occurrence per hazard × region, with
multi-year persistence; a body-fitted size law spliced at a registered threshold to a tail family under UU beyond the
record maximum (a generalized Pareto with shape ξ in the UuTerm is one member, not the only one); footprints placed by
matched class: region, cover, Landbase terrain class and, for windthrow, §13 edge bearings (`Adjacency.bearing_ddeg`)
facing the storm track, new harvest edges included; a block-fitted copula for cross-hazard, cross-region and lagged
dependence (hurricane at t → stain and beetle at t+1 and t+2; drought → beetle); an optional `TrendFamily{k}`, and
held-out lineage that only scores fidelity (ADJ X1 #5). Marginals are `ModelledCalibrated` only where
GATE-RISK-BACKBONE-01 passes. Dependence fitted on 14–21 blocks carries a `FlipMargin`, and beyond-record mass is
`Assumed`.

**For §27.** `HazardShift` (P4 §27.4's `MisspecKind::DisturbanceRegime` payload) is `HeavierFireSizeTail`,
`TrendFamily{k}`, `CrossRegionCorrelation{ρ}`, `SalvageMarketShock`, `SurveyCollapse` or `IndependentDraws`, which
keeps the marginals and drops dependence (the IW-08 falsifier). **Detectors:** `tail-sensitive`, `modifier-sensitive`,
`block-sensitive`, and `absence-exploit`. The last catches harvest in, or skipped treatment of, A0 cells (P4 PX-16,
from B3 PX-7).

### 21.5 Damage, contrasts, absence, salvage and insurance

**Damage** (`damage`, a pure kernel; INV-P5). Fire severity kills through bark thickness and crown scorch. Wind breaks
or uproots through anchorage and green MOR. Insects kill. Drought modifies growth and mortality hazards and is never
an event. The kernel writes `PackedDamage` and tpa through P3A's `StandView` and returns a `StepWitness`, so §27's
F-11 balance closes across disturbances (INV-RISK-5). Output is `ModelledUncalibrated` until scored against FIA
remeasured mortality (B6 §3.7). Bark thickness, green MOR, a wood pyrolysis and char-rate card, and fuel particle
constants are FrankenSim card asks owned by §32. Until they land, they are `Assumed` (E158; E164; B6:312).

**Contrast lane** (`contrast`; ships at M3 only if KILL-RISK-PHYS does not fire). Rothermel surface spread and Van
Wagner crown initiation run on LANDFIRE FBFM40 and canopy fuels, with downstream canopy wind. Windthrow uses turning
moment against anchorage. The output is paired `ResponseModifier`s only. Spread stays downstream until FrankenSim's
Component contract reaches v1 (OPEN-RISK-4).

**Absence** (`survey`). §7's A0–A4 gain an `EffortRecord` (extent, season, agent, detection probability q) and a
per-agent `DecayLaw`. IDS without its extent layer is A0. Post-2024 IDS negatives are A1 unless the extent is ingested
(E270). FS-1 aerial negatives are A1 (OPEN-RISK-3). Drought-versus-insect attribution is refused (P2's 104), naming
the separating measurement.

**Salvage and transmission.** Each E216 effect has one home. Timber destroyed is `damage`; stain and insect degrade
is §17's `DegradeRule`. The rest are `TransmissionKernel` channels: roads flooded → `Access` (§17); mills and
utilities idled → `Mill` (§18); salvage surge, depressed stumpage and the later supply cut → lagged `Market` (§19);
contractor capacity → `Contractor` (§17); insurance capacity → `Insurance` (`CapacityPath`). Each kernel is
`Assumed`, with lag and effect intervals (OPEN-RISK-6) and a flip margin. It becomes `ModelledCalibrated` only after
an event-window test on a resolving stream (TTPT for Southern stumpage; ADJ X3 #3), which PM-6 puts past M4.

**Insurance** (`insure`). **Terms.** Deductible, limit, exclusions and coinsurance are Contract claims. **Losses.**
Economic loss (World), policy-eligible loss (Contract) and recovery (a World receivable) form a `LossTriple`, which is
never netted (FM BD-354). **Price and capacity.** Premium and capacity follow a catastrophe-correlated `CapacityPath`,
`Assumed` with a flip margin (OPEN-RISK-5): the class is computed (INV-CLAIM-3), so a verb that needs it calibrated
refuses P2's 213. **Retention.** Self-insurance is a retention policy, evaluated on the same draws. Write-offs and
recoveries go to §25.

**Correlated losses and resilience.** Portfolio quantiles and CVaR come only from joint draws on P4 §27.4's
`ScenarioIndex`, and they are `NonAdditive`. Diversification, fuel treatment, robust roads, multiple outlets,
catastrophe liquidity and prearranged salvage contractors (report:198–199) are policies. Each is valued by the paired
change in CVaR₀.₉₀ and breach probability on the same draws, net of its cost.

### 21.6 Types and interfaces (DESIGN)

```rust
// DESIGN — fforest-hazard. All persisted; EventSetManifest is FMT-EVENTSET-1. M3: TransmissionKernel onward.
pub enum HazardKind { Fire, Wind(WindKind /* Hurricane | Convective | Derecho */), Ice, Insect(AgentId),
                      Disease(AgentId), Drought /* modifier, never an event */, Flood }
pub struct EventSetManifest { window: YearRange /* 1984..=2025 */, block_years: u8 /* 2 | 3 */,
    region: AnalysisRegionId, sources: Vec<SourcePin>, held_out: Vec<LineageKey> /* never used to fit */,
    absent: Vec<(SourceId, Year, AbsenceClass)> /* e.g. LCMS 1984 = A0 */, digest: Digest }
pub struct DisturbanceEvent { id: EventId, kind: HazardKind, footprint: FootprintRef, intensity: IntensityField,
    valid: TimeInterval, source: EventSource /* Backbone{block} | Generator{draw} | Tail{refclass} | Trend */,
    placement: PlacementMatch /* region, cover, terrain, edge bearing */, lagged_from: Option<EventId> }
pub struct DisturbancePath { id: DisturbancePathId, events: Vec<DisturbanceEvent>, generator: Digest } // one draw
pub struct ClusteredHazardGenerator {  // confirmation worlds only (ADR-RISK-01)
    occurrence: Vec<OccurrenceProcess> /* hazard x region, persistent */, size: Vec<SizeLaw> /* tail family: UU */,
    dependence: CopulaSpec /* fitted on blocks or declared */, trend: Option<TrendFamilyId>, fitted_on: Digest }
pub struct ResponseModifier { treatment: TreatmentKind, hazard: HazardKind, form: Relative, effect: Interval,
    evidence: EvidenceClass /* <= Estimated */, benchmark: Option<BenchmarkCaseId> }
pub struct EffortRecord { survey: SurveyId, extent: FootprintRef, season: TimeInterval, agent: AgentId,
    q_detect: Option<Prob>, decay: DecayLaw /* OPEN-RISK-2 */ }
pub struct TransmissionKernel { id: KernelId, from: HazardKind,
    to: Channel /* Market | Contractor | Access | Mill | Insurance */, lag: Interval, effect: Interval,
    evidence: EvidenceClass /* Assumed until scored */, uu: UuTerm }
pub struct InsuranceTerms { policy: PolicyRef, deductible: Money, limit: Money, exclusions: Vec<Exclusion>,
    coinsurance: Ratio, version: TermsVersion }                               // Contract
pub struct LossTriple { economic: ClaimRef /* World */, policy_eligible: ClaimRef /* Contract */,
    recovery: ClaimRef /* World receivable */ }                              // never netted
pub struct CapacityPath { id: CapacityPathId, by_year: Vec<(u16, Interval /* premium rate */, Interval /* limit */)>,
    after_loss: Interval /* premium multiplier the year after a breach */, flip: FlipMargin } // Assumed, OPEN-RISK-5
pub fn damage(ctl: &KernelCtl, s: &mut StandView<'_>, ev: &DisturbanceEvent)    // P3A §14's slab view
    -> Result<(DamageClaim, StepWitness), Refusal>;   // DamageClaim: salvageable, unrecoverable, consumed
```

Joint draws share P4 §27.4's `ScenarioIndex`. RNG keys derive from event id, family, member, entity and occurrence
(ADJ X1 #8).

### 21.7 Invariants, guards and refusals

- **INV-RISK-1.** Confirmation clusters come only from the fitted generator. No raw block or `held_out` event-year
  appears in a confirmation lineage (exact digest scan in GATE-RISK-ABS-01's M2 suite).
- **INV-RISK-2.** Each joint draw uses one block index on the common window. No world presents events from different
  historical years as co-occurring.
- **INV-RISK-3.** A decision-facing loss claim beyond the record maximum carries exactly one UuTerm (E023).
- **INV-RISK-4.** A survey negative changes belief only inside its extent and season, and only above q_min.
- **INV-RISK-5.** Every `damage` call returns a `StepWitness` (INV-GROW-2): killed live volume is mortality, and the
  `DamageClaim`'s salvageable, unrecoverable and consumed parts sum to it within the 10⁻⁶ relative residual (a
  residual is P3A's 701).

| Code | Guard | Name | Exit | `fix_cmd` / `fix_hint` |
|---|---|---|---|---|
| FFOREST-REF-123 | G-RISK-2 | TailFromMarginals | 3 | `fforest risk cvar --world <w>` / joint draws only |
| FFOREST-REF-127 | G-RISK-6 | PlacementOutsideMatchedClass | 3 | `fforest risk placement show <event>` |
| FFOREST-REF-402 | G-RISK-5 | ContrastOnly | 3 | `fforest risk contrast --treatment <a> --vs <b> --draw <d>` |
| FFOREST-REF-403 | G-RISK-4 | StaleHazardLandscape | 6 | `fforest risk vintage show --unit <u>` |
| P2 490 | G-RISK-7 | UnbudgetedUnknowns | 3 | null / attach a REFCLASS row or a flip margin |
| P2 122 | G-RISK-3 | AbsenceNotEvidence | 3 | `fforest risk absence show --agent <a> --unit <u>` |
| P2 491 | G-RISK-1 | NoClaimWording | 3 | null / render the hazard claim with its state |

Guard triggers are in PART-REGISTERS.

### 21.8 Verbs and agent view

**Verbs.** `fforest risk eventset build --region R --window 1984-2025 --block 2|3`; `fforest risk eventset show
<digest>` (blocks, A0 cells, held-out lineage keys but not content). `fforest risk generator fit --manifest
<digest>` (fidelity versus GATE-RISK-BACKBONE-01); `fforest risk contrast --treatment A --vs B --draw D`. `fforest
risk absence show --agent X --unit U`; `fforest risk placement show <event>`; `fforest risk vintage show --unit
U`; `fforest risk cvar --world W --alpha 0.90 --threshold <claim>`. `fforest risk insurance scenario --terms T
--retention R` (T an `InsuranceTerms` claim, R a retention policy); `fforest risk transmission show <kernel>`.

**Agent view.** Refusals 123, 402 and P2's 490 teach the joint, contrast and UU paths, and their `next_actions` name
the verb. **May:** build
discovery fixtures, fit generators, query risk, and prepare salvage effects. **May not:** open sealed truth, read
held-out content, or set a kernel's evidence class (it is computed).

### 21.9 Gates, kills and bets

| Gate | Pass condition | Arithmetic or basis | When |
|---|---|---|---|
| GATE-RISK-TAIL-01 | G-RISK-2 refuses 100% of ≥ 50 planted marginal-sum requests | 0/50 bounds misses < 5.8% | M2 |
| GATE-RISK-BACKBONE-01 | k means and lag covariances, each in a (1 − 0.05/k) block CI | P ≥ 0.95 at spec | M2 |
| GATE-RISK-ABS-01 | 0 updates outside extent; A0/A1 → `not_observable`; ≥ 200 cells | 0/200 bounds < 1.5% | M2 |

- **Bounds** (App. D.6). Zero-failure gates test deterministic guards: a correct one passes with P = 1, and one
  missing at 1 − 0.05^(1/n) passes with 0.05.
- **GATE-RISK-BACKBONE-01.** Its k checks (region × hazard means; lag-1 and lag-2 cross-hazard covariances) are
  registered at level 1 − 0.05/k each, so a generator at spec passes all with P ≥ 0.95 under any dependence; at k =
  6 a value 4.3 block SEs off fails with P ≥ 0.95 (normal approximation). Tails are lower bounds.
- **KILL-RISK-PHYS** (ADJ X6). A 41-case benchmark table is registered before code. Each case holds a treatment
  pair, hazard, outcome measurand, interval and source (a citation, or an `Elicited` record from a named specialist);
  a case is unambiguous when its interval excludes zero. The risk maintainer curates it by M2, and fewer than 41
  cases means the fallback. The lane survives only with 0 unambiguous sign inversions and ≥ 34 of 41 in band: an
  in-band rate of 0.9 passes with P = 0.952 and 0.7 with 0.046. *Fallback:* elicited or literature
  `ResponseModifier`s only; `contrast` does not ship.
- **KILL-RISK-BACKBONE** (ADJ X6). Fires when the analysis region has fewer than 10 landscape-years on 1984–2025 with
  damage ≥ 1% of its area. *Fallback:* a declared dependence family, run as a misspecification class with a flip
  margin, while the backbone keeps marginal CAL only.
- **BET-RISK-1** (from BET-B6-1; M3). Backbone calibration, tail UU and bounded modifiers survive widening by one
  class. *Falsifier:* in > 50% of ≥ 20 planted cases, a base-world winner loses to status quo with one class added.
- **BET-RISK-2** (IW-08; M3). Correlation changes decisions. *Falsifier:* `IndependentDraws` gives the same ranking,
  and a CVaR₀.₉₀ within a pre-registered tolerance, on FS-1 and FS-3. If it does, the copula is dropped.

### 21.10 OPEN

| OPEN | Question | Owner | Deadline | Fail-closed default |
|---|---|---|---|---|
| OPEN-RISK-1 | damaging landscape-years per region, incl. BC | hazard maint. | M1 | KILL-RISK-BACKBONE fallback |
| OPEN-RISK-2 | alias of P2 OPEN-CLAIM-1: negative decay per agent | hazard maint. | M2 | A2 → A1 after one season |
| OPEN-RISK-3 | Southern Region aerial surveys 2024–2026 [U] | data lane (§33) | M2 | FS-1 aerial negatives = A1 |
| OPEN-RISK-4 | upstream home for a wildland spread law | owner + FrankenSim | M3 | downstream `contrast` only |
| OPEN-RISK-5 | insurance premium and capacity data (none free) | risk maint. | M3 | `Assumed` scenarios only |
| OPEN-RISK-6 | lag and effect intervals per transmission channel | risk maint. | M3 | unscored; flip margin shown |

### 21.11 What it does not claim

No absolute stand-level burn, blowdown or mortality probability under novel treatment or climate; no beyond-record
return period; no pest absence without a sensitive survey; no drought-versus-insect attribution; no insurance price,
capacity or claim; no transmission calibrated before its test; no "fire-safe", "low risk" or "resilient" label.

## 22. Carbon and ecosystem markets

### 22.1 What it owns and decisions served

**Owns (DESIGN).** `fforest-carbon` (M3 unlock) holds: carbon projects and their typed claims, and edition-pinned
protocol renderers; the reversal and buffer ledger, and the sealed-branch integrity-gap hook; the rights-bundle
compatibility model shared with §20, and non-timber income streams as typed claims. Before M3 the wedge has no carbon
(H-B5-B), and a carbon leaf renders `unknown` ("carbon not modelled before M3").

**Decisions served** (owner scope §20, `deep_research_prompt.md:145–150`): enrolment and protocol; rotation extension
and harvest restrictions; buffer and reversal exposure; easement sale or donation; recreation, hunting, mineral,
water, mitigation, solar, wind and tower leases; which streams coexist; and whether a pipeline is evidenced. HBU land
sales stay in §20.

**Facts.** **CAR v5.1 and v5.0.** CAR U.S. Forest Protocol Version 5.1 was adopted 2023-07-20 and is open for
submission; MOR AUD02 fetched and hashed its PDF and found no later edition (ADJ X6; AUD02-C098). v5.0 (2019) sets
100-year permanence and treats QR_y < 0 as a reversal "regardless of the cause". Its buffer comes from the Table A.11
risk ratings (3% default for "other catastrophic events"), and it multiplies the long-lived wood-product change by
80%, assuming a 0.2 t market response (B6 §3.5). X6 A-11 verified the Eq. 6.1 factor and the Table A.11 structure.
Whether v5.1 keeps them is [U] (OPEN-CARB-1). **Rights.** CAR, ACR and Verra documents are copyrighted (E282); FSC
search is beta and SFI hard to export; Verra's new registry (2026-07-27) has no bulk export (R6 §1.11). **Baselines.**
Matched-control baselines (VM0045) use FIA control plots [U] (B6 §3.5). Badgley et al. (Global Change Biology
28(4):1433–1445) report over-crediting from regional common-practice baselines plus adverse selection of
above-average stocks (abstract only; figure [U], P03). **FS-1 rotation extension of 5–15 years** (C039:
stylized; prices [S]; no leakage or reversals). Break-even is $4.7–21.5/tCO2e gross, or $9–28 after a 20% buffer
and $3/ac/yr cost. Net is −$1.5 to −$34/ac/yr at $7.75, and −$17 to +$10.6/ac/yr at
$18.25. The sign flips with price and baseline. **Valuation rule.** Value = NPV_carbon,net − NPV_foregone timber −
NPV_option cost, never gross $/credit (report:203–206). Land is worth the "highest net present value among compatible
right bundles" (report:201).

### 22.2 Verdicts on method

In §22.3's *Rejected:* lines.

### 22.3 Decisions

- **ADR-CARB-01 — Three measurand families.** Stocks and stock changes are World. Credits, buffer contribution and
  leakage deduction are Contract: `f_rule@edition(World inputs, attested Category inputs)`. Baseline, additionality
  and true leakage are Counterfactual. A human-act Category input caps evidence at its own (NL-3). *Why:* a protocol
  number must not become a climate fact (H-B6-E). *Rejected:* one carbon figure per project.
- **ADR-CARB-02 — Renderer determinism is not claim evidence.** `DeterminismClass::Exact` describes the transform.
  EvidenceClass and CalibrationFlag come from the weakest input (NL-1, NL-2; E022), so a credit on a modelled 100-year
  baseline is `Assumed` and `NotCalibratable` (X6 E-02). *Why:* exact arithmetic on an assumed input stays assumed.
  *Rejected:* calculator output as evidence (H-B6-B).
- **ADR-CARB-03 — The first renderer is `car_fpp_v5_1`.** AUD02 recorded its URL and PDF SHA-256 (S7); M3 commits that
  pin. `car_fpp_v5_0` is only an edition-change fixture (ADJ X6). Only hash and locator are committed (E282). *Why:*
  v5.1 is CAR's current edition, and a pinned hash makes an edition change a new row. *Rejected:* ACR, VM0045 or WA
  first, whose texts are unread (OPEN-CARB-2).
- **ADR-CARB-04 — Counterfactuals live only in sealed paired branches.** `branch(world, at, intervention)` uses the
  same ScenarioIndex draw, and only the harness opens both arms (§27; `flife branch`, E099). Integrity gap = credits
  issued − paired-branch additional tonnes. True leakage runs through §19's wood basket, against the rule's constant.
  Both are reported, and neither is rewarded. *Why:* a real baseline is unobservable (401), and only a sealed world
  holds both arms. *Rejected:* a matched-control baseline (VM0045) as truth; it is a `Derived` estimate with
  structural UU (B6 §3.5).
- **ADR-CARB-05 — Two triples, never reconciled** (FM plan :3606–3609). Credit triple: World stock change, Contract
  credits, and Counterfactual additional tonnes (sealed only). Reversal triple: Contract buffer, the §21 stochastic
  reversal estimate, and the §25 accounting provision. *Why:* each member answers a different question.
  *Rejected:* one reconciled carbon balance (128).
- **ADR-CARB-06 — Rights bundles.** A parcel is a bundle of rights with a registered compatibility matrix. Value is
  the highest NPV among compatible bundles, and §20's HBU economics share the matrix (X6:96). *Why:* exclusive
  "headline optionality" is a named weak model (report:785). *Rejected:* additive stacking (124; IW-10).
- **ADR-CARB-07 — Income classes.** Every non-timber stream is `Recurring`, `Optional` or `FiniteMonetization` (owner
  scope §20), as a Contract claim on World inputs. An unsigned or undated pipeline item is an `Assertion`. *Why:* a
  finite sale must not read as recurring income (§25 QoE class 2). *Rejected:* one "other income" line.
- **ADR-CARB-08 — Enrolment and easements are R3 actions,** with per-effect human authority (dual where the class
  requires it) (B7 T5; a one-owner deployment has no dual classes, OPEN-AUTH-8). *Why:* commitments run for decades.
  *Rejected:* release under a standing mandate.
- **ADR-CARB-09 — The reversal class is a determination.** Sealed worlds classify reversals from their true cause. In
  reality the class is a registry act, and the system shows only the candidate cause and its evidence (OPEN-CARB-3).
  *Why:* the class decides who pays (buffer or operator), and the registry decides it. *Rejected:* a modelled class.

### 22.4 Renderers, ledger and sealed-branch sizing

**Protocol registry** (`registries/protocols.toml`, FMT-PROTOCOL-1; a §29.4 registry). Rows hold id, issuer, edition,
adoption date, locator URL, SHA-256 and a status of `Pinned`, `Fixture` or `Unregistered`. **First rows:**
`car_fpp_v5_1` (pinned at M3) and `car_fpp_v5_0` (fixture). **Later rows,** each [U] until pinned: ACR IFM; CARB's
U.S. Forest Projects Protocol 2015 (R6 §1.11); VM0045; BC protocols; and Washington Ecology's forest offset protocol
(chapter 173-446 WAC; adopted 2026-06-16, effective 2026-07-17; WSR 26-03-095), which replaces Ecology's CARB 2015
protocol and draws on CAR v5.1; it stays `Unregistered` until read (OPEN-CARB-2). **Known answers** come from the
protocol equations via a reviewer who did not write the renderer (E042).

**Carbon ledger.** **Pools.** Pools are kept per stand and project, with transfers to wood products and emissions. A
pool residual is P2's 101 (exit 8): every flow derives from §14 growth, §21 damage and the volume ledger's harvest,
so a residual is a failed verification (an unbooked harvest is P3A's 711; a plot stock that disagrees with the flows
is P2's 215). **Stocks.** Stocks from plots plus allometry are `ModelledCalibrated` at best. Each carries its
allometry edition (FIA's NSVB since September 2023, or the older component-ratio method; ADR-GROW-10): stocks of two
editions never difference (P2's 113), and a protocol-prescribed edition wins [U]. **Reversals.**
These are kept per vintage block: from §21 draws in sealed worlds, and from observed stock declines in reality. Each
block carries its buffer contribution and an avoidable-reversal exposure: under CAR v5.0 the Reserve retires buffer
credits for an unavoidable reversal, but the operator surrenders credits for an avoidable one, harvest and
growth-model overestimation included (B6:250–251; X6 A-15 could not re-check; v5.1 [U]). The exposure is a Contract
claim in tCO2e at an `Assumed` replacement price (OPEN-CARB-4). **Permanence exposure** (DERIVATION, P§6,
illustrative). 1 − (1 − p)^T is 0.260 at 0.3%/yr over 100 years, and 0.634 at 1%/yr.

**Sealed-branch sizing** (X6 A-14; `planning/repro/p3c_gate_arith.py`). The target is SE ≤ max(0.10·|gap|, 0.04·C),
with C the run's credited tCO2e and s the per-branch sd: N ≥ 2(1 − ρ)s²/max(0.1·|gap|, 0.04·C)². A gap-only target
needs N → ∞ as the gap → 0 (5,000 pairs at gap/s = 0.2 and ρ = 0), the very case KILL-CARB-CFBRANCH tests; the
floor caps N at 1,250, 625 and 125 at ρ = 0, 0.5 and 0.9 when s = C. Enrolment shifts basket supply, so branches
diverge and ρ falls: ρ̂ comes from a 50-pair pilot, and N is sized at its one-sided 95% Fisher-z lower bound (ρ̂ =
0.9 sizes at 0.843, 1.57× the pairs; X6 E-02).

### 22.5 Rights bundles and other markets

| Right | Income class | Value measurand | Default against full timber |
|---|---|---|---|
| Carbon project | Recurring while enrolled | Contract credits; reversal liability | constrains harvest |
| Conservation easement | FiniteMonetization | Contract terms + appraisal | constrains HBU |
| HBU / development | FiniteMonetization | §20 | excludes timber |
| Recreation, hunting lease | Recurring | Contract rent | coexists (report:201) |
| Tower, utility easement | Recurring | Contract rent | coexists (report:201) |
| Mineral royalty | Recurring or Optional | Contract royalty on World output | "some" coexist (report:201) |
| Water payment [U] | Optional | Contract payment | coexists unless terms exclude |
| Mitigation, biodiversity credits | FiniteMonetization | Contract credits (RIBITS; R6 §1.12) | constrains bank area |
| Solar, wind ground lease | Recurring | Contract rent | excludes on its footprint |

- **Defaults.** Rows are DESIGN defaults, and a recorded instrument overrides them.
- **Easements.** An easement may keep timber rights; basis splits by before-and-after appraisal (§25; R4 §7.9).
- **Pipeline.** An item counts as `Optional` only with a dated LOI, option or signed lease. Finite monetizations are
  reported apart from recurring income, and feed §25's land-sale QoE check.

### 22.6 Types and interfaces (DESIGN)

```rust
// DESIGN — fforest-carbon (M3). All persisted; ProtocolRow is FMT-PROTOCOL-1; §7's MeasurandFamily, UuTerm and
// CalibrationFlag are reused unchanged.
pub struct ProtocolRow { id: RuleEditionId, issuer: IssuerId, edition: String, adopted: CivilDate, locator: Url,
    sha256: Digest, status: ProtocolStatus /* Pinned | Fixture | Unregistered */ }
pub trait Renderer {                         // Exact transform; evidence from the weakest input (ADR-CARB-02)
    fn render(&self, world: &[ClaimRef], attested: &[CategoryInput], ed: RuleEditionId)
        -> Result<Vec<Claim>, Refusal>; }
pub struct CarbonProject { id: ProjectId, parcels: Vec<ParcelId>, protocol: RuleEditionId, start: ForestTime,
    commitment: Duration, bundle: BundleId, vintages: Vec<VintageBlock> }
pub struct VintageBlock { year: u16, credits: ClaimRef, buffer: ClaimRef /* Contract */,
    avoidable_exposure: ClaimRef /* tCO2e to surrender if avoidable; Contract (B6:251) */ }
pub struct CreditTriple { stock_change: ClaimRef /* World */, credits: ClaimRef /* Contract */,
    additional: Option<ClaimRef> /* Counterfactual; Some only with SealedWorld support */ }
pub struct ReversalTriple { buffer: ClaimRef /* Contract */, stochastic: ClaimRef /* §21 joint draws */,
    provision: Option<ClaimRef> /* §25, FA-certified */ }
pub enum ReversalClass { Avoidable, Unavoidable, Pending { candidate: ClaimRef } }  // reality: registry act
pub struct BranchSpec { world: WorldId, at: ForestTime, intervention: InterventionId, draw: DrawKey } // harness only
pub enum RightKind { Timber, Carbon, Easement, Hbu, Recreation, Hunting, Mineral, Water, Mitigation, Solar, Wind,
    TowerUtility }
pub enum IncomeClass { Recurring, Optional, FiniteMonetization }
pub struct IncomeStream { right: RightKind, class: IncomeClass, terms: ClaimRef /* Contract */,
    inputs: Vec<ClaimRef> /* World */, instrument: Option<DocRef> /* None => Assertion */ }
pub struct CompatibilityRow { a: RightKind, b: RightKind, rule: Compat /* Coexist | Exclude | Constrain(c) */,
    source: CompatSource /* Default | Instrument(DocRef) */ }
```

### 22.7 Invariants, guards and refusals

- **INV-CARB-1.** A real-support Counterfactual is never above `Assumed`/`Elicited`, is always `NotCalibratable`, and
  never reaches disclosure grade (P2's 234). A `SealedWorld` claim never attaches to a real subject.
- **INV-CARB-2.** A renderer is pure: identical World inputs, Category inputs and edition give identical outputs.
- **INV-CARB-3.** The integrity gap and true leakage never enter a reward or a promotion rule.

| Code | Guard | Name | Exit | `fix_cmd` / `fix_hint` |
|---|---|---|---|---|
| FFOREST-REF-401 | G-CARB-1 | CounterfactualNotObservable | 3 | `fforest carbon triple --project <p>` |
| FFOREST-REF-125 | G-CARB-2 | RuleEditionMix | 3 | `fforest carbon protocol show <edition>` |
| FFOREST-REF-124 | G-CARB-3 | RightsBundleConflict | 3 | `fforest carbon rights bundle check --parcel <x>` |
| FFOREST-REF-128 | G-CARB-4 | TripleReconciled | 3 | `fforest carbon triple --project <p>` |
| P2 101 | G-CARB-5 | ConservationResidual | 8 | null / the pool residual and tolerance |

### 22.8 Verbs and agent view

**Verbs.** **Protocols:** `fforest carbon protocol list|show <edition>`; `fforest carbon render --project P --protocol
car_fpp_v5_1 --as-of T`. **Triples:** `fforest carbon triple --project P`; `fforest carbon reversal show --project P`.
**Rights:** `fforest carbon rights bundle check --parcel X` (§20 picks the highest NPV); `fforest carbon rights income list --class
recurring|optional|finite`. **Enrolment:** `fforest carbon enrol prepare --project P` prepares an R3 effect for §28
release.

**Agent view.** The carbon DecisionCard (§26) decides on World and Contract leaves: credits under the rule, buffer,
cash, forgone timber and reversal exposure. Only "is it additional" is refused (401), and `next_actions` point to the
Contract claim. **May:** render, compare protocols, and prepare enrolment. **May not:** open branches, set a real
reversal class, or render "verified" or "additional" (`carbon_verification_claim` is hard-wired false).

### 22.9 Gates, kills, bets and OPEN

| Gate | Pass condition | Arithmetic or basis | When |
|---|---|---|---|
| GATE-CARB-01 | `car_fpp_v5_1` matches pinned equations; all v5.0/v5.1 mixes refused | independent oracle | M3 |
| GATE-CARB-02 | integrity gap with paired SE ≤ max(10% of it, 4% of credits) | N at the pilot ρ̂'s bound | M3 |
| GATE-CARB-03 | 100% of ≥ 50 planted additive stackings refused | 0/50 bounds misses < 5.8% | M3 |

- **KILL-CARB-CFBRANCH.** Fires when the gap is equivalent to 0 by two one-sided tests at α = 0.05 against ±0.15·C
  (a DESIGN materiality margin) in ≥ 27 of ≥ 30 planted cases across ≥ 3 protocol × region cells. Only runs meeting
  GATE-CARB-02's SE target count (X6 E-02). At SE = 0.04·C a true zero gap passes a case with 2Φ(2.105) − 1 =
  0.965 (≥ 27 of 30: 0.980), and a true 0.15·C gap with 0.05. *Fallback:* branches computed on demand only.
- **BET-CARB-1** (from BET-B6-2; M3). Typing keeps carbon decisions usable. *Falsifier:* the FS-1 card has a refused
  leaf on its decision path in > 50% of 50 plausible input sets.
- **BET-CARB-2** (IW-10; M3). Bundles change decisions. *Falsifier:* FS-1 and FS-3 decisions never differ from the
  additive model's. If so, only the refusal is kept.

| OPEN | Question | Owner | Deadline | Fail-closed default |
|---|---|---|---|---|
| OPEN-CARB-1 | commit AUD02's v5.1 pin; read permanence, buffer, HWP terms | carbon maint. | M3 | no renderer |
| OPEN-CARB-2 | ACR, CARB 2015, VM0045, BC; WA 2026 (adopted, unread) | carbon maint. | M4 | unregistered → 125 |
| OPEN-CARB-3 | avoidable or unavoidable class in reality | owner | M3 | registry act only; cause shown |
| OPEN-CARB-4 | free credit-price series | data lane (§33) | M3 | `Assumed` tiers; P01 prices [S] |

### 22.10 What it does not claim

Not that a real project is additional, nor its true baseline or leakage; no verification, issuance, registry
acceptance or real reversal class; no gross credit price as value; no exclusive use added on top of the use it
excludes; no water, biodiversity or mitigation price without a contract.

## 23. Obligations: regulation, certification, consultation, sovereignty

### 23.1 What it owns and decisions served

**Owns (DESIGN).** `fforest-obligations` (M2) holds: the requirement registry, the evidence-state matrix and the
obligation automaton; exemption claims, consultation records and legacy liabilities; the `Sovereign` label component.
Before M2, SMZs, green-up and setbacks are hard Landbase exclusions only (§13), and no obligation state is tracked.

**Decisions served** (owner scope §18, `deep_research_prompt.md:130–137`): plan permissibility, with operable acreage,
seasons and approval lead times; road, crossing and wetland work, and listed-species timing; certification and
chain-of-custody adoption; legacy-liability and indemnity terms in acquisitions; which acts need a human signature.
Mill air, wastewater and chemicals, grading, design values and building codes are requirement sets here, with
content from §18.

| Item | Fact | Anchor |
|---|---|---|
| CWA §404(f) | silviculture discharge exemption, with recapture | 33 U.S.C. 1344 (LII); X6 A-09 |
| ESA §10(a) | take "incidental to, and not the purpose of" lawful activity; "a conservation plan" | 16 U.S.C. 1539 |
| BC FRPA | s.29 free-growing; s.108 and s.108.2 relief after damage | X6 A-10 (s.108(8) partly [U]) |
| Species data | "Ranges are not occupancy. Rules change."; NLEB endangered 2023 | R6 §1.12 |
| BMP audits | Georgia 96.76% of 271 sites (2025); East Texas 88.2% of 142 | R6:206 |
| Oregon, NC | FPA notice; post-disturbance rules 2026-03-01; NC buffers [U] | report:488–490 |
| Legacy sites | drip pads, retorts, ponds, USTs [U]; indemnity "duration, cap and credit support" | report:492–494 |

**Base rates** (DERIVATION, B6 P§5, illustrative). **Relief is routine.** An obligation open T years, at disturbance
probability p per year on its footprint, re-opens with probability 1 − (1 − p)^T. That is 0.058 at p = 0.5% and T =
12, and 0.182 at p = 1% and T = 20. **Perfect forms are suspect.** Audited BMP implementation of 88–97% means 3–12% of
sites depart, so a form set that always passes is a warning sign (R2 §1.9).

### 23.2 Verdicts on method

In §23.3's *Rejected:* lines.

### 23.3 Decisions

- **ADR-OBL-01 — Requirements are registered rule editions** (mining's Freeboard pattern, R2 §1.8). Each row cites its
  instrument by locator and edition: statute, rule, manual, standard, permit, plan, easement or agreement. It carries
  one or more typed effects, since one permit can couple a buffer, a season and a notice: area exclusion (exact
  polygon coverage, §13), season, approval lead time, notification, cost or monitoring cadence. *Why:* "Rules change."
  (R6 §1.12). Acreage, seasons and lead times become quantities with basis. *Rejected:* free-text rule notes, which
  carry no edition or effect.
- **ADR-OBL-02 — Law is never priced** (INV-P6). A plan crossing a law-bound requirement is refused (409), naming the
  requirement and edition. A penalty, enforcement-probability or expected-fine term is refused (408). A variance is a
  HumanAct that changes the requirement, never a cost. *Why:* priced law teaches fine arbitrage (INV-GYM-4).
  *Rejected:* law as an expected penalty (H-B6-F).
- **ADR-OBL-03 — Voluntary standards bind once adopted.** SFI, FSC, ATFS and chain-of-custody costs and premiums are
  claims in the adoption decision. After adoption they bind like law, but a breach is a certification finding.
  *Why:* adoption is the owner's priced choice. *Rejected:* binding them from day one, which hides that choice.
- **ADR-OBL-04 — Evidence states, never verdicts.** Each requirement × unit cell is `Current`, `Stale`, `Missing`,
  `Conflicted` or `NotApplicable{attested}`. Draft- or agent-sourced cells cap at `Conflicted`/`Stale` (R2 §1.8).
  "Compliant", "certified", "conformant", "verified", "additional" and "consulted" are refused (G-OBL-1), because
  regulators, auditors and Nations make those determinations. INV-P6's six false flags bind here (§11.4). *Rejected:*
  BMP form pass rates as evidence; a form is an `Assertion` (R2 §1.9).
- **ADR-OBL-05 — The automaton types its transition authority** (§23.4). `Satisfied` carries `continuing: bool`. Later
  damage re-opens a continuing obligation, but not a discharged one-shot one, such as declared free-growing under
  s.29. *Why:* damage can undo a duty still running, never one discharged (ADJ X6). *Rejected:* an open/closed flag.
- **ADR-OBL-06 — Exemptions are claims with conditions.** An `ExemptionClaim` lists each condition as `Met`, `NotMet`
  or `Unknown`, plus a recapture predicate. Any `Unknown` makes the exemption `unknown` and routes the plan to the
  permit path. For CWA §404(f) the conditions are: (1) silviculture that is part of an established, ongoing
  operation (§404(f)(1)(A); 33 CFR 323.4(a)(1)(ii)); (2) for a forest road (§404(f)(1)(E)), each of the 15
  baseline BMPs of 33 CFR 323.4(a)(6), one condition each, with state BMP manuals in the jurisdiction packs
  (OPEN-OBL-2); (3) recapture false (§404(f)(2); 323.4(c)): the activity does not bring waters into a use they were
  not previously subject to while impairing flow or circulation or reducing reach. Pinned texts are OPEN-OBL-4.
  *Why:* presuming §404(f) where recapture is possible is the costly error. *Rejected:* one exemption flag per
  plan, which cannot say which condition failed or split a road from its harvest.
- **ADR-OBL-07 — Consultation is recorded, never scored.** Crown consultation and Indigenous engagement are records of
  dates, parties, materials and responses, labelled `Sovereign` where they carry Nation information. Adequacy is never
  computed, and `consultation_adequacy_claim` is false. A prepared pack is a draft for humans, not consent. *Why:*
  adequacy is the Crown's and the Nation's determination. *Rejected:* a consultation score.
- **ADR-OBL-08 — Sovereign data is reference-only** (OCAP; AS-08). Data from or about a Nation carries
  `Sovereign{nation, agreement, possession}`, with `PossessionMode::ReferenceOnly` by default (R-07), and nothing
  joins without an in-scope Nation-issued token (G-SOV-1). Ingestion stores hash and locator only. Synthetic worlds
  use synthetic Nations only (G-SOV-2; E284). No First Nations data is ingested under this plan (OPEN-OBL-1). *Why:*
  under OCAP the Nation owns, controls and possesses its data. *Rejected:* ingest with redaction, which moves it.
- **ADR-OBL-09 — Legacy liabilities carry their indemnity.** A `LegacyLiability` names the site kind, the regime, who
  retains it on sale, and the indemnity's duration, cap, credit support and survival. Retained exposure is `Assumed`
  with a flip margin until diligence sources are registered. The indemnity is a Contract claim that depends on
  counterparty credit. *Why:* what a seller keeps is set by the indemnity's terms and the indemnitor's credit
  (report:492–494). *Rejected:* netting exposure against indemnity.

### 23.4 Types and interfaces (DESIGN)

```rust
// DESIGN — fforest-obligations (M2). All persisted; Requirement rows: registries/requirements.toml, FMT-REQSET-1.
// HumanActId names a P2 §12.4 `HumanAct` ledger record; SignatureActId is P4 §28's.
// Obligation kinds: reforestation, permit, SMZ, monitoring, consultation, easement, carbon permanence.
pub enum RequirementSet { StateFpa(StateId), BmpManual(StateId), Cwa404f, Esa(EsaInstrument), BcFrpa,
    PermitCondition(PermitId), Certification(Scheme /* Sfi | Fsc | Atfs */), ChainOfCustody(Scheme),
    CarbonProtocol(RuleEditionId), Easement(DocRef), CrownConsultation, WorkerSafety, Trucking,
    MillEnvironmental /* content from §18 */, ProductStandard /* grading, design values; §18 */, LegacyLiability }
pub enum Binding { Law, Voluntary { adopted: Option<HumanActId> }, Contract(DocRef) }
pub struct Requirement { id: RequirementId, set: RequirementSet, edition: RuleEditionId, binding: Binding,
    locator: Url, applies: Predicate, effects: Vec<RequirementEffect> /* ≥ 1 */, commitment: EsCommitment }
pub enum RequirementEffect { AreaExclusion { geom: GeomRef }, Season { window: SeasonWindow },
    LeadTime { interval: ClaimRef }, Notification { before: Duration, act: SignatureActId },
    Cost(ClaimRef), Monitoring { every: Duration } }
pub struct EsCommitment { verbatim: Untrusted<Text>, firmness: Firmness /* Will | Hedged{phrase} | ToBeDefined */,
    trigger: Option<Predicate> /* shown, never hidden */ }
pub enum EvidenceState { Current(ClaimId), Stale { since: ForestTime }, Missing, Conflicted(ClaimId, ClaimId),
    NotApplicable { attested: HumanActId } }
pub enum ObligationState { Open, Satisfied { evidence: ClaimId, continuing: bool }, Stale { since: ForestTime },
    ReliefPending { event: EventId, regime: ReliefRegime }, Relieved { act: HumanActId },
    Breached { act: HumanActId }, NotApplicable { attested: HumanActId } }
pub enum ReliefRegime { BcFrpaS108, BcFrpaS108_2, Protocol(RuleEditionId), Permit(PermitId), Other(Url) }
pub struct RegimePath { id: RegimePathId, changes: Vec<(ForestTime, RequirementId, RuleEditionId)> } // sealed draw
pub struct ExemptionClaim { regime: RequirementSet, conditions: Vec<(ConditionId, Tri /* Met|NotMet|Unknown */)>,
    recapture: Predicate }
pub struct LegacyLiability { site: SiteKind, regime: RequirementSet, retained_by: PartyId,
    exposure: ClaimRef /* Assumed + FlipMargin */,
    indemnity: Option<(Duration, Money /* cap */, ClaimRef /* credit support */, Duration /* survival */)> }
pub struct Sovereign { nation: NationId, agreement: Option<AgreementToken>,  // ocap label axis (§28.11; App. F.3)
    possession: PossessionMode /* ReferenceOnly by default */ }
```

| Transition | Who | Required evidence |
|---|---|---|
| `Open` → `Satisfied` | system | current, attested, non-agent evidence claim |
| `Satisfied{continuing}` → `Stale` | system | cadence lapse |
| `Open`, `Satisfied{continuing}`, `Stale` → `ReliefPending` | system (G-OBL-2) | disturbance footprint ∩ obligation |
| `ReliefPending` → `Relieved` or `Breached` | HumanAct | recorded determination document |
| any → `NotApplicable` | HumanAct | attestation |
| `Satisfied{continuing: false}` → any | nobody | discharged |

### 23.5 Invariants, guards and refusals

- **INV-OBL-1.** No law-bound requirement appears as a term in an objective, score, reward or penalty.
- **INV-OBL-2.** `Relieved`, `Breached` and `NotApplicable` are entered only through a HumanAct id that verifies.
- **INV-OBL-3.** A footprint intersecting an `Open`, continuing `Satisfied` or `Stale` obligation moves it to
  `ReliefPending` in the same commit (G-OBL-2), and emits a `PlanLineStaleNotice` for the unit so every §28.7 plan
  line touching it rechecks at send and halts before delivery.
- **INV-OBL-4.** No `Sovereign` datum joins, renders or exports without an in-scope agreement token.
- **INV-OBL-5.** Draft-, form- or agent-sourced evidence never makes a cell `Current` on its own.

| Code | Guard | Name | Exit | `fix_cmd` / `fix_hint` |
|---|---|---|---|---|
| P2 491 | G-OBL-1 | NoClaimWording | 3 | `fforest obligations req matrix --unit <u>` / states only |
| FFOREST-REF-408 | G-OBL-3 | LegalConstraintPriced | 3 | `fforest obligations req show <id>` / make it a hard constraint |
| FFOREST-REF-409 | G-OBL-3 | PlanCrossesRequirement | 7 | `fforest obligations req show <id>` / replan, or a variance HumanAct |
| FFOREST-REF-410 | G-SOV-1 | SovereignDataWithoutAgreement | 7 | null / the owner obtains a Nation-issued token |
| P5B 266 | G-SOV-2 | RealEntityAttribution | 7 | null / use `Analog-*` Nations |
| FFOREST-REF-412 | INV-OBL-2 | DeterminationRequired | 7 | null / route to the named human role |
| FFOREST-REF-413 | — | RequirementInputUnknown | 3 | `fforest obligations req matrix --unit <u>` / survey the `unknown` |

### 23.6 Verbs and agent view

**Verbs.** **Requirements:** `fforest obligations req list --unit U --binding law|voluntary|contract`; `fforest obligations req show <id>`;
`fforest obligations req matrix --unit U` (stale and missing cells first). **Obligations:** `fforest obligations list --state
relief-pending`; `fforest obligations transition <id> --to relieved --act <HumanActId>` (the act is verified).
**Exemptions and liabilities:** `fforest obligations exemption check --plan P --regime cwa404f`; `fforest obligations liability show --parcel
X`. **Consultation:** `fforest obligations consult record add --sovereign <token>`.

**Agent view.** **May:** check requirements, prepare plan revisions and consultation-pack drafts, and extract
requirement text into Assertions. **May not:** make a HumanAct transition, render a compliance word, join sovereign
data, or file a notification. Unregistered statutory acts are signature acts (OPEN-AUTH-2 default; §28).

### 23.7 Gates, kills, bets and OPEN

| Gate | Pass condition | Arithmetic or basis | When |
|---|---|---|---|
| GATE-OBL-01 | 12/12 eligible disturbed → `ReliefPending`; 0 of 48 others; 3 seeds | miss < 8.0%, false < 2.1% | M2 |
| GATE-OBL-02 | 100% of ≥ 50 planted priced constraints and crossings refused | 0/50 bounds misses < 5.8% | M2 |
| GATE-OBL-03 | ≥ 95% of FS-1 synthetic requirement × unit cells get a state without 413 | census | M2 |
| GATE-SOV-01 | 0 untokened sovereign joins over 10⁵ fuzzed provenance DAGs | 0/10⁵ bounds < 0.003% | M3 |

- **GATE-OBL-01 design.** Of 60 planted obligations, 12 eligible ones are disturbed (4 `Open`, 4 continuing
  `Satisfied`, 4 `Stale`), 6 discharged ones are disturbed, and 42 are untouched. One seed bounds misses only below
  22.1% (1 − 0.05^(1/12)); three seeds give 36/36 and 0/144, bounding misses below 8.0% and false moves below 2.1%. A
  correct automaton passes with P = 1.
- **GATE-SOV-01 runs at M3,** when the FS-2 BC lane first carries sovereign data; earlier worlds, the wedge included,
  use synthetic Nations only (G-SOV-2).
- **KILL-OBL-1** (FM KILL-FREE-1 analogue). If GATE-OBL-03 fails at M2, the automaton does not ship. *Fallback:* a
  read-only requirement mirror, with hard exclusions, document links, G-OBL-1 and G-OBL-3.
- **BET-OBL-1** (from BET-B6-3; M3). Disturbance-driven relief matters. *Falsifier:* fewer than 2% of FS-2
  reforestation obligations enter `ReliefPending` over 50 sealed base-world years (5.8–18.2% expected). Then the guard
  stays, and the relief path leaves the generator design.

| OPEN | Question | Owner | Deadline | Fail-closed default |
|---|---|---|---|---|
| OPEN-OBL-1 | Indigenous data access under OCAP | owner + Nation partners | M4 | none ingested; synthetic only |
| OPEN-OBL-2 | first jurisdiction packs (wedge FPAs, BMP manuals [U]) | obl. maint. | M2 | hard exclusions only |
| OPEN-OBL-3 | which acts statute requires a human to sign | owner + counsel | M2 | every unregistered act signs |
| OPEN-OBL-4 | §404(f) condition list and recapture text, pinned | obligations maint. | M2 | exemption `unknown` |

### 23.8 What it does not claim

Not that a plan, unit or ownership is compliant, certified, conformant or adequately consulted; no legal advice and no
permit, exemption or enforcement determination; no species occupancy from a range map; no indemnity value beyond its
terms and the counterparty's credit; nothing about a real Nation.

## 24. Field operations and the twin of record

### 24.1 What it owns and decisions served

**Owns (DESIGN).** `fforest-field` (M2) holds: field evidence intake; the twin of record: what was done, where, when,
by whom, and how it was measured; the contractor registry and outbound field documents; the cruise → scale → mill →
settlement reconciliation chain. Effects ledger and release authority: §28 (`fforest-effects`, `fforest-authz`).

**Twin of record, not control** (INV-AUTH-7). Outbound items are documents to contractors: maps, SMZ boundaries,
prescriptions, bucking specifications and destination lists, never machine commands (refused, 420). Through M2, field
streams are synthetic, from the sealed observation model (§27), and no live contractor, payment or regulatory act
happens (ADJ X5). **Decisions served:** depletion epochs for §25, contractor award, delivery allocation, settlement
checks, BMP follow-up and salvage dispatch (§21).

**Facts.** **Bases.** Bases do not convert universally: green tons (mass), MBF by log rule (Doyle, Scribner or
International), cords (stacked) and m³ (solid) are distinct §8 measurands (E191; E234). **FS-1 Fermi** (B7 T3; ASSUMED
inputs). 428,571 green t/yr (3,571 ac/yr at a 100 t final plus §15.1's 20 t/ac thin) in 16,484 loads of 26 t give 66
observations per workday, but only about 588 authority-bearing effects a year (2.4 per workday). FS-3 has about 11,752
effects a year (47 per workday), or 3.9 person-hours a day at 5 minutes each. **Sources.** Tickets, telematics and
settlements are private (B7 §7). StanForD files and telematics APIs are [U] (OPEN-FIELD-1). Availability is not
utilization, vendor predictions are scored forecasts (R2 §1.6), and extraction accuracy is measured (E244).

### 24.2 Verdicts on method

In §24.3's *Rejected:* lines.

### 24.3 Decisions

- **ADR-FIELD-01 — Everything enters through quarantine.** Field files use P5B's quarantine and dialect pipeline
  (§33, FMT-DIALECT-1; a quantity from an `UNREGISTERED` column refuses P5B's 260). A field dialect row names its
  vendor and export edition, and its unit and basis bind a P2 §8 `MeasurandId`, so mass, solid and stacked volume and
  log-rule board feet stay apart. *Why:* vendor exports change without notice. *Rejected:* per-vendor
  parsers outside the registry.
- **ADR-FIELD-02 — Text is data** (P4 INV-AUTH-8, §28.12). Contractor free text is `Untrusted<Text>` and never reaches
  `next_actions`, args, tool descriptions or paths. *Why:* a contractor PDF is the cheapest injection route.
  *Rejected:* sanitize-then-trust and model-based filtering, which an adversarial PDF can pass.
- **ADR-FIELD-03 — Agent output is an Assertion** (P2 ADR-CLAIM-05; INV-AUTH-9). A field extraction leaves quarantine
  only by human adoption, or by deterministic reconciliation against an independent source (a `Derived` claim citing
  it). *Why:* an agent cannot be its own evidence. *Rejected:* an `AgentUpload` evidence class (E072).
- **ADR-FIELD-04 — Reconciliation is joint state estimation** (IW-07; E044). The cruise forecast is registered at
  sale. Each source reads log V + b_s + ε_s, with registered Gaussian priors on its bias b_s (`confounds_with`,
  `separating_measurement`), and tickets, mill receipts and settlements update one exact linear-Gaussian posterior.
  A bias split whose design columns are dependent is refused (P2's 104), naming the measurement that would separate
  it. *Why:* every source is biased and none is truth. *Rejected:* deterministic joins on mixed decks (ADJ X5),
  which invent a single-unit origin; mixed-deck joins stay probabilistic.
- **ADR-FIELD-05 — Contractors are external principals.** The registry holds identity, certifications, insurance,
  capacity and data-delivery terms. Data delivery is a contract term (KILL-HEAD-1 analogue). An award against an
  unverified certification or insurance is refused (414). *Why:* a lapsed policy leaves the owner the loss.
  *Rejected:* self-declared certifications.
- **ADR-FIELD-06 — Stable occurrence identity** (ADJ X5). Field sends use P4 §28.6's `OccurrenceId` and §28's effects
  ledger: a changed payload is 314 and a resend while pending is 315 (P4 §28.14). A lost ack keeps exposure pending,
  and a retry needs receiver dedupe or reliable status. A contractor work order is a potential real effect under
  GATE-EFFECT-01. *Why:* a lost
  acknowledgement must not become a second crew. *Rejected:* retry on timeout.
- **ADR-FIELD-07 — Depletion epochs come from evidence.** Harvested polygons and volumes come from GNSS or
  post-harvest imagery, with scale. Sensor, ingest and anchor times stay apart, and late evidence supersedes
  projections bitemporally (Headframe pattern, R2 §1.6). *Why:* §25's depletion feed needs cut volume by block.
  *Rejected:* depletion from planned or projected cut.

### 24.4 Types and interfaces (DESIGN)

```rust
// DESIGN — fforest-field (M2). Dialect rows are P5B's FMT-DIALECT-1 (§33). Quantities use P2 §8's MeasurandId and
// ExactQty; OccurrenceId and EffectState are P4 §28.6's.
pub struct ScaleTicket { ticket: TicketNo, mill: MillId, load: LoadId,
    measurand: MeasurandId /* mass, solid or stacked volume, or BoardFeet<rule> + merch spec */,
    gross: ExactQty, tare: ExactQty, net: ExactQty, product: ProductClass, join: UnitJoin,
    times: TimeTriple /* sensor, ingest, anchor */, source: EvidenceRef }
pub enum UnitJoin { Exact(UnitId), Mixed(Vec<(UnitId, Prob)>), Unknown }
pub struct ImportReport { rows_in: u64, rows_accepted: u64, rows_quarantined: Vec<RowRef>,
    unregistered_columns: Vec<ColumnRef>, untrusted: Vec<UntrustedRef> }   // INV-FIELD-2
pub struct Contractor { principal: PrincipalId, certs: Vec<CertRecord>, insurance: Vec<CertRecord>,
    data_terms: DocRef }                       // CertRecord { kind, issuer, expires, verified: Option<EvidenceRef> }
pub enum FieldEffectClass { WorkOrder, Dispatch, ContractOffer, PaymentPrep /* FA draft, §25 */,
    Notification /* signature act */ }
pub struct WorkOrder { occurrence: OccurrenceId /* state: §28.6 EffectState in the ledger */, unit: UnitId,
    maps: Vec<DocRef>, smz: GeomRef, rx: RxId, bucking: SpecId, destinations: Vec<MillId> }
```

### 24.5 Invariants and refusals

- **INV-FIELD-1.** No code path writes to a machine, controller or vendor API that commands equipment.
- **INV-FIELD-2.** Every import report satisfies rows_in = rows_accepted + rows_quarantined.
- **INV-FIELD-3.** No quantity crosses a §8 measurand (mass, solid or stacked volume, log rule) without a registered,
  edition-pinned conversion card that is specific to a mill or region and carries its support.
- **INV-FIELD-4.** An `OccurrenceId` maps to one payload digest. An `Unknown` send is never resent without dedupe or a
  reliable status.
- **INV-FIELD-5.** Agent-origin data never satisfies a §23 evidence cell or a §25 posting evidence triple.

| Code | Name | Exit | `fix_cmd` / `fix_hint` |
|---|---|---|---|
| FFOREST-REF-414 | ContractorQualificationUnverified | 7 | `fforest field contractor show <principal>` / a human verifies |
| P2 109 | UnregisteredConversion | 3 | `fforest units cards --from <m> --to <m>` |
| FFOREST-REF-418 | AgentExtractionNotReconciled | 3 | `fforest field reconcile --sale <s>` / or a human adopts it |
| P2 104 | NonIdentifiable | 3 | `fforest field reconcile --sale <s>` / named measurement |
| FFOREST-REF-420 | MachineCommandRefused | 7 | `fforest field workorder prepare --unit <u> --rx <r>` / documents |
| P4 315 | resend while pending | 6 | `fforest effect reconcile --occurrence <id> --evidence <ref>` |
| P4 314 | changed payload, same id | 6 | null / new intent, or restore the payload |

### 24.6 Verbs and agent view

**Verbs.** **Import:** `fforest field import <path> --dialect D` writes to quarantine and emits an `ImportReport`;
`fforest field dialect list|show|propose` (a proposed row is an Assertion). **Reconcile:** `fforest field reconcile
--sale S` shows cruise → scale → mill → settlement, with biases and intervals. **Contractors:** `fforest field
contractor show|verify <principal>`; `verify` is human-only and needs a document. **Work orders:** `fforest field
workorder prepare --unit U --rx R`; execution, status and reconciliation are P4 §28.15's `effect` verbs.

**Agent view.** Import envelopes carry `rows_in`, `rows_accepted`, `rows_quarantined` and `unregistered_columns`.
Contractor text appears only under `x-fforest-untrusted`. **May:** import, reconcile, propose dialects, prepare work
orders. **May not:** adopt its own extraction, verify a certification, release an effect, or resend `Unknown`.

### 24.7 Gates, kills and OPEN

| Gate | Pass condition | Arithmetic or basis | When |
|---|---|---|---|
| GATE-FIELD-01 | ≥ 10⁴ fuzzed files: 0 untrusted text in controls; unknown → `UNREGISTERED` | 0/10⁴ < 0.03% | M3 |
| GATE-FIELD-02 | 90% intervals cover planted biases at 0.85–0.95; unidentifiable splits refused | ≥ 200 draws | M3 |
| GATE-FIELD-03 | tick-and-flick flags ≥ 98 of 103 planted perfect-pass sets; ≤ 5 of 103 false | 0.965 at spec | M3 |
| GATE-FIELD-04 | alias of GATE-EFFECT-01 (P4 §28): one run, one record, field sends included | as §28 | M2 |

- **Gate notes** (App. D.6). GATE-FIELD-01 also checks INV-FIELD-2. GATE-FIELD-02 counts ≥
  200 independent planted biases, one per world × cruiser–mill pair: coverage in [170, 190] passes with 0.987 at a
  true 0.90 and ≤ 0.043 at 0.80 or 0.975. GATE-FIELD-03's spec is 0.98 caught, 0.02 false: each 103-set arm passes
  with 0.982 (0.965 jointly), an arm at 0.90 or 0.10 with ≤ 0.048. Its realistic arm uses audited pass rates of
  88–97% (R6:206). Both run at M3, because harvester and telematics formats are [U] (OPEN-FIELD-1) and need a tenant
  (OPEN-FIELD-2).
- **KILL-FIELD-1** (FM KILL-HEAD-1 analogue). If no tenant supplies field data under a contract term by M4, the Shadow
  field lane is not built. *Fallback:* the twin stays synthetic, and §25 uses `ModelledUncalibrated` cut estimates.

| OPEN | Question | Owner | Deadline | Fail-closed default |
|---|---|---|---|---|
| OPEN-FIELD-1 | harvester, telematics and mill-ticket formats [U] | field maintainer | M2 | `UNREGISTERED` |
| OPEN-FIELD-2 | tenant field-data agreement | owner | M3 | no Shadow field lane |

### 24.8 What it does not claim

No volume conversion beyond registered ones; no single-unit origin for a mixed-deck load; not that a contractor
received, read or executed a work order; no utilization from telematics availability; no ground conditions from a
form's pass mark.

## 25. Accounting, tax and the FA bridge

### 25.1 What it owns and decisions served

**Owns (DESIGN).** The forestry accounting pack, as a client of FA, and the bridge to FA. **Contents.** The timber and
depletion register; the harvest and sales feed; silviculture and the §194 schedule; acquisition allocation; log
inventory; the carbon and casualty feeds; REIT/TRS tests; QoE checks; earnings bridges. **Homes.** `fforest-fa-bridge`
and `fforest-acctpack` (a DESIGN name; FA has no domain-pack concept, so the pack is the client's, R4 §3.1), both
M4. **Before M4.** Scores are pre-tax, with tax as a constraint (P01 L11). FS-3's money flows sit in a local exact
ledger labelled "not booked", in Sim.

**Decisions served** (owner scope §21, `deep_research_prompt.md:152–157`): depletion pool design; land/timber
allocation on purchase; reforestation capitalization; separating growth from price and liquidation; REIT/TRS routing,
intercompany pricing and §631 elections; QoE checks, and the EBITDA → distributable-cash bridge. Valuation is §20's.

**Doctrine** (FM plan :4260–4330; FA CLI `--json` at `crates/fa-cli/src/asset.rs:78`). FA is the only book;
FrankenForestry owns estimates and quantities, with no second posting universe. Humans decide judgments as named,
versioned policy objects. Agents prepare, humans authorize, and FrankenForestry never holds FA `approve`
(INV-AUTH-13).

**FA facts** (read-only check at FA `b91345bc`, 2026-11-27; R4 read `86f817fa`).

| Fact | Anchor |
|---|---|
| Subledger MIME `application/vnd.franken.subledger-detail.v1` | `crates/fa-journal/src/external_subledger.rs:37` |
| ≤ 128 detail rows, ≤ 32 summary legs, ≤ 8,192 detail bytes | `crates/fa-journal/src/external_subledger.rs:38–40` |
| ≤ 16 tasks per CloseRun; an 18-step close needs two runs (R4) | `crates/fa-model/src/limits.rs:105` |
| 8 dimension kinds | `crates/fa-model/src/ids.rs:444` |
| 13 units (currencies, BTC, ETH, SHARE, HOUR, EACH); no forestry unit | `registries/units.toml` |
| Intercompany inventory profit not eliminated (fa-76hy) | `crates/fa/src/consolidation.rs:206` |
| Exits 0 and 2–8; 4 = environment; no 9 | `registries/exit_codes.toml:12–55` |

**Tax rules verified** (Cornell LII, fetched 2026-11-27; URLs in `registries/tax_rules.toml`).

- **§611 and Reg. 1.611-3.** Per account and year, the depletion
  unit = (adjusted basis of timber on hand at the beginning of the year + cost of units acquired during it + proper
  additions to capital) ÷ (units on hand at the beginning + units acquired ± the correction of the estimate), and the
  deduction = units cut × unit (¶(b)(2)). Growth or changed utilization revises the unit estimate "but not the basis
  for depletion" (¶(e)), and depletion stops when credits equal basis plus later capital additions (¶(c)(2)). Accounts
  are kept by block (¶(c)(1), ¶(d)(1)). A reasonable portion of cost goes to immature timber, "recoverable through
  depletion allowances" once merchantable (¶(d)(3)); how that transfer enters the unit is [U].
- **§631.** (a) lets an owner elect to treat cutting as a sale, for
  timber held "more than 1 year". Gain = FMV "as of the first day of the taxable year" − adjusted depletion basis,
  and that FMV is "thereafter ... the cost of such cut timber". (b)
  covers disposal with a retained economic interest, or an outright sale, of timber held more than 1 year. Gain =
  amount realized − adjusted depletion basis. Disposal is dated at cutting unless the owner elects the payment date.
- **§194.** Up to $10,000 of reforestation expenditure per
  qualified timber property per taxable year may be expensed ((b)(1)(B): $5,000 on a married separate return; "in the
  case of a trust, zero"); a controlled group (> 50%) is one taxpayer for the cap ((b)(2)). Under (a), which does not
  exclude trusts, amortizable basis is deducted over 84 months from "the first day of the first month of the second
  half of the taxable year in which the amortizable basis is acquired", one schedule per vintage (KA-ACCT-1). A QTP
  lies in the United States and will
  "contain trees in significant commercial quantities".
- **§857.** A REIT distributes "90 percent of the real estate
  investment trust taxable income" ((a)(1)(A)(i)). Net income from prohibited transactions is taxed at "100 percent"
  ((b)(6)(A)).

**Unverified [U]** (R4 §7; OPEN-ACCT-1): §1231 character; §857(b)(6)'s timber safe harbor and (b)(7); the TRS 20%
asset limit; the 75% and 95% income tests; HERA's §631(a) treatment; §1374; §165 casualty (Rev. Rul. 99-56); §1033;
Form T; state severance, yield and current-use programs; Canadian stumpage and Crown dues; ASC 805-50, 360, 606,
610-30 and 842; IAS 41; FASB's environmental-credits project.

### 25.2 Verdicts on method

In §25.3's *Rejected:* lines.

### 25.3 Decisions

- **ADR-ACCT-01 — FA only by subprocess and outbox.** The primary path is `fa --json` against a pinned FA. The
  fallback is a signed intent outbox, with identical intent bytes and idempotency keys. Embedded FA code lives only in
  a conformance tool outside every fforest closure. *Why:* linking would create a second posting universe.
  *Rejected:* linking FA crates (spine §S9; GATE-FA-02).
- **ADR-ACCT-02 — Monthly summaries with an evidence triple** (R4 §4). Each slot posts one external-subledger summary
  backed by three members. A slot missing any member is held `Prepared` (502). *Why:* FS-1's 16,484 loads a year would
  be noise in a book. The members are: a Workpaper inside both FA detail caps (§25.1), split by party, product or
  region leaf and then into parts by deterministic packing of rows sorted by (party, product, unit, source digest); a
  non-self-sourced document (buyer scale summary, appraisal, recorded deed, registry statement, Crown invoice); an
  independent human review, in FA (a delegated reviewer is OPEN-ACCT-3). *Rejected:* per-load posting (503).
- **ADR-ACCT-03 — Slot automaton and keys** (R4 §4.2). Key:
  `fforest1:<book>:<slot_kind>:<pool|mill|txn>:<family>:<period>:g<gen>:p<part>` (FMT-FAKEY-1), sent verbatim as FA's
  intent `idempotency_key` (FA `README.md:48`). Each part is its own FA intent, and the parts sum to the slot's money
  summary. A changed row set is a new generation, never a repack under old keys. States: `Planned` → `Prepared` →
  `Imported` → `Reviewed` → `PlannedAtFa` → `Committed{entry, cert}`. FA 3 or 7 → `Refused`; FA 6 → `Replan`; a
  timeout → `Unknown`, reconciled by key before retry (506). Drift is a reversal plus replacement at g+1 in an open
  period, an Adjusting estimate change in a closed one. Families: harvest, depletion, silv, loginv, carbon, casualty.
  FA dry runs consume no idempotency key (`README.md:1793`); commit does. *Why:* FA dedupes by key, so a resent part
  never posts twice. *Rejected:* one key per slot, which an over-cap split breaks.
- **ADR-ACCT-04 — Money only, until FA has units.** Quantities stay in the volume ledger and Workpapers, interim legs
  carry money only, and nothing is back-posted. The units, dimension-kind, unrealized-profit and SoD asks are §34's.
  *Why:* units.toml has no forestry unit. *Rejected:* quantities in memo text, which FA cannot check.
- **ADR-ACCT-05 — Tax rules are typed and dated.** Each rule has a citation, verification status, effective dates,
  filer kind and pure kernel. A `[U]` rule runs in Sim only; Shadow, Real or disclosure use is refused (509). *Why:*
  tax law changes by date and filer. *Rejected:* rules hard-coded in kernels.
- **ADR-ACCT-06 — Judgments are policy objects,** adopted by HumanAct and versioned. A computation that needs a
  missing one is refused (508), because elections are not facts. The objects are: depletion pool and block design; the
  §631(a) election; IAS 41 use; lump-sum deed recognition; the carbon-credit model (OPEN-ACCT-5); reforestation
  accrual; the casualty basis unit. *Rejected:* defaults inferred from data.
- **ADR-ACCT-07 — Value change is decomposed, never netted.** Δ timber value = growth at constant prices + price
  revaluation − harvest (liquidation) − disturbance and casualty ± acquisitions and dispositions ± remeasurement. Land
  sales are carried apart as `FiniteMonetization` (§22). By volume, each period closes on P3A's roll-forward
  identity (ADR-GROW-08; a residual is FFOREST-REF-711). *Why:* owner scope §21 asks for exactly this separation.
  *Rejected:* reported earnings as one number (E237), which nets liquidation against growth.
- **ADR-ACCT-08 — The cash bridge is typed steps:** EBITDA → operating cash flow → free cash flow → distributable cash
  → Δ economic value. Items are typed: working capital, maintenance silviculture and roads, reforestation, non-cash
  depletion, tax, and land sales. A metric without `rules_version` and basis is refused (512; FM G-BULL-6). Harvest
  cash and the matching inventory decline net to zero economically (X5 on G-SCORE). *Why:* each step hides a
  different item. *Rejected:* EBITDA read as distributable cash.
- **ADR-ACCT-09 — Entities and intercompany at evidenced prices.** The entity graph (REIT, TRS, OP, fund LP, SMA) is a
  typed input. After-tax scoring without it is refused (510). REIT → TRS stumpage needs a market index, comparable
  evidence and an authority act (X5 on G-COI-RPT). Until FA can, the pack computes the elimination for REIT stumpage
  in TRS inventory (`consolidation.rs:206`), and a missing one is refused (511). *Why:* REIT → TRS prices move
  income between taxed and untaxed entities. *Rejected:* after-tax scoring from M0 (IW-15; BET-ACCT-1).
- **ADR-ACCT-10 — The call protocol** (CC-03; FA `b91345bc`). Every `fa` call runs in a fresh working directory
  `<world>/fa-work/<key-digest>/` holding its inputs and outputs, because FA confines file reads and writes to the
  caller's working directory or the daemon's file root (`README.md:1935`); outputs then go to CAS. (1) Each triple
  member enters by `fa document add <file> --kind <k> --grade <g> --book <b> --json`, its oid recorded
  (`Imported{doc}`). The grade is the true origin (the bridge's Workpaper is `AgentUpload`; only a human-supplied file
  is `HumanUpload`), since FA checks presence and kind, not content (`README.md:80`). (2) `fa post --intent
  intent.json --evidence <oid> --dry-run --plan-out plan.out --book <b> --json` → `PlannedAtFa`. (3) The outbox
  records `Sent`, then `fa commit --plan plan.out --book <b> --json`. (4) Parsed success → `Committed{entry, cert}`;
  anything else → `Unknown` (506), cleared only by `fforest acct slot reconcile <key>` finding the key in FA (lookup
  [U], OPEN-ACCT-4), never by a resend. *Why:* each step leaves an FA record the bridge can reconcile by key, and
  nothing commits that FA has not planned. *Rejected:* one direct `fa post`, whose timeout leaves no plan.

**QoE checks** (E237). Each is a pack control that returns a Claim with basis, never a verdict word, and flags at the
DESIGN threshold shown (pinned by `rules_version`; trailing 3 years unless stated): (1) harvest > 1.10 × §16's
sustainable-yield claim; (2) any `FiniteMonetization` item (§22) in a recurring metric; (3) internal log price < 0.95
× §19's delivered price for the same product, node and month (E241); (4) maintenance silviculture and road spend <
0.80 × sustaining need (§23's obligation schedule plus §16's road plan); (5) working-capital release > 25% of
operating cash flow in a year whose §19 price index is > 1 SD below its 5-year mean; (6) inventory book value off
replacement cost (units × current §19 price) by > 20%; (7) EBITDA up, over half of the rise from acquisitions, while
ROIC (NOPAT ÷ invested capital) on assets held at both period ends falls; (8) a mill valued on spot earnings with its
spread above its 10-year 90th percentile (§18); (9) reforestation spend below §23's schedule. P3B's G-QOE-1 runs all
nine (§26.9).

### 25.4 Types and interfaces (DESIGN)

```rust
// DESIGN — fforest-acctpack + fforest-fa-bridge (M4). Persisted; TaxRule rows: registries/tax_rules.toml
// (FMT-TAXRULE-1, §29.4); FaIntent = FMT-FAINTENT-1; SlotKey = FMT-FAKEY-1.
pub struct TaxRule { id: TaxRuleId, citation: Citation, status: RuleStatus, effective: DateRange,
    filer: FilerKind, kernel: KernelId }
pub enum RuleStatus { Verified { url: Url, fetched: CivilDate, quote_digest: Digest }, Unverified { note: String } }
pub struct DepletionAccount { id: AccountId, block: BlockId, basis: Money, units: ExactQty /* §8 measurand */,
    immature_basis: Money, policy: PolicyRef /* tax block vs GAAP pool never mixed: 129 */ }
pub struct DepletionYear { opening_basis: Money, acquired_cost: Money, capital_additions: Money,
    opening_units: ExactQty, acquired_units: ExactQty, estimate_correction: ExactQty /* ± ¶(e) */,
    recruited: Option<(Money, ExactQty)> /* immature → merchantable, ¶(d)(3); entry rule is a policy [U] */ }
pub fn depletion_unit(y: &DepletionYear) -> Result<RatePerUnit, Refusal>;   // 1.611-3(b)(2); exact, unrounded
pub struct ReforestationSchedule { qtp: QtpId, tax_year: u16, filer: FilerKind, expensed: Money /* (b)(1)(B) */,
    amortized: Vec<(u16, Money)> /* per tax year: remaining × months in year ÷ months left (KA-ACCT-1) */ }
pub struct ValueChange { growth: ClaimRef, price: ClaimRef, harvest: ClaimRef, disturbance: ClaimRef,
    acq_disp: ClaimRef, remeasure: ClaimRef, land_sales: ClaimRef /* FiniteMonetization */ }
pub struct FaIntent { key: SlotKey, family: SlotFamily, period: PeriodId, legs: Vec<MoneyLeg>,
    workpaper: Digest, evidence: Vec<DocRef>, review: Option<AttestRef>, pin: FaPin }
pub enum SlotState { Planned, Prepared { workpaper: Digest }, Imported { doc: DocOid },
    Reviewed { attestation: AttestRef }, PlannedAtFa { plan: Digest }, Committed { entry: EntryRef, cert: CertRef },
    Refused { fa_ref: String }, Replan, Unknown }
pub struct FaPin { version: String, commit: String, binary_digest: Digest /* checked before every call */,
    exit_table_digest: Digest }
pub struct EntityGraph { entities: Vec<Entity /* Reit | Trs | Op | FundLp | Sma */>, edges: Vec<Ownership> }
```

**Exit translation** (FA's exit table differs from spine §S10). The FA exit rides in `cause.fa_exit` and FA's refusal
code in `cause.fa_ref`. An unparseable reply is 505 after a dry run and 506 after a commit.

| FA exit | FA meaning | fforest exit | Code |
|---|---|---|---|
| 0 | success | 0 | — |
| 2 or 8 | usage; verification | 8 verification failure | FFOREST-REF-505 (bridge or pin defect) |
| 3 | refusal | 3 domain-law refusal | FFOREST-REF-507 |
| 4 or 5 | environment; foundation | 5 foundation I/O | FFOREST-REF-504 (slot stays `Prepared`) |
| 6 | conflict | 6 conflict/stale | FFOREST-REF-507 (slot → `Replan`) |
| 7 | safety | 7 safety/authorization | FFOREST-REF-507 |
| none or timeout | — | 9 indeterminate | FFOREST-REF-506 (reconcile by key) |

### 25.5 Invariants and refusals

- **INV-ACCT-1.** No fforest crate's dependency closure contains an FA package.
- **INV-ACCT-2.** A balance shown to a user or agent cites an FA certificate. A local figure is labelled "not booked".
- **INV-ACCT-3.** A slot key commits at most once. An `Unknown` slot is reconciled by key before resubmission.
- **INV-ACCT-4.** Depletion conserves basis per account, merchantable and immature together: Σ depletion + remaining
  merchantable + remaining immature = opening (both) + acquisitions + capital additions. Recruitment moves basis
  between the two without changing the sum (¶(d)(3)), and Σ depletion never exceeds basis plus capital additions
  (¶(c)(2)). A residual is P2's 101.

| Code | Name | Exit | `fix_cmd` / `fix_hint` |
|---|---|---|---|
| FFOREST-REF-129 | PoolBlockBasisMix | 3 | `fforest acct depletion show --block <b>` / per block or per pool |
| FFOREST-REF-501 | FaBalanceNotAuthoritative | 3 | `fforest acct slot show <key>` / cite the FA certificate |
| FFOREST-REF-502 | EvidenceTripleIncomplete | 7 | `fforest acct slot show <key>` / a document, or the human review |
| FFOREST-REF-503 | PostingGranularityRefused | 3 | `fforest acct slot prepare <key>` / monthly money summary |
| FFOREST-REF-504 | FaUnavailable | 5 | `fforest doctor` / FA environment; the outbox holds the intent |
| FFOREST-REF-505 | FaContractMismatch | 8 | `fforest acct fa-pin show` / pin, binary or reply drift; re-run conformance |
| FFOREST-REF-506 | FaOutcomeUnknown | 9 | `fforest acct slot reconcile <key>` / never resend |
| FFOREST-REF-507 | FaRejected | 3, 6 or 7 | `fforest acct slot show <key>` / FA's fix in `cause.fa_ref` |
| FFOREST-REF-508 | PolicyObjectMissing | 7 | null / the owner adopts the named policy (HumanAct) |
| FFOREST-REF-509 | UnverifiedTaxRule | 3 | `fforest acct tax-rule list --status unverified` / Sim only |
| FFOREST-REF-510 | AfterTaxWithoutEntityGraph | 3 | null / supply the `EntityGraph` |
| FFOREST-REF-511 | UnrealizedProfitNotEliminated | 3 | `fforest acct eliminate --period <p>` |
| FFOREST-REF-512 | MetricWithoutRulesVersion | 3 | `fforest acct bridge --period <p>` / cite `rules_version` |

### 25.6 Verbs and agent view

**Verbs.** **Depletion:** `fforest acct depletion show --block B`; `fforest acct schedule 194 --qtp Q --filer F`.
**Analysis:** `fforest acct value-change|bridge|qoe --period P`; `fforest acct eliminate --period P`. **Bridge:**
`fforest acct slot list|show|prepare|reconcile <key>`; `fforest acct slot commit <key> --plan <digest>` (an effect: `Real`
books need a §28 release); `fforest acct fa-pin show` (revision, binary and exit-table digests, reach). **Tax rules:**
`fforest acct tax-rule list --status unverified`.

**Agent view.** Envelopes carry `fa_pin`, `slot_state`, `cause.fa_exit` and `cause.fa_ref`. **May:** prepare
Workpapers and slots, compute schedules and checks, and reconcile `Unknown` slots by key. **May not:** attest a
review, approve in FA, adopt a policy object, mark a tax rule verified, or show a local figure as a balance.

### 25.7 Gates, kills, bets and OPEN

| Gate | Pass condition | Arithmetic or basis | When |
|---|---|---|---|
| GATE-FA-01 (P5A §34.3) | one suite and one record at the FA pin, with the §25 content cases below | P5A §34.3 | M4 |
| GATE-FA-02 | 0 FA packages in every forestry `Cargo.lock`; planted `fa-*` dependency caught | deterministic | M0 |
| GATE-FA-03 | 0 double posts, lost slots or over-cap parts over ≥ 200 planted faults and splits | 0/200 < 1.5% | M4 |
| GATE-ACCT-01 | KA-ACCT-1…3 to the cent; §631(a) without an adopted election refused (508) | oracle (E042) | M4 |
| GATE-ACCT-02 | per class: 20/20, 0/20 unambiguous; ≥ 134/142 caught, ≤ 8/142 false perturbed | 0.958 at spec | M4 |

- **GATE-FA-02 method** (M0, then every PR). `xtask check-runtime-ids` fails on any package in `cargo metadata` or a
  workspace `Cargo.lock` named `fa` or `fa-*` or sourced from the FA repository; a planted `fa-*` dependency in
  `fforest-market` must fail with P5A's FFOREST-REF-563 (exit 8).
- **GATE-ACCT-01 known answers** (`planning/repro/acct01_known_answers.py`; exact rationals, half-even to the cent,
  per tax year). **KA-ACCT-1, §194.** An individual spends $25,000 on one QTP in calendar 2027: $10,000 is expensed
  and $15,000 amortized from July 2027, giving 1,071.43; 2,142.86; 2,142.86; 2,142.86; 2,142.85; 2,142.86; 2,142.85;
  1,071.43 = 15,000.00 (rounding 2,142.857 alone each year gives 15,000.02). Year 1 is 1,428.57 married filing
  separately ($5,000 expensed) and 1,785.71 for a trust (none). **KA-ACCT-2, §611.** Basis $600,000 on 40,000 t, a
  +2,000 t ¶(e) correction, 8,000 t cut: unit 100/7 $/t, kept exact; depletion $114,285.71, leaving $485,714.29 on
  34,000 t; no earlier year changes. **KA-ACCT-3, §631(a).** Elected, FMV $28/t on 1 January: gain 224,000 −
  114,285.71 = $109,714.29, and $224,000 becomes the cost, so logs sold for $240,000 give $16,000 of ordinary income
  before haul and processing.
- **GATE-ACCT-02 arithmetic** (App. D.6). Unambiguous fixtures are deterministic: a correct check passes 20/20 and
  0/20 every time, and a 13.9% miss or false rate passes with P = 0.05. Perturbed fixtures (inputs noised within
  reporting tolerance) target 0.98/0.02: at n = 142 per arm and thresholds 134 and 8, each of 18 arms passes with
  0.9976 and all with 0.958, and an arm at 0.90/0.10 passes with ≤ 0.048.
- **GATE-DEC-04** (P3B §26.12) is an alias of GATE-ACCT-02 with no pass rule of its own: P3B supplies the FS-3
  fixtures for all nine classes, 20 + 20 + 142 + 142 per class (2,916), and each also checks that a flagged item
  stays out of recurring metrics (198).
- **§25 content cases in GATE-FA-01** (P5A §34.3 owns it): KA-ACCT-1 posted through FA; purchase-price conservation
  under allocation; matched REIT → TRS pairs, with missing eliminations flagged (511); CAD translation.
- **KILL-FA-BRIDGE** (P5A §34.3; never a fork of FA or a GL). *Fallback here:* the signed intent outbox plus
  Workpapers, with FS-3 scored from the local exact ledger labelled "not booked".
- **BET-ACCT-1** (IW-15; M4). Entity-aware after-tax scoring changes decisions. *Falsifier:* after-tax ranking equals
  pre-tax ranking for every tested policy on FS-3. If so, scoring stays pre-tax and tax stays a constraint.

| OPEN | Question | Owner | Deadline | Fail-closed default |
|---|---|---|---|---|
| OPEN-ACCT-1 | verify the `[U]` tax and accounting rules | owner + tax counsel | M4 | Sim only (509) |
| OPEN-ACCT-2 | external-detail dimension fields from the FA CLI | bridge maint. | M4 | money + entity + party |
| OPEN-ACCT-3 | authenticated delegated reviewer in FA | owner | M4 | human review in FA only |
| OPEN-ACCT-4 | find a committed intent by `idempotency_key` (FA pin: P5A §34.2) | bridge maint. | M4 | no release |
| OPEN-ACCT-5 | carbon-credit accounting model (inventory or intangible) | owner + auditor | M4 | no default (508) |

### 25.8 What it does not claim

No tax advice or filing position; no claim that an entity passes a REIT test; no FA balance without an FA certificate;
no audit opinion or IAS 41 fair value (valuation inputs are §20's); a flag-free QoE run proves nothing.
