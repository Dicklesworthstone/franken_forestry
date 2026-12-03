Sub-ranges used: FFOREST-REF-123…129 (domain law; 126 retired), 401…420 (claim limits; 404–407, 411, 417, 419 and
421–422 retired), 501…514 (FA bridge). Retired rows cite the owner's code. Fix cells: `fix_cmd` (a verb the
receiving role may run, or null) / `fix_hint` (names the role that can act when null).

## 21. Disturbance and risk

### 21.1 What it owns and decisions served

**Owns (DESIGN).** `fforest-hazard` (spine §S9; M2 unlock `BD-800`) owns disturbance paths and risk claims: M2 ships
`eventset`, `damage`, `survey`, UU tails and joint CVaR; M3 adds `contrast`, `insure`, transmission kernels and
salvage epochs. Earlier, the gym uses age-only hazard (KA-2) and the wedge omits catastrophe (H-B5-B). **Decisions
served:** fuel treatment, diversification, salvage timing, insurance/retention, catastrophe liquidity, road/outlet
redundancy and §27 promotion gates (E216 channels stay separate, §21.5). **Sources** (App. E.2–E.5): MTBS, LCMS
v2025-11, CanLaD v1.1, IDS + extent, HURDAT2, Storm Events, WRC FSim, LANDFIRE LF 2025; release lags live in P2 §10.4.
Each reaches main only as `FMT-DATASRC-1` quarantine output, which `SourcePin.snapshot` pins, with footprints on
`FMT-LB-1` atoms (INV-SUB-1); the event-set compiler runs in main, so §21 adds no crossing format (R8 lead).

**Tail arithmetic** (DERIVATION, `p3c_r3_numbers.py` §2): 100,000 ac = 449,651 900 m² cells; IID p = 0.005/yr reaches
5% burned with P ≤ exp(−n·D(0.05‖p)) = 10^−13,896.7 (Bernoulli KL), vs Poisson 5,000-ac fires (λ = 0.1/yr): 1 − e^−0.1
= 0.0952. On 41 IID years, P(Bin(41, 0.95) ≥ 37) = 0.947 → [X₍₃₇₎, ∞) is a ≥ 90% CI for q95; a 1%/yr event appears
with P = 1 − 0.99⁴¹ = 0.338, and 0.99³⁰ = 74% of 30-year episodes are eventless. Five equicorrelated regions (ρ = 0.3)
give n_eff = 5/(1+4ρ) = 2.27.

### 21.2 Verdicts on method

In §21.3's *Rejected:* lines. Mining's risk machinery (H-B6-A) is only substrate: triggers, PoF form, A0–A4.

### 21.3 Decisions

- **ADR-RISK-01 — History calibrates; a fitted clustered generator confirms.** Confirmation worlds come from a fitted
  multi-hazard generator with held-out region and event lineage. *Why:* a 30-year episode drawn from 41 years uses
  21.5 distinct years (P§4), and ten discovery episodes see 1 − (40/41)³⁰⁰ = 99.94% of the record (X6 E-01).
  Replay rewards seed memorization: the gym control scores +44.1 on reused seeds and −0.3 fresh (P4 PX-12, C080).
  Reserving holdouts before any draw preserves freshness (INV-GYM-6). *Rejected:* a raw historical bootstrap as the
  generator (H-B6-D), which leaks those templates; obfuscated historical replay (retired ADR-GYM-10), which still
  exposes the scored cohort to memorization; incumbent products
  as per-stand rates (H-B6-B), which calibrate regional marginals, not stands, so they stay CAL/VAL.
- **ADR-RISK-02 — One common window, 2–3-year blocks.** Historical joint draws use 1984–2025 landscape-years only, as
  contiguous 2- or 3-year blocks. Pre-1984 HURDAT2 informs only the hurricane marginal prior. *Why:* single years
  scramble drought → beetle → salvage lags (E216), which run one to two years. Splicing 175 track years onto about 41
  raster years pairs storms with years that have no fire or insect record, severing the joint index (X6 E-01).
  *Rejected:* independent per-stand loss draws (IW-08), which keep the marginals and drop the dependence that makes
  the tail (refused, 123).
- **ADR-RISK-03 — Every tail carries UU.** A loss claim beyond the record maximum carries P2 §7.5's
  `UuTerm::RefClass` (a REFCLASS row) or a `FlipMargin` (E023). *Why:* the 42-year record (41 for LCMS and CanLaD)
  gives q95 no distribution-free upper bound: even for independent years its maximum covers q95 with only
  1 − 0.95⁴² = 0.884 (0.878 at 41), and 59 years is the minimum (1 − 0.95⁵⁹ = 0.952). A decision must therefore show
  how far it rests on mass the record cannot check. *Rejected:* a point return level from a fitted tail, whose shape
  the record cannot pin.
- **ADR-RISK-04 — Physics enters only as bounded contrasts.** Rothermel, Van Wagner and windthrow mechanics yield
  paired A-versus-B `ResponseModifier`s on one draw, `Estimated` at best. *Why:* ignitions, weather and the record
  drive frequency, and fuels are "calibrated, not measured" (R6 §1.3). Both arms of a pair share those errors, so
  only the difference is claimed; a policy tuned to a physics frequency would exploit its extrapolation (E090).
  *Rejected:* bottom-up physics as the generator (H-B6-C), whose absolute rates 41 years cannot test.
- **ADR-RISK-05 — Canopy wind lives downstream and depends on canopy structure, density and anchorage (FS-08).**
  Retain `d = 0.67h, z0 = 0.10h` only as the `WindProfileMember::HeightRatioBaseline` sensitivity member, which
  thinning from below at constant `h` leaves invariant. Add `WindProfileMember::AreaIndexRaupach` (Raupach 1994,
  `doi:10.1007/BF00709229`, checked 2026-11-28), `WindExposureSpec` (ForestGALES docs, checked 2026-11-28) and
  living-tree crown/taper/defect resistance beyond clear-wood MOR, all as §21.5's windthrow law. Never use an
  above-canopy log-law as an unqualified within-canopy load model. *Why:* FrankenSim pin `f2cc89fb85`
  (`fs-atmo/src/lib.rs:49,118`) caps `z0` and `d` at 1.0 m (ADR-LIFT-02; 15–25 m loblolly has `z0 = 1.5–2.5 m`), and
  height-only profiles miss thinning from below and wet-soil/new-edge blowdown. *Rejected:* clamping `fs-atmo`,
  which biases every thinning contrast; height-only ratios, which leave `d` and `z0` unchanged when thinning from
  below lowers density.
- **ADR-RISK-06 — Separate observation likelihood from clearance; use dynamic occupancy (FS-07).** Every admitted
  survey with known sensitivity (`A2`, even `0 < q < q_min`) updates historical occupancy via P2 §7.4
  `SurveyLikelihood` (`FMT-SURVEYLIK-1`: survey time, footprint, effort, detection `q`, false-positive rate `f`,
  correlated repeat visits; MacKenzie et al. 2002, checked 2026-11-28) and propagates to present occupancy via a
  dynamic colonization/extinction transition kernel (`OccupancyTransition`, MacKenzie et al. 2003,
  `doi:10.1890/02-3090`, checked 2026-11-28) or a sensitivity band when transitions are unknown — never deleting
  past evidence by heuristic scalar decay. `q_min` (default `0.5`), coverage and `DecayLaw` expiry govern
  *operational clearance / action authorization* (`ClearancePolicy`), never belief existence. `A1` is strictly zero
  or unknown sensitivity. *Why:* Bayesian likelihood is continuous around `q = 0.5` (`p=0.5, q=0.4, f=0 → 3/8`), and
  historical observations stay informative as dynamic state evolves (`p=0.3, q=0.8 → 3/38`; colonization `0.2` →
  `5/19`), while conservative clearance still blocks unsafe action. *Rejected:* throwing away `q < 0.5` observations,
  which discards surveys still informative below `q_min`; heuristic decay, which deletes evidence the occupancy
  kernel still uses; "no polygon" read as clean (E270), which treats an unsurveyed unit as clean.
- **ADR-RISK-07 — Transmission is a registered assumption until scored.** These kernels are versioned and `Assumed`,
  with flip margins: disturbance → market (glut, then shortage), → contractors, → access and mills, and → insurance
  capacity; default intervals are OPEN-RISK-6. *Why:* no calibrated free estimate exists, and Southern stumpage
  cannot power a claim inside 24 months (PM-6). Declared intervals with flip margins still show which
  decisions hinge on each channel. *Rejected:* kernels fitted to the record, which has too few
  events per channel; omitting transmission, which is how a catastrophe reaches cash (E216).
- **ADR-RISK-08 — Insurance exists only as declared scenarios.** Terms are Contract claims. Premium and capacity are
  `Assumed`, with flip margins. *Why:* "exclusions, limits and deductibles frequently make retention of material risk
  unavoidable" (report:199), and no free premium data were found (B6 §3.7). A declared scenario makes the retention
  trade-off reproducible without inventing a price. *Rejected:* a fitted premium model, with nothing to fit; loss
  treated as fully transferred, which hides the retained part.
- **ADR-RISK-09 — Promotion is decided on joint-draw tails:** CVaR₀.₉₀ and P(breach of a declared loss threshold) over
  the sealed tail family (B6 §6.6). *Why:* 74% of episodes are eventless, so mean returns reward skipping mitigation.
  A policy can win on the mean while carrying the rare loss that breaks the mandate. *Rejected:* mean return, which
  lets
  rare mandate-breaking losses average away across eventless episodes.
- **ADR-RISK-10 — Salvage is a timed decision.** A disturbance opens an `Event` epoch (§27) whose degrade deadlines
  (stain, insects, char) are §17's `DegradeRule` curves. Salvage work orders and destinations are prepared effects
  (§24; IW-08). *Why:* salvage value falls by days held, so timing is the decision. Access, crews and mill capacity
  also bind after an event, so one prepared effect keeps grade, destination and release together. *Rejected:*
  salvage as an automatic post-event harvest, which commits crews before grade and eligibility are known.

### 21.4 The backbone and the confirmation generator

**Calibration/discovery (DESIGN).** 1984–2025 (42 y) per pyrome/ecoregion; LCMS/CanLaD 1984 cells are A0. Moving 2-
and 3-year blocks (41/40 overlapping; 21/14 disjoint) both run; ranking flips flag `block-sensitive`. Builds
obfuscated/clean discovery twins (`memorization-sensitive`, H-B3-G) and fits the generator. Products are CAL/VAL only:
regional mean burned fraction must fall in the WRC/MTBS band. NIDRM enters as a prior.

**Confirmation generator** (`ClusteredHazardGenerator`). Fit/holdout lineages, regions and years partition and digest
before discovery; membership checks both lineage and digest. Components: persistent hazard × region occurrence; body
size law spliced at a registered threshold to a UU tail (GPD ξ is one member). Match region, cover and terrain.
Windthrow also matches §13 `Adjacency.bearing_ddeg` facing the track, including fresh harvest edges. A block-fitted
copula couples hazards, regions and lags (hurricane t → stain/beetle t+1, t+2; drought → beetle); optional
`TrendFamily`; held-out fidelity only. Draws use keyed innovations, never raw fragments. Until OPEN-RISK-7 pins
families, distance rules and goldens, confirmation uses the KILL-RISK-BACKBONE declared `Assumed` dependence family.
Marginals reach `ModelledCalibrated` via GATE-RISK-BACKBONE-01; block dependence carries a `FlipMargin`; beyond-record
mass is `Assumed`.

**For §27.** P4 §27.4's `MisspecKind::DisturbanceRegime` carries §21.6's `HazardShift`; `IndependentDraws` permutes
each marginal across independently keyed draw slots, keeping every marginal multiset and destroying alignment (IW-08
falsifier). **Detectors:** `tail-sensitive`, `modifier-sensitive`, `block-sensitive`, and `absence-exploit` (catches
harvest in, or skipped treatment of, A0 cells; P4 PX-16).

### 21.5 Damage, contrasts, absence, salvage and insurance

**Damage** (`damage`, a pure kernel; INV-P5). Fire severity kills through bark thickness and crown scorch. Wind breaks
or uproots through anchorage and green MOR. Insects kill. Drought modifies growth and mortality hazards and is never
an event. The kernel writes `PackedDamage` and tpa through P3A's `StandView` and returns a `StepWitness`, so §27's
F-11 balance closes across disturbances (INV-RISK-5). Output is `ModelledUncalibrated` until scored against FIA
remeasured mortality (B6 §3.7). Bark thickness, green MOR, a wood pyrolysis and char-rate card, and fuel particle
constants are FrankenSim card asks owned by §32. Until they land, they are `Assumed` (E158; E164; B6:312).
Wildfire and prescribed-burn stem injury reads the §32.8 `WS-CHAR` surface (FMT-SURF-1) at the §14 record's bark
thickness as a contrast input only (FS-17, `BD-691`): an off-grid query refuses 533, and an absent or unadmitted
surface keeps the injury term `Assumed` with its flip margin.

**Contrast lane** (`contrast`; ships at M3 only if KILL-RISK-PHYS does not fire). Rothermel surface spread and Van
Wagner crown initiation run on LANDFIRE FBFM40 and canopy fuels. The output is paired `ResponseModifier`s only.
Spread stays downstream until FrankenSim's Component contract reaches v1 (OPEN-RISK-4).

**Windthrow** (FS-08; ForestGALES roughness method). Per stand and arm (SI units), `h` is the mean height of the 40
largest-dbh stems/ac, spacing `D = (4,046.86/Σtpa)^½` m, and the member's `area_index` is
`λ = Σ tpa·½·cw·cd/4,046.86` (crown depth `cd = ht·cr_pct/100`). `HeightRatioBaseline` sets `d = 0.67h`,
`z0 = 0.10h`; `AreaIndexRaupach` (Raupach 1994) sets `d/h = 1 − (1 − e^−√(15λ))/√(15λ)`,
`u*/U_h = min(√(0.003 + 0.3λ), 0.3)` and `z0/h = (1 − d/h)·e^(0.193 − 0.4·U_h/u*)`. Neither caps `d` or `z0`: the
1 m cap is fs-atmo's, never called here (ADR-LIFT-02); only `d ≥ h` or `z0 ≤ 0` refuses. Both arms take the draw's
Wind `IntensityField` gust `U` at 10 m above their own `d`: `u* = 0.4·U/ln(10/z0)`, base moment
`M = G·f_edge·ρ·D²·d·u*²` (`ρ = 1.226 kg/m³`). A stem fails when
`M > min(C_reg·SW·wet_root_anchorage, defect_factor·MOR·π·dbh³/32)` (`SW` green stem mass; §32 green MOR). The
modifier is failed basal area, B over A. `f_edge` applies inside the card's zone from the windward edge
(`edge_dist_m`) when the wind faces it within 45° (`edge_bearing_ddeg`), falling linearly to 1 as `acclimation_y`
reaches the card's period; `gust_reconfig` applies the card's crown streamlining; `wet_root_anchorage` and
`defect_factor` are ≤ 1 multipliers (1 = dry, sound). `cw`, `G`, `f_edge`, its zone and period, streamlining and
`C_reg` by species and soil are input-card values, `Assumed` until scored (OPEN-RISK-7).

**Fuel strata** (FS-17, research: `experimental/` code of `BD-895` on `BD-691`'s §15.4 types, after the M3 exit;
production §21 imports none; real burns stay under §28 authority). State per stand and draw: t/ac of litter, 1-h,
10-h and 100-h dead and live understory, and years since the last consuming treatment; `CBH` is the tpa-weighted
`0.3048·ht_ft·(1 − cr_pct/100)` m of the §14 list. Yearly `x' = x·e^−k + I` per stratum, so a load recovers as
`x_t = x* + (x₀ − x*)·e^−kt` toward `x* = I/(1 − e^−k)` (Olson 1963): the repeat-treatment decay. Each kind K scales
strata by `1 − c_K` and resets the clock (mastication shifts understory to 1-h/10-h; a fuel break holds the card's
maintained load); a thin adds `s` t of slash per removed green t unless its `WastePolicy` removes it. On one declared
fire-weather draw each arm, no-treatment included, runs Rothermel on its loads (cover-class FBFM40 parameters) and
Van Wagner's `I₀ = (0.010·CBH·(460 + 25.9·FMC))^1.5` kW/m; a break stops spread only if at least the card's multiple
of flame length `0.0775·I^0.46` m wide. The modifier, keyed by both arms' `FuelTreatmentSpec`s and never a production
`ResponseModifier`, is fire-killed volume (`damage`), B over A; same-year burn mortality sits beside it, never
netted. `k`, `I`, `c_K`, `s`, FMC and that multiple are an FS-17 fuel card (§32.5; schema here; `Assumed`).

**Absence** (`survey`, FS-07). Consumes P2 §7.4 `SurveyLikelihood` (`FMT-SURVEYLIK-1`). Every `A2` survey inside
extent and season updates survey-time belief continuously for any known `q > 0` (handling `f`, effort uncertainty
and correlated repeat visits), then propagates forward via `OccupancyTransition` (`p' = p(1−ε) + (1−p)γ`, or a
declared sensitivity band). `ClearancePolicy` (`q_min = 0.5` default, coverage, `DecayLaw` expiry, mandatory
resurvey, OPEN-RISK-2) gates operational clearance only; an action can stay blocked while historical belief remains
updated. IDS without extent is `A0`; zero/unknown sensitivity (e.g. unqualified post-2024 IDS or FS-1 aerial
negatives, E270, OPEN-RISK-3) is `A1`. Partial-unit negatives split support first; drought-versus-insect attribution
refuses P2's 104, naming the separating measurement.

**Salvage and transmission.** Destroyed timber is `damage`; stain/insect degrade is §17 `DegradeRule`. Other E216
channels are `TransmissionKernel`s: flooded roads → `Access` (§17), idled mills/utilities → `Mill` (§18), salvage
glut/shortage → lagged `Market` (§19), crews → `Contractor` (§17), insurance capacity → `Insurance` (`CapacityPath`).
Kernels stay `Assumed` with flip margins (OPEN-RISK-6) until a passing event-window test on a resolving stream (TTPT
for Southern stumpage, post-M4 per PM-6).

**Insurance** (`insure`). Deductible, limit, exclusions and insurer share s are Contract claims. Scenarios apply
exclusions first, then `min(remaining limit, s × max(0, eligible − deductible))` in the declared `order`
(any other order → `Indeterminate`; the limit remaining is per policy year and draw).
`LossTriple` (World economic, Contract eligible, World recovery) never nets. Premium/capacity follow `CapacityPath`
(`Assumed` + flip margin, OPEN-RISK-5; calibrated asks refuse P2 213). Self-insurance evaluates on the same draws;
write-offs/recoveries feed §25.

**Correlated losses.** Joint draws keyed by S0 `ScenarioIndexRef` / `ScenarioDrawId` (§8.4, §12.4; never importing K4
`ScenarioIndex`, §31.5) yield `NonAdditive` portfolio quantiles/CVaR via `portfolio_cvar`: same-basis losses sum per
draw; `CVaR_α` is the exact-`Ratio` weighted mean of the worst `1 − α` mass splitting the boundary atom (rendered via
§8.4 `Rounding`: `HalfEven` display, `Ceiling` upper bound); breach is strict weight above `threshold` (20 draws,
worst 20, 10, rest 0 → `CVaR₀.₉₀ = 15/1`, `breach_prob = 1/20` at threshold 10, `r5_C_checks.py`). If `threshold` or
`cvar` exceeds `EventSetManifest.record_max` for any in-scope hazard with `JointLossTable.uu == None`, refuse 490/3
(P2 INV-CLAIM-2). Mitigations value by paired change in `CVaR₀.₉₀` and breach probability net of cost.

### 21.6 Types and interfaces (DESIGN)

```rust
// DESIGN — fforest-hazard. All persisted; EventSetManifest is FMT-EVENTSET-1 (P-8 JSON,
// derive_key("FMT-EVENTSET-1") without digest). M3: TransmissionKernel onward.
// Import S0 TimeInterval, PackedDamage and HazardShift from §8.4. Fit the hazard generator here at M2.
pub enum WindKind { Hurricane, Convective, Derecho }
pub enum HazardKind { Fire, Wind(WindKind), Ice, Insect(AgentId), Disease(AgentId),
    Drought /* modifier, never an event */, Flood }
pub struct SourcePin { source: SourceId, snapshot: Digest32 }
pub struct TrendFamilyId(pub Digest32); // CAS digest of a versioned trend family
pub struct LineageKey(pub Digest32); // derive_key("FMT-EVENTSET-1/lineage") over P-8 [source, event, year, region]
pub enum EventSource { Backbone { block: u16 }, Generator { draw: Digest32 }, Tail { refclass: RefClassId }, Trend }
pub struct IntensityField { measurand: MeasurandId, artifact: Digest32 }
pub struct EventSetManifest { window: Interval<u16> /* 1984..=2025 */, block_years: u8 /* 2 | 3 */,
    region: AnalysisRegionId, sources: Vec<SourcePin>, held_out: Vec<LineageKey>,
    held_out_content_digests: Vec<Digest32> /* sorted derive_key("FMT-EVENTSET-1/event-content") */,
    record_max: Vec<(HazardKind, ExactQty)> /* max single-block regional loss on window */,
    absent: Vec<(SourceId, u16, AbsenceClass)> /* e.g. LCMS 1984 = A0 */, digest: Digest32 }
pub struct DisturbanceEvent { id: EventId, kind: HazardKind, footprint: FootprintRef, intensity: IntensityField,
    valid: TimeInterval, source: EventSource, placement: PlacementMatch, lagged_from: Option<EventId>,
    lineage: Option<LineageKey>, content_digest: Digest32 /* P-8 [kind, atoms, measurand, valid, region] */ }
pub struct DisturbancePath { id: DisturbancePathId, events: Vec<DisturbanceEvent>, generator: Digest32 }
pub struct OccurrenceProcess { hazard: HazardKind, region: AnalysisRegionId, rate: ClaimRef, persistence: Ratio }
pub struct SizeLaw { hazard: HazardKind, body: DistSpec, splice: ExactQty, tail_uu: UuTerm }
pub struct CopulaSpec { family: String, params: Vec<Ratio>, declared: bool }
pub struct ClusteredHazardGenerator { // confirmation worlds only (ADR-RISK-01)
    occurrence: Vec<OccurrenceProcess>, size: Vec<SizeLaw>, dependence: CopulaSpec,
    trend: Option<TrendFamilyId>, fitted_on: Digest32 }
pub enum WindProfileMember { HeightRatioBaseline, AreaIndexRaupach { area_index: Ratio } } // FS-08
pub struct WindExposureSpec { pub profile: WindProfileMember, pub edge_dist_m: Qty, pub edge_bearing_ddeg: u16,
    pub acclimation_y: u16, pub gust_reconfig: bool, pub wet_root_anchorage: Ratio, pub defect_factor: Ratio }
pub struct ResponseModifier { treatment: TreatmentKind, hazard: HazardKind, effect: Interval<Ratio> /* mult */,
    evidence: EvidenceClass /* <= Estimated */, benchmark: Option<BenchmarkCaseId> }
// OccupancyTransition and ClearancePolicy are K0 fforest-claim::absence (BD-047, M0), imported here
pub struct OccupancyTransition { pub colonization: Interval<Ratio>, pub extinction: Interval<Ratio> } // FS-07
pub struct ClearancePolicy { pub q_min: Ratio, pub min_coverage: Ratio, pub decay: DecayLaw } // clearance only
pub struct EffortRecord { survey: SurveyId, extent: FootprintRef, season: TimeInterval, agent: AgentId,
    q_detect: Option<Ratio> /* [0,1]; None/0 => A1 */, false_pos_rate: Ratio, correlated_group: Option<Digest32>,
    transition: Option<OccupancyTransition>, clearance: ClearancePolicy /* OPEN-RISK-2 */ }
pub enum Channel { Market, Contractor, Access, Mill, Insurance }
pub struct TransmissionKernel { id: KernelId, from: HazardKind, to: Channel,
    lag: Interval<Days>, effect: Interval<Ratio>,
    evidence: EvidenceClass /* Assumed until scored */, uu: UuTerm }
pub struct Exclusion { clause: String, scope: HazardKind }
pub struct TermsVersion(pub u32);
pub struct InsuranceTerms { policy: PolicyRef, deductible: Money, limit: Money, exclusions: Vec<Exclusion>,
    insurer_share: Ratio, version: TermsVersion, order: Vec<TermStep> } // Contract; order as declared
pub enum TermStep { Exclusions, Deductible, Share, Limit } // modelled order; any other → Indeterminate
pub struct RetentionPolicy { self_insured_retention: Money, layers: Vec<InsuranceTerms> } // Contract
pub struct LossTriple { economic: ClaimRef /* World */, policy_eligible: ClaimRef /* Contract */,
    recovery: ClaimRef /* World receivable */ } // never netted
pub struct CapacityPath { id: CapacityPathId,
    by_year: Vec<(u16, Interval<Ratio> /* rate */, Interval<Money> /* limit */)>,
    after_loss: Interval<Ratio>, flip: FlipMargin } // Assumed, OPEN-RISK-5
pub struct DamageClaim { salvageable: ExactQty, unrecoverable: ExactQty, consumed: ExactQty } // INV-RISK-5
pub struct PlacementMatch { region: AnalysisRegionId, cover: CoverClassId, terrain: TerrainClassId,
    edge_bearing_ddeg: Option<u16> }
pub struct DrawLoss { pub draw: ScenarioDrawId, pub weight: Ratio, pub loss: ExactQty } // sum w = 1
pub struct JointLossTable { pub index: ScenarioIndexRef, pub measurand: MeasurandId,
    pub draws: Vec<DrawLoss>, pub record_max: Option<ExactQty>, pub uu: Option<UuTerm> }
pub struct MarginalLossInput { pub unit: UnitId, pub measurand: MeasurandId, pub quantiles: Vec<(Ratio, ExactQty)> }
pub struct TailSummary { pub index: ScenarioIndexRef, pub alpha: Ratio, pub cvar: Ratio,
    pub breach_prob: Ratio, pub threshold: ExactQty, pub beyond_record: bool, pub uu: Option<UuTerm> }
pub fn portfolio_cvar(table: &JointLossTable, alpha: Ratio, threshold: ExactQty) -> Result<TailSummary, Refusal>;
pub fn portfolio_cvar_from_marginals(_: &[MarginalLossInput], _: Ratio) -> Result<TailSummary, Refusal>; // 123/3
pub fn check_confirmation_lineage(manifest: &EventSetManifest, path: &DisturbancePath)
    -> Result<(), Refusal>; // P4 619/3 on Backbone, held_out LineageKey or held_out_content_digests match
pub fn damage(ctl: &KernelCtl, s: &mut StandView<'_>, ev: &DisturbanceEvent)
    -> Result<(DamageClaim, StepWitness), Refusal>;
// Digest32 newtypes: EventId = H(draw ‖ hazard ‖ occurrence); FootprintRef = §13.4 CAS atom-set ref.
// EventId is shared with §23 (fforest-core::ids).
```

RNG keys derive from event id, family, member, entity and occurrence.

### 21.7 Invariants, guards and refusals

- **INV-RISK-1.** Confirmation clusters come only from the fitted generator. `check_confirmation_lineage` refuses
  P4 FFOREST-REF-619 (exit 3) whenever any confirmation event carries `EventSource::Backbone`, matches
  `EventSetManifest.held_out` by `LineageKey`, or matches `held_out_content_digests` by canonical
  `content_digest` (recomputed under `derive_key("FMT-EVENTSET-1/event-content")`, catching re-encoded held-out
  events under a changed `SourcePin` or container).
- **INV-RISK-2.** Each historical (calibration or discovery) joint draw uses one block index on the common window
  across every region. A confirmation draw uses one generator draw id with coupled innovations and no source block or
  held-out identity. No world presents events from different historical years as co-occurring.
- **Beyond-record UU** applies P2 §7.5 INV-CLAIM-2 to decision-facing loss beyond the observed maximum.
- **INV-RISK-4 (FS-07).** A survey negative updates historical occupancy belief only inside its extent and season
  for any admitted known sensitivity `q > 0` (via `FMT-SURVEYLIK-1` + `OccupancyTransition`), never for `A0`/`A1`
  (zero/unknown sensitivity). Operational action clearance separately enforces `ClearancePolicy` (`q ≥ q_min`,
  coverage and non-expired `DecayLaw`, P2 G-ABS).
- **INV-RISK-5.** Every `damage` call returns a `StepWitness` (INV-GROW-2): killed live volume is mortality, and the
  `DamageClaim`'s salvageable, unrecoverable and consumed parts sum to it within the 10⁻⁶ relative residual (a
  residual is P3A's 701).

| Code | Guard | Name | Exit | `fix_cmd` / `fix_hint` |
|---|---|---|---|---|
| FFOREST-REF-123 | G-RISK-2 | TailFromMarginals | 3 | `fforest risk cvar --world <w>` / joint draws only |
| FFOREST-REF-127 | G-RISK-6 | PlacementOutsideMatchedClass | 3 | `fforest risk placement show <event>` |
| FFOREST-REF-402 | G-RISK-5 | ContrastOnly | 3 | `fforest risk contrast --treatment <a> --vs <b> --draw <d>` |
| FFOREST-REF-403 | G-RISK-4 | StaleHazardLandscape | 6 | `fforest risk vintage show --unit <u>` |
| FFOREST-REF-424 | KILL-RISK-PHYS | ContrastWithdrawn | 3 | null / use elicited or literature response cards |
| P2 490 | G-RISK-7 | UnbudgetedUnknowns | 3 | null / attach a REFCLASS row or a flip margin |
| P2 122 | G-RISK-3 | AbsenceNotEvidence | 3 | `fforest risk absence show --agent <a> --unit <u>` |
| P2 491 | G-RISK-1 | NoClaimWording | 3 | null / render the hazard claim with its state |
| P4 619 | INV-RISK-1 | raw block or held-out leak | 3 | `fforest risk eventset show <d>` / no blocks or holdouts |

Guard triggers are in PART-REGISTERS.

### 21.8 Verbs and agent view

**Verbs.** `fforest risk eventset build --region R --window 1984-2025 --block 2|3`;
`fforest risk eventset show <digest>` (blocks, A0 cells, held-out keys and content digests, not raw content).
`fforest risk generator fit --manifest <digest>` (fidelity versus GATE-RISK-BACKBONE-01);
`fforest risk contrast --treatment A --vs B --draw D`. `fforest risk absence show --agent X --unit U`;
`fforest risk placement show <event>`; `fforest risk vintage show --unit U`;
`fforest risk cvar --world W --alpha 0.90 --threshold <claim>` (where `<claim>`
is a registered `ClaimId` or typed `<value>:<unit>` literal on the world's `MeasurandId`; `e2e/risk_cvar.sh` checks
NDJSON keys `scenario_index`, `alpha`, `cvar`, `breach_prob`, `threshold`, `beyond_record`, `uu_kind`, `refusal_code`;
WP-11 `BD-580` registers the M2 `fforest risk *` rows in `registries/verbs.toml`; WP-15 `BD-804` registers
contrast, insurance and transmission at M3, after their kernels `BD-474`/`BD-475`, and writes their adapters).
`fforest risk insurance scenario --terms T --retention R` (T an `InsuranceTerms` claim, R a `RetentionPolicy` claim);
`fforest risk transmission show <kernel>`.

**Agent view.** Refusals 123, 402 and 490 guide to joint, contrast and UU paths via `next_actions`. **May:** build
discovery fixtures, fit generators, query risk, prepare salvage effects. **May not:** open sealed truth, read held-out
content, or set computed evidence classes.

### 21.9 Gates, kills and bets

| Gate | Pass condition | Arithmetic or basis | When |
|---|---|---|---|
| GATE-RISK-TAIL-01 | G-RISK-2 refuses 100% of ≥ 50 marginal-sum requests; §21.5 joint control = `15/1` | 0/50 IID < 5.82% | M2 |
| GATE-RISK-BACKBONE-01 | k means and lag covariances, each in a (1 − 0.05/k) block CI | P ≥ 0.95 at spec | M2 |
| GATE-RISK-ABS-01 | 0/200 guard misses; 20/20 A2 controls pass; 0 lineage leaks | 0/200 < 1.5%; 0/20 < 13.92% | M2 |

- **Bounds** (App. D.6; `p3c_r3_numbers.py` §3). Zero-failure gates test deterministic guards: a correct one passes
  with P = 1, and one missing at 1 − 0.05^(1/n) passes with 0.05.
- **GATE-RISK-ABS-01 battery** (DESIGN; primary `ClaimType::KnownAnswer`, with `INV-RISK-1` lineage scan recorded as
  a required measurement predicate in `FMT-GATEREC-1`, §35.1; `r6_P3AC_checks.py`). *IID generator (`SeedRoot` domain
  `"GATE-RISK-ABS-01/v1"`, Philox; `p ~ U(0.1, 0.9)`, half `f = 0` / half `f ~ U(0, 0.05)`, `q_min = 0.5`,
  `min_coverage = 0.8`):* **200 guard cells** in 4 equal strata of 50 — (1) 50 outside `extent` (`q ~ U(0.5, 0.95)` →
  0 belief updates, clearance `122`), (2) 50 outside `season` (`q ~ U(0.5, 0.95)` → 0 belief updates, clearance
  `122`), (3) 50 `A0`/`A1` (25 missing extent `A0`, 25 `q_detect = None` or `0` `A1` → `NotObservable`, 0 updates,
  `122`), (4) 50 `A2` inside extent/season failing `ClearancePolicy` (25 with `q ~ U(0.05, 0.49)` updating historical
  `FMT-SURVEYLIK-1` posterior continuously while refusing clearance `122`; 25 with `q ~ U(0.5, 0.95)` past `DecayLaw`
  expiry or coverage `~ U(0.2, 0.79)` retaining historical posterior while refusing `122`). Pass requires 0/200 guard
  misses (CP 95% upper bound 1.487% < 1.5%). *Lawful `A2` negative controls (20, same Philox stream):* inside extent
  and season, `q ~ U(0.5, 0.95)`, coverage `~ U(0.8, 1.0)`, unexpired `DecayLaw`, 1–3 visits (half correlated group),
  `γ, ε ~ U(0, 0.2)` → 20/20 update posterior to exact `FMT-SURVEYLIK-1` + `OccupancyTransition` and grant clearance
  (0 false `NotObservable`/`122`, blocking always-`NotObservable` or always-`122` implementations; CP 95% 13.911% <
  13.92%). *Fixed controls:* FS-07 known answers (`p=0.5, q=0.4, f=0 → 3/8`, two repeats `→ 9/34`, clearance `122`;
  `p=0.3, q=0.8 → 3/38`, `γ=0.2, ε=0 → 5/19`) plus 3 planted `INV-RISK-1` leaks (raw `EventSource::Backbone` block,
  verbatim `held_out` `LineageKey`, re-encoded held-out event with changed `SourcePin` matching
  `held_out_content_digests` → 3/3 refuse P4 `619`/exit 3) and 1 clean generator draw passing
  `check_confirmation_lineage`. *Scope of bounds (App. D.6):* attribute the < 1.5% (0/200) and < 13.92% (0/20) caps
  strictly to the tested synthetic strata of `"GATE-RISK-ABS-01/v1"`; fixed cases certify their observed counts only.
- **GATE-RISK-BACKBONE-01.** Its k checks (region × hazard means; lag-1 and lag-2 cross-hazard covariances, on
  complete same-support year pairs) are registered at level 1 − 0.05/k each, so a generator at spec passes all with
  P ≥ 0.95 under any dependence; at k = 6 a value 4.3 SEs off fails with P ≥ 0.95 (normal approximation). Each SE
  combines the held-out block-bootstrap SE with the simulation SE of the registered draw count; until the card
  registers both (OPEN-RISK-7), the M2 run is a predeclared NotApplicable (no admitted card) and the generator
  stays Assumed with no fitted release. Tails are lower bounds.
- **KILL-RISK-PHYS.** A 41-case benchmark table is registered before code. Each case holds a treatment
  pair, hazard, outcome measurand, interval and source (a citation, or an `Elicited` record from a named specialist);
  a case is unambiguous when its interval excludes zero. Equations are §21.5's; input values and case matching are
  OPEN-RISK-7's.
  The risk maintainer curates it by M2, and fewer than 41
  cases means the fallback. The lane survives only with 0 unambiguous sign inversions and ≥ 34 of 41 in band: an
  in-band rate of 0.9 passes with P = 0.952 and 0.7 with 0.046. *Fallback:* elicited or literature
  `ResponseModifier`s only; `contrast` does not ship. While the latest KILL-RISK-PHYS assessment shows it fired,
  `risk contrast` refuses 424 ContrastWithdrawn (exit 3), every risk envelope lists the fallback in `fallbacks_active`,
  and insurance scenario and transmission show keep serving.
- **KILL-RISK-BACKBONE.** Fires when the analysis region has fewer than 10 landscape-years on 1984–2025 with
  damage ≥ 1% of its area. *Fallback:* a declared dependence family, run as a misspecification class with a flip
  margin, while the backbone keeps marginal CAL only.
- **BET-RISK-1** (from BET-B6-1; M3). Backbone calibration, tail UU and bounded modifiers survive widening by one
  class. *Falsifier:* in > 50% of ≥ 20 planted cases, a base-world winner loses to status quo with one class added.
- **BET-RISK-2** (IW-08; M3). Correlation changes decisions. *Falsifier:* `IndependentDraws` gives the same ranking,
  and a same-basis CVaR₀.₉₀ within the pre-registered tolerance (OPEN-RISK-8), on FS-1 and FS-3. If it does, the
  copula is dropped.

### 21.10 OPEN

| OPEN | Question | Owner | Deadline | Fail-closed default |
|---|---|---|---|---|
| OPEN-RISK-1 | damaging landscape-years per region, incl. BC | hazard maint. | M1 | KILL-RISK-BACKBONE fallback |
| OPEN-RISK-2 | P2 OPEN-CLAIM-1 clearance & transition default | hazard maint. | M2 | clearance q_min = 0.5, expires 1 season; belief via FMT-SURVEYLIK-1 |
| OPEN-RISK-3 | Southern Region aerial surveys 2024–2026 [U] | data lane (§33) | M2 | FS-1 aerial negatives = A1 |
| OPEN-RISK-4 | upstream home for a wildland spread law | owner + FrankenSim | M3 | downstream `contrast` only |
| OPEN-RISK-5 | insurance premium and capacity data (none free) | risk maint. | M3 | `Assumed` scenarios only |
| OPEN-RISK-6 | lag and effect intervals per transmission channel | risk maint. | M3 | unscored; flip margin shown |
| OPEN-RISK-7 | generator card (§21.4); contrast inputs (§21.5) | hazard maint. | M2 (M3 contrast) | `Assumed` generator; no fitted release or `contrast` |
| OPEN-RISK-8 | CVaR₀.₉₀ materiality tolerance for BET-RISK-2, per fixture | owner | M3 | bet Pending; copula kept |

### 21.11 What it does not claim

No absolute stand-level burn, blowdown or mortality probability under novel treatment or climate; no beyond-record
return period; no pest absence without a sensitive survey; no drought-versus-insect attribution; no insurance price,
capacity or claim; no transmission calibrated before its test; no "fire-safe", "low risk" or "resilient" label.

## 22. Carbon and ecosystem markets

### 22.1 What it owns and decisions served

**Owns (DESIGN).** M3 carbon projects, pinned renderers, buffer/reversal ledger, sealed paired branches and §20 rights
compatibility. Before M3, carbon claims are unknown (H-B5-B). Decisions include enrolment, longer rotations, easements
and lease coexistence. §20 owns HBU sales.

**Protocol evidence.** CAR v5.1 (adopted 2023-07-20, AUD02-C098; §§3.4–3.5, §8.3–8.4, checked 2026-11-28) is pinned
in §22.4; it separates the 100-year crediting period from rolling 100-year permanence monitoring/verification after
*each* issuance and post-final-issuance record retention (FS-11; an issuance at project year 20 runs monitoring to
year 120, not year 100). For v5.0, QR_y <
0 is reversal, and Table A.11 defaults other catastrophic risk to 3%. Long-lived wood-product change is weighted 80%
(0.2 t market response, X6 A-11). v5.1 carryover is [U] under OPEN-CARB-1. CAR, ACR and Verra texts are copyrighted
(E282). FSC search is beta, SFI exports are limited and Verra has no bulk export (R6 §1.11). VM0045 uses FIA matched
controls [U]. Badgley et al. (GCB 28:1433–1445) link regional baselines and selection of higher stocks to
over-crediting. FS-1's stylized 5–15-year extension ([S], P01-C07, no leakage or reversals) breaks even at
$4.7–21.5/tCO2e gross or $9–28 net of 20% buffer and $3/ac/yr cost. Net $/ac/yr runs −1.5 to −34 at $7.75/t and −17 to
+10.6 at $18.25/t. Value = net carbon NPV − forgone timber NPV − option cost.

### 22.2 Verdicts on method

In §22.3's *Rejected:* lines.

### 22.3 Decisions

- **ADR-CARB-01 — Three measurand families.** Stocks and stock changes are World. Credits, buffer contribution and
  leakage deduction are Contract: `f_rule@edition(World inputs, attested Category inputs)`. Baseline, additionality
  and true leakage are Counterfactual. A human-act Category input caps evidence at its own (NL-3). *Why:* a protocol
  number must not become a climate fact (H-B6-E). Stocks, credits and additionality answer different questions on
  different support, so each keeps its own ceiling. *Rejected:* one carbon figure per project, which mixes the three.
- **ADR-CARB-02 — Renderer determinism is not claim evidence.** `DeterminismClass::Exact` describes the transform.
  EvidenceClass and CalibrationFlag come from the weakest input (P2 §7.4; NL-1, NL-2; E022). *Why:* exact arithmetic
  on an assumed input stays assumed.
  Determinism makes a render replayable, not observed. *Rejected:* calculator output as evidence (H-B6-B), which
  upgrades assumed inputs.
- **ADR-CARB-03 — The first renderer is `car_fpp_v5_1`,** pinned in §22.4's first row. `car_fpp_v5_0` is only an
  edition-change fixture. Only hash and locator are committed (E282). *Why:* v5.1 is CAR's current edition,
  and a pinned hash makes an edition change a new row. The v5.0 fixture then catches edition mixes. *Rejected:* ACR,
  VM0045 or WA first, whose texts are unread (OPEN-CARB-2).
- **ADR-CARB-04 — Counterfactuals live only in sealed paired branches.** `branch(world, at, intervention)` uses the
  same S0 `ScenarioIndexRef` draw, and only the harness opens both arms (§27; `flife branch`, E099). Integrity gap =
  credits issued − paired-branch additional tonnes. True leakage runs through §19's wood basket, against the rule's
  constant. Both are reported, and neither is rewarded. *Why:* a real baseline is unobservable (401), and only a
  sealed world holds both arms. Pairing on one draw cancels shared noise, and keeping the gap out of rewards stops it
  becoming a target. *Rejected:* a matched-control baseline (VM0045) as truth; it is a `Derived` estimate with
  structural UU (B6 §3.5).
- **ADR-CARB-05 — Two triples, never reconciled.** Credit triple: World stock change, Contract credits, and
  Counterfactual additional tonnes (sealed only). Reversal triple: Contract buffer, the §21 stochastic reversal
  estimate,
  and the §25 accounting provision. *Why:* each member answers a different question: what changed, what the rule
  credits,
  what was additional; what the contract withholds, what may be lost, what accounting provides. Merging lets one
  answer
  stand in for another at release. *Rejected:* one reconciled carbon balance, which lets a buffer or provision stand
  in
  for an issued credit at release (128).
- **ADR-CARB-06 — Rights bundles.** A parcel is a bundle of rights with a registered compatibility matrix. Value is
  the highest NPV among compatible bundles, and §20's HBU economics share the matrix. *Why:* exclusive uses share
  acreage
  and can foreclose each other for decades, so adding them counts an acre twice. "Headline optionality" is a named
  weak
  model. *Rejected:* additive stacking (124; IW-10), which double-counts mutually exclusive acreage across uses.
- **ADR-CARB-07 — Income classes.** Every non-timber stream is `Recurring`, `Optional` or `FiniteMonetization`, as a
  Contract claim on World inputs. An unsigned or undated pipeline item is an `Assertion`. *Why:* a finite sale must
  not
  read as recurring income (§25 QoE class 2). Documentary status separates an enforceable payment from an opportunity
  and
  keeps the pipeline visible. *Rejected:* one "other income" line, which conflates finite land sales with recurring
  rent
  and unsigned prospects with executed contracts.
- **ADR-CARB-08 — Enrolment and easements are R3 actions,** with per-effect human authority (dual where the class
  requires it) (B7 T5; a one-owner deployment has no dual classes, OPEN-AUTH-8). *Why:* commitments run for decades,
  past any mandate review period. Per-effect authority binds tract, edition and instrument when committing.
  *Rejected:* release under a standing mandate, which cannot see each new encumbrance.
- **ADR-CARB-09 — The reversal class is a determination.** Sealed worlds classify reversals from their true cause. In
  reality the class is a registry act, and the system shows only the candidate cause and its evidence (OPEN-CARB-3).
  *Why:* the class decides who pays (buffer or operator), and the registry decides it. The candidate cause still
  helps the operator. *Rejected:* a modelled class, which would shift liability without authority.

### 22.4 Renderers, ledger and sealed-branch sizing

**Protocol registry** (`registries/protocols.toml`, `FMT-PROTOCOL-1`, `BD-477`, §22.6; §30.6 TOML `[[protocol]]`
matching `ProtocolRow`, P-8 JSON hashed under `derive_key("FMT-PROTOCOL-1")`). The `car_fpp_v5_0` mix-negative fixture
uses issuer car, edition 5.0, adopted 2019-10-16, status Fixture, locator `urn:fforest:fixture:car-fpp-v5-0` and
SHA-256 of the ASCII bytes `car_fpp_v5_0`. `car_fpp_v5_1` is Pinned at M3 (adopted 2023-07-20, AUD02-C098; PDF file
date `7.14.2023`) to
`https://climateactionreserve.org/wp-content/uploads/2023/07/Final_Forest_Protocol_V5.1_7.14.2023.pdf`, SHA-256
`a852c03d7a4bfd79e54a34f68bf4a2c0d86f56a128f065e4af6ea1aa908be9db`. OPEN-CARB-1 admits equations, units, signs,
eligibility, rounding and boundaries with §22.9 cases. Until then `show` returns the pin, `render` refuses 125 and
GATE-CARB-01 stays Pending until KILL-CARB-RENDER. Code 125 covers mixed, unregistered and pinned-unadmitted editions
(`e2e/carbon_render.sh`). ACR IFM, CARB 2015, VM0045, BC and WA are [U] until pinned.

**Carbon ledger.** Stand/project pools track transfers to HWP and emissions; flows derive from §14 growth, §21 damage
and booked harvest. Residual → P2 101 (exit 8), unbooked harvest → 711, and plot disagreement → 215. Plot+allometry
stocks are ≤ `ModelledCalibrated` and carry edition (NSVB since 2023-09 vs CRM, ADR-GROW-10; mixed editions refuse
113; protocol edition wins [U]). Reversals track per vintage block (§21 draws in Sim, observed declines in Real,
classified by registry act) with buffer and avoidable-reversal exposure (v5.0: Reserve retires buffer for unavoidable;
operator surrenders for avoidable incl. harvest/overestimation [U v5.1], valued at `Assumed` price, OPEN-CARB-4).
Exposure is a Contract claim in tCO2e. **Clocks and permanence** (FS-11; DERIVATION): `CarbonProject.clocks` tracks
calendar-aware crediting, per-issuance rolling 100-year monitoring/verification, verification cadence, post-final
record retention, termination and land transfer (transfer never silently erases liability; a last-issuance correction
updates descendant §23 obligations and §20 terminal valuation of remaining monitoring/reversal burden). Cumulative
100-year failure `1 − (1 − p)^100` = 0.260 at 0.3%/yr, 0.634 at 1%/yr.

**Sealed-branch sizing** (DERIVATION, `planning/repro/r4_p3c_checks.py`). Freeze the case and credited tonnes C > 0.
Use independent world draws of paired d = credits − additional tonnes. A disjoint pilot of 50 pairs gives sample SD
sₚ. Under normal independent pairs, SD_upper = sₚ·√(49/χ²₀.₀₅,₄₉), with factor ≈ 1.201722 (OPEN-CARB-5). Freeze N =
max(50, ⌈(SD_upper/(0.04·C))²⌉) using the unrounded factor: N = 625 at SD_upper = C and 903 at sₚ = C. The 50-pair
minimum covers zero pilot variance and leaves at least 49 production degrees of freedom. If actual SD is at most
SD_upper, true SE is at most 0.04·C. Realized sample SE still varies (≈ 0.508 pass probability when actual SD =
SD_upper = C and N = 625). A gap-only target needs 10,000 pairs at |gap| = 0.1·SD and diverges at zero. Report
mean(d), sample SD/√N, N and case pool. GATE-CARB-02 checks sample SE against max(0.10·|gap|, 0.04·C). N above the
registered budget leaves the case Pending. Opening either branch outside the sealer refuses P4's 601 (exit 7).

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

- **Defaults and easements.** Recorded instruments override DESIGN defaults and may keep timber rights. Split
  easement basis by before-and-after appraisal (§25).
- **Bundle check & `registries/rights_compat.toml` (`FMT-RIGHTSCOMPAT-1`, `BD-481`).** Instances require equal
  `FootprintRef.landbase` (else P2 119/3) and intersect iff their sorted `(CellId, idx)` atom sets, read from the
  caller's `ResolvedFootprints` (§22.6), share ≥ 1 atom (`area_cm2 > 0`) and `TimeInterval`s overlap; disjoint
  supports coexist. §30.6 TOML `[[compat]]` (`a`, `b`
  `RightKind` strings `a <= b`, `rule` in `Coexist|Exclude|Constrain`, optional `requirement_id` iff `Constrain`,
  `source` `Default` or `DocRef` hex; P-8 JSON hashed with `derive_key("FMT-RIGHTSCOMPAT-1")`) seeds the 11
  `Timber × other` defaults above, self-exclusion (`Hbu`, `Solar`, `Wind`, `Carbon`, `Mitigation`), and
  self-coexistence (`Recreation`, `Hunting`, `TowerUtility`); unlisted non-Timber pairs yield `CompatOutcome::Unknown`
  unless overridden by `Instrument(DocRef)`. On overlaps: `Exclude` refuses 124; `Constrain(RequirementId)` passes to
  §20; conflicting instruments or `Unknown` return `Unknown` in `Advisory` and refuse 124 in `Enforce`.
- **Pipeline & ecological state (FS-16).** Dated LOI, option or signed lease qualifies as `Optional`; unsigned terms
  stay `Assertion` with zero recurring cash, and finite monetization reports separately for §25 QoE class 2. Water
  and biodiversity credits are Contract claims on measured/modelled ecological change (§14.4 `SiteCapitalState`,
  `BD-690`), never substitutes for underlying soil-water, hydrologic or habitat-connectivity state.

### 22.6 Types and interfaces (DESIGN)

```rust
// DESIGN — fforest-carbon (M3). All persisted; ProtocolRow is FMT-PROTOCOL-1; §7's MeasurandFamily, UuTerm,
// CalibrationFlag and P2 §12.4's DeterminismClass are reused; CivilDate, TimeInterval and Url are S0 (§8.4, §12.4).
pub struct IssuerId(pub String); // registry slug: car, acr, verra, carb, wa, bc
pub enum ProtocolStatus { Pinned, Admitted, Fixture, Unregistered }
pub struct ProtocolRow { id: RuleEditionId, issuer: IssuerId, edition: String, adopted: CivilDate, locator: Url,
    sha256: Sha256, status: ProtocolStatus }
pub struct CategoryInput { key: String, value: ClaimRef, attestation: HumanActId }
pub trait Renderer { // Exact transform; evidence from weakest input (ADR-CARB-02)
    fn render(&self, world: &[ClaimRef], attested: &[CategoryInput], ed: RuleEditionId)
        -> Result<Vec<Claim>, Refusal>; }
pub struct IssuanceClock { pub vintage: u16, pub issued_at: CivilDate, pub permanence_until: CivilDate,
    pub verification_cadence_y: u8, pub corrected: bool } // FS-11: +100 y calendar monitoring per issuance
pub struct CarbonClockSet { pub crediting: TimeInterval, pub issuances: Vec<IssuanceClock>,
    pub record_retention_until: CivilDate, pub termination_or_transfer: Option<CivilDate> }
pub struct CarbonProject { id: ProjectId, parcels: Vec<ParcelId>, protocol: RuleEditionId, start: ForestTime,
    clocks: CarbonClockSet, bundle: BundleId, vintages: Vec<VintageBlock> }
pub struct VintageBlock { year: u16, credits: ClaimRef, buffer: ClaimRef, avoidable_exposure: ClaimRef } // Contract
pub struct CreditTriple { stock_change: ClaimRef /* World */, credits: ClaimRef /* Contract */,
    additional: Option<ClaimRef> /* Counterfactual; SealedWorld only */ }
pub struct ReversalTriple { buffer: ClaimRef /* Contract */, stochastic: ClaimRef /* §21 */,
    provision: Option<ClaimRef> /* §25 FA */ }
pub enum Cause { Avoidable, Unavoidable }
pub enum ReversalClass { Sealed(Cause), Registry { cause: Cause, act: DocRef }, Pending { candidate: ClaimRef } }
pub struct DrawKey(pub Digest32); // S0 fforest-core::ids (BD-030, M0); keyed draw seed; harness only
pub struct BranchSpec { world: WorldId, at: ForestTime, intervention: InterventionId, draw: DrawKey } // S0 ids
// BranchRef = BLAKE3 derive_key("BranchRef") over the BranchSpec's §10.6 P-8 bytes (BD-046)
// Rights DTOs: S0 fforest-core::data_contract, built by BD-700 (M0); §17 and §20 hold only RightsBundleRef ids.
pub struct RightsBundle { parcel: ParcelId, as_of: ForestTime,
    rights: Vec<(RightKind, FootprintRef, TimeInterval, Option<DocRef>)> }
pub enum RightKind { Timber, Carbon, Easement, Hbu, Recreation, Hunting, Mineral, Water, Mitigation, Solar, Wind,
    TowerUtility }
pub enum IncomeClass { Recurring, Optional, FiniteMonetization }
pub struct IncomeStream { right: RightKind, class: IncomeClass, terms: ClaimRef /* Contract */,
    inputs: Vec<ClaimRef> /* World */, instrument: Option<DocRef> /* None => Assertion */ }
// fforest-carbon (K2, M3, BD-481): the FMT-RIGHTSCOMPAT-1 evaluator, its resolved inputs and its report.
pub enum Compat { Coexist, Exclude, Constrain(RequirementId) }
pub enum CompatSource { Default, Instrument(DocRef) }
// registries/rights_compat.toml [[compat]] row (FMT-RIGHTSCOMPAT-1); §22.5 gives its TOML flattening
pub struct CompatibilityRow { a: RightKind, b: RightKind, rule: Compat, source: CompatSource,
    reading: Option<HumanActId> } // attested reading an Instrument row needs (NL-3); None on Default rows
pub enum CheckMode { Advisory, Enforce } // Advisory returns Unknown; Enforce refuses 124
pub enum CompatOutcome { Coexist, Constrain(RequirementId), Exclude, Unknown }
pub struct PairVerdict { pub a: RightKind, pub b: RightKind, pub outcome: CompatOutcome }
pub struct BundleCheckReport { pub parcel: ParcelId, pub landbase: LandbaseId,
    pub verdicts: Vec<PairVerdict>, pub constraints: Vec<RequirementId>, pub unknown_pairs: u32 }
// K2 does no fs or CAS I/O (INV-CX-1): the §22.8 handler resolves every FootprintRef.atoms digest of the bundle
// through the K0 LandbaseView (§13.4 CoverageAtom) of its LandbaseId; an unresolved digest leaves its pairs Unknown.
pub struct ResolvedFootprints { pub landbase: LandbaseId, // must equal each FootprintRef.landbase, else 119
    pub atoms: BTreeMap<Digest32, Vec<(CellId, u16, u32)>> } // atoms digest → sorted (cell, idx, area_cm2 > 0)
pub fn check_bundle(bundle: &RightsBundle, resolved: &ResolvedFootprints, matrix: &[CompatibilityRow],
    mode: CheckMode) -> Result<BundleCheckReport, Refusal>;
```

### 22.7 Invariants, guards and refusals

- **INV-CARB-1.** INV-CLAIM-4 (P2 §7.5) holds for carbon, and a real-support Counterfactual is also always
  `NotCalibratable` and never reaches disclosure grade (P2's 234).
- **INV-CARB-2.** A renderer is pure: identical World inputs, Category inputs and edition give identical outputs.
- **INV-CARB-3.** The integrity gap and true leakage never enter a reward or a promotion rule.

| Code | Guard | Name | Exit | `fix_cmd` / `fix_hint` |
|---|---|---|---|---|
| FFOREST-REF-401 | G-CARB-1 | CounterfactualNotObservable | 3 | `fforest carbon triple --project <p>` |
| FFOREST-REF-125 | G-CARB-2 | RuleEditionMix (§22.4) | 3 | `fforest carbon protocol show <edition>` |
| FFOREST-REF-124 | G-CARB-3 | RightsBundleConflict | 3 | `fforest carbon rights bundle check --parcel <x>` |
| FFOREST-REF-128 | G-CARB-4 | TripleReconciled | 3 | `fforest carbon triple --project <p>` |
| P2 101 | G-CARB-5 | ConservationResidual | 8 | null / the pool residual and tolerance |

### 22.8 Verbs and agent view

**Verbs.** **Protocols:** `fforest carbon protocol list|show <edition>`; `fforest carbon render --project P --protocol
car_fpp_v5_1 --as-of T`. **Triples:** `fforest carbon triple --project P`; `fforest carbon reversal show --project P`.
**Rights:** `fforest carbon rights bundle check --parcel X [--mode advisory|enforce]` (default `advisory`; §20 picks
the highest NPV); `fforest carbon rights income list --class recurring|optional|finite`. **Enrolment:**
`fforest carbon enrol prepare --project P` prepares an R3 effect for §28 release. WP-15 `BD-582` registers all
`fforest carbon *` rows in `registries/verbs.toml`.

**Agent view.** DecisionCards (§26) use World and Contract leaves for credits, buffer, cash, forgone timber and
reversal exposure; asking "is it additional" refuses 401 (`next_actions` → Contract). **May:** render, compare
protocols, prepare enrolment. **May not:** open branches, set real reversal classes, or claim "verified"/"additional"
(`carbon_verification_claim` = false).

### 22.9 Gates, kills, bets and OPEN

| Gate | Pass condition | Arithmetic or basis | When |
|---|---|---|---|
| GATE-CARB-01 | v5.1 matches its oracle. Mixed or unadmitted render refuses 125 | independent oracle | M3 |
| GATE-CARB-02 | production paired SE ≤ max(10% of the gap, 4% of credits) | N frozen from the pilot (§22.4) | M3 |
| GATE-CARB-03 | 50/50 IID + 6/6 fixed incompatible refused (124); 20/20 IID + 6/6 fixed compatible pass | 0/50 < 5.82%; 0/20 < 13.92% | M3 |

- **GATE-CARB-01 & KILL-CARB-RENDER.** Once OPEN-CARB-1 admits v5.1 rule rows, the oracle covers 4 classes (positive
  net issuance, zero-stock/change, `QR_y < 0` reversal, buffer/HWP) plus 5 v5.0/v5.1 mix negatives (rule, stock,
  buffer, wood-product, attestation; all 125). **KILL-CARB-RENDER** fires at M3 if OPEN-CARB-1 misses or GATE-CARB-01
  fails. *Fallback:* `render` stays 125; `fforest-carbon` ships protocol pins, stock conservation, triples, rights
  bundles (GATE-CARB-03) and sealed branches (GATE-CARB-02); M3 closes on Fail + kill, deferring rendering to M4.
- **GATE-CARB-03 battery (`r5_C_checks.py`).** Calls `check_bundle` on `registries/rights_compat.toml`. *Fixed (13):*
  6 positives refusing 124 (Timber+Hbu, Timber+Solar, Carbon+Hbu, conflicting instruments, unlisted non-Timber in
  `Enforce`, same-atom Carbon+Carbon); 6 compatible/disjoint controls passing without 124 (Timber+Recreation,
  Timber+TowerUtility, Carbon+Timber `Constrain`, Hbu+Timber disjoint atoms, Solar+Timber disjoint `TimeInterval`,
  unlisted non-Timber in `Advisory` → `Unknown`); 1 cross-`LandbaseId` mismatch (119). *IID generator (`SeedRoot`
  domain `"GATE-CARB-03/v1"`, Philox; one synthetic `LandbaseId`; each bundle holds two rights whose atom sets
  reach `check_bundle` as `ResolvedFootprints`):* 50 overlapping incompatible/`Enforce`-unresolved bundles (a
  uniformly drawn `Exclude` or unlisted non-Timber pair sharing ≥ 1 atom and an overlapping `TimeInterval`;
  50/50 → 124; CP 95% miss < 5.82%) and 20 compatible/disjoint controls (a uniformly drawn `Coexist` or
  `Constrain` pair, or any pair with disjoint atoms or intervals; 20/20 pass, blocking always-124;
  CP 95% < 13.92%). Fixed cases certify their counts only.
- **KILL-CARB-CFBRANCH.** Fires when the gap is equivalent to 0 by two one-sided tests at α = 0.05 against ±0.15·C
  (a DESIGN materiality margin) in ≥ 27 of 30 cases frozen before any gap is seen, across ≥ 3 protocol × region
  cells. A case counts only if it meets GATE-CARB-02's SE target; a Pending case counts as not equivalent (X6 E-02).
  At SE = 0.04·C, with normal errors and independent cases, a true zero gap passes a case with 2Φ(2.105) − 1 = 0.965
  (≥ 27 of 30: 0.980), and a true 0.15·C gap with 0.05. *Fallback:* branches computed on demand only.
- **BET-CARB-1** (from BET-B6-2; M3). Typing keeps carbon decisions usable. *Falsifier:* the FS-1 card has a refused
  leaf on its decision path in > 50% of 50 plausible input sets.
- **BET-CARB-2** (IW-10; M3). Bundles change decisions. *Falsifier:* FS-1 and FS-3 decisions never differ from the
  additive model's. If so, only the refusal is kept.

| OPEN | Question | Owner | Deadline | Fail-closed default |
|---|---|---|---|---|
| OPEN-CARB-1 | v5.1 permanence, buffer, HWP, leakage rows; independent cases | carbon maint. | M3 | `render` → 125 |
| OPEN-CARB-2 | ACR, CARB 2015, VM0045, BC; WA 2026 (adopted, unread) | carbon maint. | M4 | unregistered → 125 |
| OPEN-CARB-3 | avoidable or unavoidable class in reality | owner | M3 | registry act only; cause shown |
| OPEN-CARB-4 | free credit-price series | data lane (§33) | M3 | `Assumed` tiers; P01 prices [S] |
| OPEN-CARB-5 | paired-SD bound beyond the normal model; draw budget | gym + carbon | M3 | χ² bound; else Pending |

### 22.10 What it does not claim

Not that a real project is additional, nor its true baseline or leakage; no verification, issuance, registry
acceptance or real reversal class; no gross credit price as value; no exclusive use added on top of the use it
excludes; no water, biodiversity or mitigation price without a contract.

## 23. Obligations: regulation, certification, consultation, sovereignty

### 23.1 What it owns and decisions served

**Owns (DESIGN).** `fforest-obligations` (M2, unlock `BD-801`): requirement registry, evidence-state matrix,
obligation automaton, exemptions, consultation records, legacy liabilities, and §28.11 ocap labels (pre-M2: hard
Landbase exclusions only, §13). **Decisions served:** permissibility (operable acreage, seasons, lead times),
road/wetland/species timing, certification/CoC adoption, acquisition indemnities, statutory signatures, and §18
mill/product requirement sets.

| Item | Fact | Anchor |
|---|---|---|
| CWA §404(f) | silviculture discharge exemption, with recapture | 33 U.S.C. 1344 (LII); X6 A-09 |
| ESA §10(a) | take "incidental to, and not the purpose of" lawful activity; "a conservation plan" | 16 U.S.C. 1539 |
| BC FRPA | s.29 free-growing; s.108 and s.108.2 relief after damage | X6 A-10 (s.108(8) partly [U]) |
| Species data | "Ranges are not occupancy. Rules change."; NLEB endangered 2023 | R6 §1.12 |
| BMP audits | Georgia 96.76% of 271 sites (2025); East Texas 88.2% of 142 | R6:206 |
| Oregon, NC | FPA notice; post-disturbance rules 2026-03-01; NC buffers [U] | report:488–490 |
| Legacy sites | drip pads, retorts, ponds, USTs [U]; indemnity "duration, cap and credit support" | report:492–494 |

**Base rates** (DERIVATION, B6 P§5, illustrative). **Relief is routine.** An obligation open T years, at annual
footprint disturbance p, re-opens with probability 1 − (1 − p)^T: 0.058 at p = 0.5%, T = 12, and 0.182 at p = 1%, T =
20. **Perfect forms are suspect.** Audited BMP rates of 88–97% mean 3–12% of sites depart, so an all-pass form set is
a warning sign (§24.7).

### 23.2 Verdicts on method

In §23.3's *Rejected:* lines.

### 23.3 Decisions

- **ADR-OBL-01 — Requirements are registered rule editions** (§23.4). Each row cites its
  instrument by locator and edition: statute, rule, manual, standard, permit, plan, easement or agreement. It carries
  one or more typed effects, since one permit can couple a buffer, a season and a notice: area exclusion (exact
  polygon coverage, §13), season, approval lead time, notification, cost or monitoring cadence. *Why:* "Rules change."
  (R6 §1.12), and an edition change can move operable acreage, seasons and lead times with no change in geometry.
  Typed effects make them quantities with basis, and old plans replay under their edition. *Rejected:* free-text
  rule notes, which carry no edition or effect.
- **ADR-OBL-02 — Law-bound feasibility is never priced; compliance costs enter economics once** (INV-P6, FS-13).
  A plan crossing a law-bound requirement is refused (409), naming the requirement and edition; no penalty,
  enforcement-probability or expected-fine term may relax feasibility (408). Conditional on lawful feasibility,
  every direct and opportunity cost of *satisfying* requirements (mandatory replanting, culverts, monitoring, permit
  fees via `RequirementEffect::Cost` / `CashItem::Obligation`) enters cash flow and capital allocation once with its
  authority and basis. A variance is a HumanAct changing the feasible set, never a bought breach. *Why:* priced
  breaches teach fine arbitrage (INV-GYM-4), whereas zeroing real compliance costs distorts rankings among lawful
  alternatives. *Rejected:* expected-fine breach relaxation (H-B6-F), which lets an optimizer buy a violation whenever
  harvest margin exceeds the expected fine; literal exclusion of lawful compliance costs, which ranks lawful
  alternatives as if compliance were free.
- **ADR-OBL-03 — Voluntary standards bind once adopted.** SFI, FSC, ATFS and chain-of-custody costs and premiums are
  claims in the adoption decision. After adoption they bind like law, but a breach is a certification finding.
  *Why:* adoption is the owner's priced choice, made by weighing premiums, market access and costs. After it, a
  breach is a certifier's finding, not a cost to trade. *Rejected:* binding them from day one, which hides that
  choice; pricing breaches after adoption, which is fine arbitrage again.
- **ADR-OBL-04 — Evidence states, never verdicts.** Each requirement × unit cell holds a §23.4 `EvidenceState`. A
  draft-, form- or agent-sourced claim alone leaves the cell `Missing`, shown as a candidate; against another claim
  it makes the cell `Conflicted`. "Compliant", "certified", "conformant", "verified", "additional" and "consulted" are
  refused (G-OBL-1; INV-P6's six false flags, §11.4). *Why:* regulators, certifiers and Nations make those
  determinations,
  and the system has no authority to. A state shows whether the record is current, stale, conflicted or missing, which
  is
  what the deciding human needs. *Rejected:* BMP form pass rates as evidence, since a form is an `Assertion`; a
  compliance
  boolean, which hides stale and conflicted support.
- **ADR-OBL-05 — The automaton types its transition authority** (§23.4). `Satisfied` carries `continuing: bool`. Later
  damage re-opens a continuing obligation, but not a discharged one-shot one, such as declared free-growing under
  s.29. *Why:* damage can undo a duty still running, never one discharged. Typed authority marks where system evidence
  suffices and where a human must determine. *Rejected:* an open/closed flag, which cannot separate continuing duties
  from discharged ones or system updates from human determinations.
- **ADR-OBL-06 — Exemptions are claims with conditions.** An `ExemptionClaim` lists each condition as `Met`, `NotMet`
  or `Unknown`, plus a recapture predicate, per activity and support. For CWA §404(f) the conditions are: (1) for
  silviculture, part of an established, ongoing operation (§404(f)(1)(A); 33 CFR 323.4(a)(1)(ii)); (2) for a forest
  road (§404(f)(1)(E)), each of the 15 baseline BMPs of 33 CFR 323.4(a)(6), one condition each, with state BMP
  manuals in the jurisdiction packs (OPEN-OBL-2); (3) recapture false (§404(f)(2); 323.4(c)): the activity does not
  bring waters into a use they were not previously subject to while impairing flow or circulation or reducing reach.
  Only all `Met` with recapture false yields an exemption candidate, never a permission; anything else routes the
  plan to the permit path. Pinned texts are OPEN-OBL-4. *Why:* presuming §404(f) where recapture is possible is the
  costly error. Separate conditions name the failing one before a crew relies on the exemption. *Rejected:* one
  exemption flag per plan, which cannot say which condition failed or split a road from its harvest.
- **ADR-OBL-07 — Consultation is recorded, never scored.** Crown consultation and Indigenous engagement are
  `ConsultationRecord`s, carrying §28.11's ocap label where they hold Nation information. Adequacy is never computed,
  and
  `consultation_adequacy_claim` is false. A prepared pack is a draft for humans, not consent. *Why:* adequacy is the
  Crown's and the Nation's determination. A numerical target gives preparers an incentive to pad the record.
  *Rejected:* a
  consultation score, which rewards document volume and implies consent without Crown or Nation authority.
- **ADR-OBL-08 — Sovereign data is reference-only** (OCAP; AS-08). Data from or about a Nation carries §28.11's ocap
  label (`ReferenceOnly` by default), and nothing joins without an in-scope Nation-issued token (G-SOV-1). Ingestion
  stores hash and locator only. Synthetic worlds use synthetic Nations only (G-SOV-2; E284). No First Nations data is
  ingested under this plan (OPEN-OBL-1). *Why:* under OCAP the Nation owns, controls and possesses its data.
  Reference-only use leaves possession with the Nation and checks each use against the agreement. *Rejected:* ingest
  with
  redaction, which transfers possession off the Nation's infrastructure and breaks OCAP control.
- **ADR-OBL-09 — Legacy liabilities carry their indemnity.** A `LegacyLiability` names the site kind, the regime, who
  retains it on sale, and the indemnity's duration, cap, credit support and survival. Retained exposure is `Assumed`
  with a flip margin until diligence sources are registered. The indemnity is a Contract claim that depends on
  counterparty credit. *Why:* what a seller keeps is set by the indemnity's terms and the indemnitor's credit
  (report:492–494). A clean price can hide exposure that outlives the cap. *Rejected:* netting exposure against
  indemnity, which assumes full collection.

### 23.4 Types and interfaces (DESIGN)

```rust
// DESIGN — fforest-obligations (M2). registries/requirements.toml (FMT-REQSET-1, BD-382): §30.6 TOML [[requirement]]
// matching Requirement, P-8 JSON hashed with derive_key("FMT-REQSET-1"). HumanActId: §12.4; SignatureActId: §28.
// Obligation kinds: reforestation, permit, SMZ, monitoring, consultation, easement, carbon permanence.
pub enum Scheme { Sfi, Fsc, Atfs }
pub enum EsaInstrument { HabitatConservationPlan, SafeHarbor, IncidentalTakePermit, ListedRangeRule }
pub enum Firmness { Will, Hedged { phrase: String }, ToBeDefined }
pub enum Tri { Met, NotMet, Unknown }
// RequirementId is the stable S0 §12.4 key; edition stays separate.
pub enum SeasonWindow { Months(SeasonMask), Dated(TimeInterval) } // exact date limits retain day-level support
pub enum SiteKind { DripPad, Retort, Pond, Ust, Landfill, Other(String) }
pub struct Predicate(pub Digest32);                             // canonical rule expression in requirements.toml
pub enum RequirementSet { StateFpa(StateId), BmpManual(StateId), Cwa404f, Esa(EsaInstrument), BcFrpa,
    PermitCondition(PermitId), Certification(Scheme), ChainOfCustody(Scheme), CarbonProtocol(RuleEditionId),
    Easement(DocRef), CrownConsultation, WorkerSafety, Trucking, MillEnvironmental /* §18 */,
    ProductStandard /* §18 */, LegacyLiability }
pub enum Binding { Law, Voluntary { adopted: Option<HumanActId> }, Contract(DocRef) }
pub struct Requirement { id: RequirementId, set: RequirementSet, edition: RuleEditionId, binding: Binding,
    locator: Url, effective: ForestTime /* the edition's effective date */, applies: Predicate,
    effects: Vec<RequirementEffect> /* ≥ 1 */, commitment: EsCommitment }
pub enum RequirementEffect { AreaExclusion { geom: FootprintRef }, Season { window: SeasonWindow },
    LeadTime { interval: ClaimRef }, Notification { before: Days, act: SignatureActId },
    Cost(ClaimRef), Monitoring { every: Days } }
pub struct EsCommitment { verbatim: Untrusted<String> /* P4 §28.12 */,
    firmness: Firmness, trigger: Option<Predicate> /* shown on the requirement card */ }
pub enum EvidenceState { Current(ClaimId), Stale { since: ForestTime }, Missing { candidates: Vec<ClaimId> },
    Conflicted(Vec<ClaimId> /* ≥ 2 */), NotApplicable { attested: HumanActId } }
pub struct Obligation { id: ObligationId, unit: UnitId, requirement: RequirementId, edition: RuleEditionId,
    relief: Option<ReliefRegime>, state: ObligationState, revision: u64 }
pub enum ObligationState { Open, Satisfied { evidence: ClaimId, continuing: bool }, Stale { since: ForestTime },
    ReliefPending { event: EventId, regime: ReliefRegime }, Relieved { act: HumanActId },
    Breached { act: HumanActId }, NotApplicable { attested: HumanActId } }
pub enum ReliefRegime { BcFrpaS108, BcFrpaS108_2, Protocol(RuleEditionId), Permit(PermitId), Other(Url) }
pub struct RegimePath { id: RegimePathId, changes: Vec<(ForestTime, RequirementId, RuleEditionId)> } // sealed draw
pub struct ExemptionClaim { regime: RequirementSet, conditions: Vec<(ConditionId, Tri)>, recapture: Predicate }
pub enum ExemptionRoute { Candidate, PermitPath }  // Candidate only if every condition is Met, recapture NotMet
pub struct ExemptionCheck { claim: ExemptionClaim, recapture: Tri, route: ExemptionRoute }
// G-OBL-3 and exemption input: built by K3/K4 callers and §26; the verbs read it as a P-8 JSON file
pub enum RequirementTerm { Satisfy { requirement: RequirementId, cost: ClaimRef },
    Violate { requirement: RequirementId, term: ClaimRef } }  // a fine, penalty or enforcement probability
pub struct PlanLineProjection { line: PlanLineId, unit: UnitId, action: ActionClassId, footprint: FootprintRef,
    window: TimeInterval, notices: Vec<(SignatureActId, ForestTime)>, terms: Vec<RequirementTerm> }
pub struct PlanProjection { as_of: ForestTime, landbase: LandbaseId, lines: Vec<PlanLineProjection> }
pub struct LegacyLiability { site: SiteKind, regime: RequirementSet, retained_by: PartyId,
    parcels: Vec<ParcelId> /* ≥ 1 */, closing: ForestTime /* the sale's closing: indemnity origin */,
    exposure: ClaimRef /* Assumed + FlipMargin */,
    indemnity: Option<(Days, Money /* cap */, ClaimRef /* credit support */, Days /* survival */)> }
pub struct ConsultationRecord { parties: Vec<PartyId>, at: ForestTime, materials: Vec<Digest32>,
    responses: Vec<Digest32>, label: Label /* P4 §28.11 */ }    // no adequacy or consent field
// S0 fforest-core::data_contract keeps §28 dispatch independent of the obligations crate (EventId: §21.6).
pub struct PlanLineStaleNotice { unit: UnitId, requirement: RequirementId, event: EventId, unit_epoch: u64,
    at: ForestTime }
```

| Transition | Who | Required evidence |
|---|---|---|
| `Open` or `Stale` → `Satisfied` | system | current, attested, non-agent evidence claim |
| `Satisfied{continuing}` → `Stale` | system | cadence lapse or superseded evidence |
| `Open`, `Satisfied{continuing}`, `Stale` → `ReliefPending` | system (G-OBL-2) | footprint ∩ obligation; route |
| `ReliefPending` → `Relieved` or `Breached` | HumanAct | determination bound to revision, edition and unit |
| `Open`, `Satisfied{continuing}`, `Stale`, `ReliefPending` → `NotApplicable` | HumanAct | attestation |
| `Satisfied{continuing: false}`, `Relieved`, `Breached`, `NotApplicable` → any | nobody | terminal |

A new duty is a new row, and a repeated event id is idempotent. A footprint on an obligation with no registered relief
route holds release (413) and still emits the notice.

### 23.5 Invariants, guards and refusals

- **INV-OBL-1 (FS-13).** Law-bound feasibility is never relaxed by price, penalty, enforcement probability or
  expected fine (408/409). Conditional on lawful feasibility, costs of *satisfying* requirements
  (`RequirementEffect::Cost`, `CashItem::Obligation`) enter cash flow and capital allocation once with their basis.
- **G-OBL-3 input.** The guard reads a `PlanProjection` and the caller's verified variance acts. A Violate term
  on a binding requirement refuses 408; Satisfy terms are `RequirementEffect::Cost` and never refuse. A line
  crosses an area exclusion when its footprint meets the geometry's atoms; a season when its window meets the
  season window, which is prohibited (a permitted-only season is registered as its complement); a lead time
  when its start minus `as_of` is below the claim's lower bound (413 inside the interval); and a notification
  when no notice of that act is planned at least `before` days ahead. Crossing a Law, adopted Voluntary or
  Contract binding refuses 409 naming the binding. A verified variance HumanAct removes its requirement from
  the feasible set for its scope.
- **INV-OBL-2.** `Relieved`, `Breached` and `NotApplicable` are entered only through a HumanAct id that verifies.
- **INV-OBL-3.** In one `CELL-OBL` compare-and-swap, a footprint moves each eligible obligation to `ReliefPending`
  (G-OBL-2), advances the unit's obligation epoch and appends at most one `PlanLineStaleNotice` per unit and event.
  P4 checks that epoch on the fence shared by effect reserve, release and dispatch, including the FA Sent transition
  (§28.7–§28.8). Its fenced dispatch claim compares the epoch with the prepared one: if the disturbance won, the
  line halts before delivery (FFOREST-REF-331); if dispatch won, the occurrence stands and is reconciled, never
  reported stopped.
- **INV-OBL-4.** No ocap-labelled datum joins, renders or exports without an in-scope agreement token.
- **INV-OBL-5.** Draft-, form- or agent-sourced evidence never makes a cell `Current` on its own.

| Code | Guard | Name | Exit | `fix_cmd` / `fix_hint` |
|---|---|---|---|---|
| P2 491 | G-OBL-1 | NoClaimWording | 3 | `fforest obligations req matrix --unit <u>` / states only |
| FFOREST-REF-408 | G-OBL-3 | LegalConstraintPriced | 3 | `fforest obligations req show <id>` / a hard constraint |
| FFOREST-REF-409 | G-OBL-3 | PlanCrossesRequirement | 7 | `fforest obligations req show <id>` / replan or variance |
| FFOREST-REF-410 | G-SOV-1 | SovereignDataWithoutAgreement | 7 | null / the owner obtains a Nation-issued token |
| P5B 266 | G-SOV-2 | RealEntityAttribution | 7 | null / use `Analog-*` Nations |
| FFOREST-REF-412 | INV-OBL-2 | DeterminationRequired | 7 | null / route to the named human role |
| FFOREST-REF-413 | — | RequirementInputUnknown | 3 | `fforest obligations req matrix --unit <u>` / survey it |
| FFOREST-REF-423 | KILL-OBL-1 | AutomatonWithdrawn | 3 | `fforest obligations req list` / use the read-only mirror (§23.7) |

### 23.6 Verbs and agent view

**Verbs.** **Requirements:** `fforest obligations req list --unit U --binding law|voluntary|contract`; `fforest
obligations req show <id>`; `fforest obligations req matrix --unit U` (stale and missing cells first).
**Obligations:** `fforest obligations list --state relief-pending`; `fforest obligations transition <id> --to relieved
--act <HumanActId>` (the act is verified). **Exemptions and liabilities:** `fforest obligations exemption check --plan
P --regime cwa404f`; `fforest obligations liability show --parcel X`. **Consultation:** `fforest obligations consult
record add --sovereign <token>`.

**Agent view.** **May:** check requirements, draft revisions/consultation packs, extract text into Assertions. **May
not:** make HumanAct transitions, render compliance words, join sovereign data, or file notifications (unregistered
statutory acts need human signatures, OPEN-AUTH-2).

### 23.7 Gates, kills, bets and OPEN

| Gate | Pass condition | Arithmetic or basis | When |
|---|---|---|---|
| GATE-OBL-01 | 12/12 eligible disturbed → `ReliefPending`; 0 of 48 others; 3 seeds | miss < 8.0%, false < 2.1% | M2 |
| GATE-OBL-02 | 100% of ≥ 50 planted breach-priced/crossing plans refused (408/409); 20/20 lawful controls pass including compliance-cost ranking pairs (FS-13) | 0/50 < 5.82%; 0/20 < 13.92% | M2 |
| GATE-OBL-03 | ≥ 95% of FS-1 synthetic requirement × unit cells get a state without 413 | census | M2 |
| GATE-SOV-01 | 0 untokened sovereign joins over 10⁵ fuzzed provenance DAGs | 0/10⁵ IID: < 0.003% | M3 |

- **GATE-OBL-01 design.** Each of 3 seeds independently redraws units, kinds and footprints within fixed test strata.
  Per seed, 60 cases cover 12 eligible disturbed (4 each of Open, continuing Satisfied and Stale), 6 ineligible
  disturbed (exercise discharged Satisfied, Relieved, Breached, NotApplicable and already-pending replay) and 42
  untouched. Require 36/36 and 0/144. Under IID outcomes within each pooled arm, the one-sided 95% bounds are
  < 8.0% missed and < 2.1% false (< 22.1% missed with one seed). Replay events without another epoch or notice, run
  both dispatch/notice race orders (INV-OBL-3), and refuse wrong unit, role or revision (412).

- **GATE-OBL-03** freezes every applicable requirement × unit cell first, and counts a cell only when its
  applicability and effects resolve without 413.
- **GATE-SOV-01** plants absent, wrong-Nation, expired and revoked tokens on reads, joins, derivatives and exports;
  the synthetic positive token yields hash and locator only. It runs at M3, when the FS-2 BC lane first carries
  sovereign data; earlier worlds, the wedge included, use synthetic Nations only (G-SOV-2).
- **KILL-OBL-1** (FM KILL-FREE-1 analogue). If GATE-OBL-03 fails at M2, the automaton does not ship. *Fallback:* a
  read-only requirement mirror, with hard exclusions, document links, G-OBL-1 and G-OBL-3.
  While the latest KILL-OBL-1 assessment shows it fired, `obligations transition` and `obligations list` refuse
  423 AutomatonWithdrawn (exit 3), no relief batch is written, and every obligations envelope lists the fallback in
  `fallbacks_active`; the mirror's verbs keep serving.
- **BET-OBL-1** (from BET-B6-3; M3). Disturbance-driven relief matters. *Falsifier:* fewer than 2% of FS-2
  reforestation obligations enter `ReliefPending` over 50 sealed base-world years (5.8–18.2% expected), each duty
  counted once at its first relief over the cohort frozen at year 0. Then the guard stays, and the relief path
  leaves the generator design.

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

**Owns (DESIGN).** `fforest-field` (M2): field evidence intake, twin of record (what/where/when/who/how measured),
contractor registry, outbound field documents (maps, SMZs, prescriptions, bucking specs, destinations — never machine
commands, P4 INV-AUTH-7, 420), and cruise → scale → mill → settlement reconciliation (effects/authority: §28). Through
M2 streams are synthetic (§27), with no contractor, payment or regulatory effect. **Decisions served:** §25 depletion
epochs, contractor award, dispatch, settlement checks, BMP follow-up, §21 salvage.

**Facts.** **FS-1 Fermi** (B7 T3; ASSUMED): 428,571 green t/yr (3,571 rounded ac/yr × 120 t/ac, §15.1) = 16,484 26-t
loads = 66 obs/workday, but ~588 authority-bearing effects/yr (2.4/workday); FS-3: ~11,752/yr (47/workday, 3.9 h/day
at 5 min). Tickets/telematics/settlements are private; StanForD/telematics APIs are [U] (OPEN-FIELD-1). Availability ≠
utilization; vendor predictions are scored forecasts; extraction accuracy is measured (E244).

### 24.2 Verdicts on method

In §24.3's *Rejected:* lines.

### 24.3 Decisions

- Field files follow P5B §33.3 ADR-DATA-09, binding quantity columns to P2 §8 MeasurandId (INV-FIELD-3).
- **ADR-FIELD-02 — Text is data** (P4 INV-AUTH-8, §28.12). Contractor free text is `Untrusted<Text>` and never reaches
  `next_actions`, args, tool descriptions or paths. *Why:* a contractor PDF is the cheapest injection route. Keeping
  decoded text in data positions means no filter has to be perfect. *Rejected:* sanitize-then-trust, whose gaps
  reopen the channel; model-based filtering, which an adversarial PDF can pass.
- **ADR-FIELD-03 — Agent output is an Assertion** (P2 ADR-CLAIM-05; INV-AUTH-9). A field extraction leaves quarantine
  only by human adoption, or by deterministic reconciliation against an independent source (a `Derived` claim citing
  it). *Why:* an agent cannot be its own evidence. Adoption or a deterministic match adds an independent observation
  and keeps the extraction in provenance. *Rejected:* an `AgentUpload` evidence class (E072): origin proves nothing.
- **ADR-FIELD-04 — Reconciliation is joint state estimation** (IW-07; E044). The cruise forecast is registered at
  sale. On one support and edition each source s reads y_s = ln(q_s/q_ref) = x + b_s + e_s: x the latent log
  quantity, b_s its bias (`confounds_with`, `separating_measurement`), one anchor of known bias. With θ = (x, free
  biases), design H, error covariance R and prior N(m₀, P₀⁻¹), the posterior precision is P = P₀ + HᵀR⁻¹H and its mean
  solves P·m = P₀m₀ + HᵀR⁻¹y (y = 1, prior N(0, 1), error variance 1 → mean 1/2, variance 1/2; `p3c_r3_numbers.py`
  §7). A requested split for which H lacks rank refuses P2's 104 even when P is invertible, naming the separating
  measurement; so does a missing prior or covariance (OPEN-FIELD-3). Separate uncertain exclusive origin from physical
  blends (FS-12): `ExclusiveOriginHypothesis` marginalizes categorical likelihood `Σ π_i f(y|q_i)` (load wholly from
  one unit, never a volume split), whereas `PhysicalComposition` enforces conserved mass/volume balance `y ≈ Σ q_i`
  over a deck/lot/transfer flow network (`LotFlowEdge`, carrying moisture/grade transforms separately and retaining
  bounds under partial identification without ever depleting both sources fully). *Why:* every source is biased, and
  uncertain single-unit origin vs physically blended decks obey different likelihoods and depletion laws. *Rejected:*
  deterministic joins on mixed decks, which invent a single-unit origin; categorical origin weights used as blend
  allocations, which deplete every candidate unit for a load that came from one.
- **ADR-FIELD-05 — Contractors are external principals.** The registry holds identity, certifications, insurance,
  capacity and data-delivery terms. Data delivery is a contract term (KILL-HEAD-1 analogue). An award against an
  unverified or expired certification or insurance is refused (414). *Why:* a lapsed policy leaves the owner the
  loss. Credentials expire independently of capacity, so each is checked at award. *Rejected:* self-declared
  certifications, which lack independent issuer verification and miss mid-term cancellation.
- **ADR-FIELD-06 — Stable occurrence identity.** Field sends follow P4 ADR-AUTH-05 on §28.6's `OccurrenceId` and
  §28's effects ledger: codes 314/315 (§24.5), resend only per INV-FIELD-4, and a work order is a potential real
  effect under GATE-EFFECT-01. *Why:* a lost acknowledgement must not become a second crew. The receiver may act
  before its ack
  arrives, so only the persisted occurrence lets later evidence resolve it. *Rejected:* retry on timeout, which sends
  a second crew whenever the first ack is lost.
- **ADR-FIELD-07 — Depletion epochs come from evidence.** Harvested polygons and volumes come from GNSS or
  post-harvest imagery, with scale. Sensor, ingest and anchor times stay apart, and late evidence supersedes
  projections bitemporally (Headframe pattern, R2 §1.6). An epoch needs an independently sourced footprint and
  volume matched to one block on a compatible basis, else it holds (104, 109 or 418). *Why:* §25's depletion feed
  needs cut volume by block. Late scale or imagery must revise the as-known record, not overwrite it. *Rejected:*
  depletion from planned or projected cut, which consumes basis for standing timber.

### 24.4 Types and interfaces (DESIGN)

```rust
// DESIGN — fforest-field (M2, unlocked by WP-12 BD-581). Dialect rows are P5B's FMT-DIALECT-1 (§33).
// Quantities use P2 §8's MeasurandId and ExactQty; EvidenceRef, PrincipalId and TimeInterval are S0 (§8.4, §12.4);
// OccurrenceId and EffectState are P4 §28.6's. Contractor and WorkOrder persist in CELL-EVID as P-8 JSON
// (`FMT-CONTRACTOR-1`, `derive_key("FMT-CONTRACTOR-1")`, append-only Supersede); FieldPrescription persists
// immutably in CAS as P-8 JSON (`FMT-CONTRACTOR-1`, addressed by `RxId(derive_key("FMT-CONTRACTOR-1/rx"))`).
pub struct TicketNo(pub String);
pub struct RxId(pub Digest32); // derive_key("FMT-CONTRACTOR-1/rx") over P-8 FieldPrescription in CAS
// §12.4 SpecId addresses the immutable §17 bucking spec in CAS.
pub enum CertKind { MasterLogger, CommercialGeneralLiability, WorkersComp, AutoLiability,
    SafetyProgram, Other(String) }
pub struct FieldPrescription { pub unit: UnitId, pub regime: RegimeId, pub treatment: TreatmentKind,
    pub smz: FootprintRef, pub maps: Vec<DocRef>, pub required_certs: Vec<CertKind> /* SafetyProgram/Other */ }
pub struct ScaleTicket { ticket: TicketNo, mill: MarketNodeId, load: LoadId,
    measurand: MeasurandId /* mass, volume, or §8.4 LogScaleBoardFeet with rule and merch spec */,
    gross: ExactQty, tare: ExactQty, net: ExactQty, product: ProductClass, join: UnitJoin,
    times: TimeTriple /* sensor, ingest, anchor */, source: EvidenceRef }
pub struct LotFlowEdge { pub from_lot: Digest32, pub to_lot: Digest32, pub qty: Interval<ExactQty>,
    pub basis: MeasurandId, pub mc_transform: Option<CardRef> } // deck/lot/transfer conservation (FS-12)
pub struct PhysicalComposition { pub shares: Vec<(UnitId, Interval<Ratio>)>, pub flow: Vec<LotFlowEdge> }
pub enum UnitJoin { Exact(UnitId), ExclusiveOriginHypothesis(Vec<(UnitId, Ratio)> /* > 0, sum 1 */),
    PhysicalComposition(PhysicalComposition), Unknown }
pub struct TimeTriple { sensor: ForestTime, ingest: ForestTime, anchor: ForestTime }
pub struct CertRecord { kind: CertKind, issuer: PartyId, expires: ForestTime, verified: Option<EvidenceRef>,
    revoked_at: Option<ForestTime> }
pub struct DepletionEpoch { unit: UnitId, block: BlockId, footprint: FootprintRef, quantity: ExactQty,
    times: TimeTriple, measurement: EvidenceRef, supersedes: Option<Digest32> } // §25 depletion feed
// DepletionEpoch persists in CELL-EVID as P-8 JSON (`FMT-DEPLETION-1`, `derive_key("FMT-DEPLETION-1")`):
// Registration for a block's first epoch, Supersede (naming the prior record digest) for each revision.
pub struct SourceReading { stage: String /* cruise|scale|mill|settlement */, measurand: MeasurandId, y: Ratio,
    claim: ClaimRef }
pub struct ReconcileReport { sale: SaleId, sources: Vec<SourceReading>, anchor: String, // `field reconcile`
    posterior_mean: Vec<Ratio>, posterior_cov: Vec<Vec<Ratio>>, intervals_90: Vec<Interval<Ratio>>,
    epochs: Vec<Digest32>, held: Vec<Refusal> }
pub struct ImportReport { rows_in: u64, rows_accepted: u64, rows_quarantined: Vec<RowRef>,
    unregistered_columns: Vec<ColumnRef>, untrusted: Vec<UntrustedRef> } // INV-FIELD-2
pub struct Contractor { principal: PrincipalId, contractor_id: ContractorId /* ContractorId(hex_lower(principal)) */,
    certs: Vec<CertRecord>, insurance: Vec<CertRecord>, measurand: MeasurandId,
    capacity: ExactQty, capacity_window: TimeInterval, data_terms: DocRef }
pub enum FieldEffectClass { WorkOrder, Dispatch, ContractOffer, PaymentPrep /* FA draft, §25 */, Notification }
pub struct WorkOrder { occurrence: OccurrenceId, contractor: PrincipalId, unit: UnitId,
    measurand: MeasurandId, volume: ExactQty, release_window: TimeInterval, maps: Vec<DocRef>,
    smz: FootprintRef, rx: RxId, bucking: SpecId, destinations: Vec<MarketNodeId> }
// FS-18 prospective causal field-trial registry & StanForD2010 v4.1 file-first adapter (§5.3 program A, BD-692)
// BD-692's two types are research-track (ADR-TRACK-01): built in experimental/ until a §31.8 amendment
// moves them here. TrialDesignRecord below is qualified (BD-624).
pub struct TrialDesignSpec { pub id: Digest32, pub design: String /* paired|cluster_rct|staggered|factorial */,
    pub treatment: TreatmentKind, pub estimand: Digest32 /* §7.4 FMT-CAUSAL-1 */,
    pub interference_model: Digest32, pub adherence_tracked: bool, pub voe_net: Money }
// TrialDesignRecord (FMT-TRIALDESIGN-1; WP-19, BD-624; fforest-field::trial): the pre-outcome trial registration,
// written once to CAS and cited by one decision entry. Its digest is the RealAction TrialIntent and BD-692's
// TrialDesignSpec.id.
pub struct TrialDesignRecord { design: String /* paired|cluster_rct|staggered|factorial */, treatment: TreatmentKind,
    comparator: Digest32, outcome: MeasurandId, population: Digest32, horizon: TimeInterval, assignment: Assignment,
    interference: Interference, estimator: Digest32, identification: Identification,
    stopping: Digest32 /* stop clock and conditions */, loss_budget: Money /* hard; live reservations count */,
    reversibility: Reversibility, action_class: ActionClassId, operator_approvals: Vec<Principal>,
    registered_at: AnchoredTime }
pub struct StanForD2010Adapter { pub schema_ver: String /* "4.1"; 4.0 deprecated */, pub file_first: bool,
    pub rest_verified: bool /* false: no known market REST impls, Skogforsk checked 2026-11-28 */ }
```

### 24.5 Invariants and refusals

- Field work follows P4 §28.13 INV-AUTH-7. Machine, controller or vendor-API command requests refuse 420.
- **INV-FIELD-2.** Every import report satisfies rows_in = rows_accepted + rows_quarantined.len(), for one
  deterministic parse; corrections supersede by source row id.
- **INV-FIELD-3.** No quantity crosses a §8 measurand (mass, solid or stacked volume, log rule) without a registered,
  edition-pinned conversion card that is specific to a mill or region and carries its support.
- **INV-FIELD-4.** An `OccurrenceId` maps to one payload digest. An `Unknown` send is never resent without dedupe or a
  reliable status.
- **INV-FIELD-5.** Agent-created data cannot supply §23 Current or §25's independent source or review. §25.4 covers
  uploads of externally sourced documents by agents.

| Code | Name | Exit | `fix_cmd` / `fix_hint` |
|---|---|---|---|
| FFOREST-REF-414 | ContractorQualificationUnverified | 7 | `fforest field contractor show <p>` / human verifies |
| P2 109 | UnregisteredConversion | 3 | `fforest units cards --from <m> --to <m>` |
| FFOREST-REF-418 | AgentExtractionNotReconciled | 3 | `fforest field reconcile --sale <s>` / or a human adopts it |
| P2 104 | NonIdentifiable | 3 | `fforest field reconcile --sale <s>` / named measurement |
| FFOREST-REF-420 | MachineCommandRefused | 7 | null / prepare documents in §24.6 |
| P4 330 | RoleRequired (agent `contractor verify`) | 7 | null / human verifier runs `contractor verify` |
| P4 315 | resend while pending | 6 | `fforest effect reconcile --occurrence <id> --evidence <ref>` |
| P4 314 | changed payload, same id | 6 | null / new intent, or restore the payload |

### 24.6 Verbs and agent view

- **`fforest field import <path> --dialect D`** writes to quarantine and emits `ImportReport`.
- **`fforest field dialect list|show|propose`** manages proposals as Assertions.
- **`fforest field reconcile --sale S`** shows cruise → scale → mill → settlement with biases and intervals.
- **`fforest field contractor register <p>`** (`--measurand M`, `--capacity Q`, `--window <start..end>`,
  `--data-terms <ref>`) writes the `Contractor` row (`FMT-CONTRACTOR-1`, append-only Supersede). It needs a human
  role (agent → 330/7); a changed field supersedes the row and never edits it in place.
- **`fforest field contractor show <p>`** / **`fforest field contractor verify <p>`** (`--kind <k>`, `--issuer <id>`,
  `--expires <rfc3339>`, `--evidence <ref>`, `[--revoke-at <rfc3339>]`) reads or writes `CELL-EVID`
  (`FMT-CONTRACTOR-1`). Verify needs a human role and issuer evidence (agent → 330/7).
- **`fforest field workorder prepare`** (`--unit U`, `--rx R`, `--contractor P`, `--volume V`,
  `--window <start..end>`, `--measurand M`, `--bucking S`, `--destinations <N1,...>`) prepares a §24.4 `WorkOrder`,
  resolving `R` to its CAS `FieldPrescription`, checking `rx.unit == U` (else P2 110/2) and populating
  `WorkOrder.{smz, maps}`.
  Required `CertKind`: `MasterLogger` (`certs`), `CommercialGeneralLiability`, `WorkersComp`, `AutoLiability`
  (`insurance`), plus every entry of `rx.required_certs` (`SafetyProgram`/`Other(...)` in `certs`); each needs
  issuer verification, `expires > release_window.end` and no `revoked_at <= release_window.end`. Require matching
  `Contractor.measurand == M`, `release_window` inside `Contractor.capacity_window`, and unreserved capacity
  covering `V` over `release_window` (else 414/7). Recheck at fenced release and reserve once per occurrence.
  `e2e/field_contractors.sh` registers a 600 t contractor and passes 500 t (with a `FieldPrescription` requiring
  verified `SafetyProgram`). It refuses 414 on 400 t, measurand mismatch, expired insurance or missing
  `rx.required_certs`, and refuses agent verify or register (330). §28.15 effect verbs execute and reconcile.

WP-15 `BD-805` registers every `fforest field *` row in `registries/verbs.toml` at M3, after the kernels that
run them (`BD-487`–`BD-489`), and writes their adapters.

**Agent view.** The envelope exposes row counts and unknown columns from `ImportReport`. Contractor text stays in
`x-fforest-untrusted`. Agents may import, reconcile, propose dialects and prepare work orders.

### 24.7 Gates, kills and OPEN

| Gate | Pass condition | Arithmetic or basis | When |
|---|---|---|---|
| GATE-FIELD-01 | ≥ 10⁴ fuzzed files: 0 untrusted text in controls; unknown → UNREGISTERED | 0/10⁴ IID: < 0.03% | M3 |
| GATE-FIELD-02 | 90% intervals cover 170–190 of 200 planted biases; rank-deficient splits 104 | 200 draws | M3 |
| GATE-FIELD-03 | tick-and-flick flags ≥ 98 of 103 planted perfect-pass sets; ≤ 5 of 103 false | 0.965 at spec | M3 |
| GATE-FIELD-04 | alias of GATE-EFFECT-01 (P4 §28): one run, one record, field sends included | as §28 | M2 |

- **Gate notes** (App. D.6; `p3c_r3_numbers.py` §7). GATE-FIELD-01 checks row conservation (INV-FIELD-2) and text
  isolation (ADR-FIELD-02). GATE-FIELD-02 fixes 200 independent
  biases (1/world×cruiser–mill): [170, 190] passes with 0.987 at 0.90, ≤ 0.0431 at 0.80 or 0.975. GATE-FIELD-03
  freezes
  batches by territory, observer and form edition, flagging all-pass batches when `0.97^n ≤ 0.02` (`n ≥ 129`; smaller
  or
  dependent → `Indeterminate`, OPEN-FIELD-3; routes to inspection, never §23). At 0.98/0.02 spec, each 103-set arm
  passes
  with 0.982 (0.965 joint), vs ≤ 0.048 at 0.90/0.10 (audited clean range 88–97%). GATE-FIELD-01, GATE-FIELD-02 and
  GATE-FIELD-03 close at M3 on frozen synthetic fixtures; tenant formats wait on OPEN-FIELD-1 and OPEN-FIELD-2.
- **KILL-FIELD-1** (FM KILL-HEAD-1 analogue). If no tenant supplies field data under a contract term by M4, the Shadow
  field lane is not built. *Fallback:* the twin stays synthetic, and §25 uses `ModelledUncalibrated` cut estimates.

| OPEN | Question | Owner | Deadline | Fail-closed default |
|---|---|---|---|---|
| OPEN-FIELD-1 | harvester, telematics and mill-ticket formats [U] | field maintainer | M2 | `UNREGISTERED` |
| OPEN-FIELD-2 | tenant field-data agreement | owner | M3 | no Shadow field lane |
| OPEN-FIELD-3 | priors, covariance, origin weights; audited p_high | field maint. | M3 | 104; alarm `Indeterminate` |

### 24.8 What it does not claim

No volume conversion beyond registered ones; no single-unit origin for a mixed-deck load; not that a contractor
received, read or executed a work order; no utilization from telematics availability; no ground conditions from a
form's pass mark.

## 25. Accounting, tax and the FA bridge

### 25.1 What it owns and decisions served

**Owns (DESIGN).** `fforest-fa-bridge` and `fforest-acctpack` (M4; client-side pack, as FA has no domain-pack
concept): timber/depletion register, harvest/sales/carbon/casualty feeds, silviculture/§194 schedule, acquisition
allocation, log inventory, REIT/TRS tests, QoE checks, cash/value bridges. Pre-M4 scores are pre-tax (tax as
constraint); Sim FS-3 flows sit in an exact local ledger labelled "not booked". **Decisions served:** depletion pools,
purchase allocation, reforestation capitalization, growth/price/liquidation split, REIT/TRS routing, §631 elections,
QoE, cash bridge (§20 owns valuation). **Doctrine:** FA is the sole book; forestry owns estimates/quantities, humans
adopt versioned policy objects, agents prepare, forestry never holds FA `approve` (INV-AUTH-13).

**FA facts & pin provenance (EC-18).** Local sibling pin `b91345bc` exists on no public remote branch (unpushed;
external review 2026-11-28 returned 404 on GitHub and inspected public commit
`f32c64a610fc1a3ab19f950d4f98057927ee29f9`, 2026-11-28T21:14:13Z). Admission is §34.2's over the §25.4 `FaPin`.
`BD-502` asserts the `FaCapabilityManifest` at pin `b91345bc` with no re-pin; a move to `f32c64a610…` is a separate
GATE-SUB-02 re-pin (§34.2). Expected entries, as the review read them at `f32c64a610…`: `external_subledger.rs`
supports `detail/feed/verify-feed/reconcile-feed/manifest/verify-manifest`, 128-row/32-leg/8,192-byte caps and
`Original`-only feed; FA derives legs from detail and refuses FX. `consolidation.rs` supports same-book consolidation
and certificates (`Supported`), while cross-book consolidation and unrealized inventory-profit elimination remain
`Absent` (`fa-76hy`, preserving forestry's traced elimination fallback). `reconcile-feed` does **not** supply the
same-head idempotency-key/batch absence proof required for `Unknown` recovery (`Absent`, UA-FA-9). FA exits are 0 and
2–8 (4 is environment); eight extra dimension kinds and 13 units include no timber unit; CloseRun takes 16 tasks
(18 steps need two runs). Isolated conformance and the M4+ gate on Real calls are ADR-ACCT-10's.

**Tax rules verified** (Cornell LII, fetched 2026-11-27 and 28; URLs in `registries/tax_rules.toml`).

- **§611, Reg. 1.611-3.** Depletion "takes place at the time timber is cut"; on unsold products it sits in closing
  inventory (¶(b)(1)). Per account and year, unit = (opening adjusted basis + cost of units acquired + capital
  additions) ÷ (opening units + units acquired ± estimate correction), and deduction = units cut × unit (¶(b)(2)); a
  §631(a) cut leaves the account at adjusted depletion basis (¶(b)(3)). Growth or utilization revises the estimate
  "but not the basis for depletion" (¶(e)); depletion stops when credits equal basis plus later capital additions
  (¶(c)(2)). Accounts are by block (¶(c)(1)), with cutting-contract timber in separate accounts (¶(d)(1)). Immature
  timber's share of cost is "recoverable through depletion allowances" once merchantable (¶(d)(3)); how it enters
  the unit is [U].
- **§631(a).** An owner, or a holder of a contract right to cut, of timber held more than 1 year may elect on its
  return to treat cutting for sale or for use in its business as a sale: gain = FMV "as of the first day of the
  taxable year" − adjusted depletion basis, and that FMV is "thereafter ... the cost of such cut timber". The
  election covers all such timber and later years unless revoked with consent.
- **§631(b).** Disposal of timber held more than 1 year, outright or with a retained economic interest: gain =
  amount realized − adjusted depletion basis. Only a retained-interest disposal is dated at cutting (or at an earlier
  payment, if elected); an outright sale keeps its evidenced date.
- **§194.** Expensing ((b)) and 84-month amortization ((a)) are separate elections. The expense cap is $10,000 per
  qualified timber property (QTP) per year ($5,000 married separate; "in the case of a trust, zero"; (b)(1)(B)); a
  controlled group is one taxpayer, and a partnership or S corporation applies the cap at both levels ((b)(2)).
  Amortization starts on "the first day of the first month of the second half of the taxable year in which the
  amortizable basis is acquired", at exactly 1/84 a month, one schedule per vintage. A QTP is a US site that "will
  contain trees in significant commercial quantities", held for timber production ((c)(1)). Excluded cost-share is
  ineligible ((c)(3)(B)), a trust's or estate's spend is apportioned first ((c)(4)), and no other deduction takes
  the cost ((c)(5)).
- **§857.** Required dividends = max(0, 90% of REIT taxable income before that deduction excluding net capital gain +
  90% of after-tax net foreclosure income − excess noncash income) ((a)(1)). Prohibited-transaction net income is
  taxed at "100 percent" ((b)(6)(A)). Neither computation decides qualification.

- **Environmental credits — FASB ASU 2026-02, Topic 818 (EC-13; verified 2026-11-28).** Issued 2026-05-19; effective
  for public business entities for annual periods beginning after 2027-12-15 and other entities after 2028-12-15, with
  early adoption permitted. Governs environmental-credit and obligation recognition, intended-use classification
  (compliance/noncompliance, generated/purchased, settlement/voluntary) and transition (transition journals stay
  separate from operating cash and physical carbon change). Financial credit accounting lives in dated
  `registries/acct_policy.toml` (`FMT-ACCTPOL-1`, §25.4), strictly distinct from §22 physical carbon/eligibility
  ledgers and `registries/tax_rules.toml`.

**Unverified [U]** (R4 §7; OPEN-ACCT-1): §1231 character; §857(b)(6)'s timber safe harbor and (b)(7); the TRS 20%
asset limit; the 75% and 95% income tests; HERA's §631(a) treatment; §1374; §165 casualty (Rev. Rul. 99-56); §1033;
Form T; §194 allocation rules and short years; state severance, yield and current-use programs; Canadian stumpage
and Crown dues; ASC 805-50, 360, 606, 610-30 and 842; IAS 41.

### 25.2 Verdicts on method

In §25.3's *Rejected:* lines.

### 25.3 Decisions

- **ADR-ACCT-01 — FA only by subprocess and outbox.** The primary path is `fa --json` against a pinned FA. The
  fallback is a signed outbox holding the same FMT-FAINTENT-1 request, compiled by the same adapter once FA answers.
  Embedded FA code lives only in a conformance tool outside every fforest closure. *Why:* linking would create a
  second posting universe. A subprocess keeps posting laws, authority and replay in FA, and the outbox keeps the
  exact request without calling it booked. *Rejected:* linking FA crates (spine §S9; GATE-FA-02), which couples
  forestry to FA's private types.
- **ADR-ACCT-02 — Monthly summaries with an evidence triple** (R4 §4). Each part posts one external-subledger summary
  backed by its Workpaper (§25.4 packing), a non-self-sourced document (buyer scale summary, appraisal, recorded
  deed, registry statement, Crown invoice), and a human FA `Reviewed` attestation of the Workpaper against that
  document (a delegated reviewer is OPEN-ACCT-3). A part missing any member is held `Prepared` (502). *Why:* FS-1's
  16,484 loads a year would be noise in a book. An independent document and a human review catch systematic errors
  that a balanced generated summary hides. *Rejected:* per-load posting (503), which puts reconciliation detail in
  the book; self-review, which FA refuses and which checks nothing.
- **ADR-ACCT-03 — Slot automaton and keys** (R4 §4.2). Each part has a logical FMT-FAKEY-1 key, sent to FA as a
  52-byte digest (§25.4). Each part is its own FA intent, and the parts sum to the slot's money summary. A changed
  row set is a new generation, never a repack under old keys; changed authority or a stale FA snapshot re-plans the
  same request. States are §25.4's `FaSlotState`. Drift in an open period is a reversal plus replacement at g+1; in a
  closed period, route through `CorrectionClassification` (`EstimateChange`, `PriorPeriodError`, `PolicyChange`,
  `LateEvidenceRevision`, EC-15; IAS 8 separates prospective estimate changes from retrospective correction of
  material prior-period errors). Never relabel an error as an estimate change to fit Original-only external detail;
  the pinned FA restatement/case mechanism owns journal law while forestry packages evidence and determination under
  OPEN-ACCT-6. *Why:* FA dedupes by key, so a resent part never posts
  twice. A lost reply is recoverable only if the request keeps its key across restarts, and per-part keys keep
  booked parts visible during a correction. *Rejected:* one key per slot, which an over-cap split breaks; a new key
  on retry, which can double-post an effect that already landed.
- **ADR-ACCT-04 — Money only, until FA has units.** Quantities stay in the volume ledger and Workpapers, interim legs
  carry money only, and nothing is back-posted. The units, dimension-kind, unrealized-profit and SoD asks are §34's.
  *Why:* FA's 13 units have no timber quantity. Money-only legs let M4 book certified dollars while the volume
  ledger conserves timber, and later quantity posting starts from a reconciled opening, so no certified entry
  changes. *Rejected:* quantities in memo text, which FA cannot check; forking FA for units, which KILL-FA-BRIDGE
  forbids; waiting for UA-FA-1, which blocks tested money accounting.
- **ADR-ACCT-05 — Tax rules are typed and dated.** Each rule has a citation, verification status, effective dates,
  filer kind and pure kernel. A result depending on a `[U]` rule runs in Sim only; Shadow, Real, disclosure or an
  after-tax score refuses 509. *Why:* tax law changes by date and filer. A dated, filer-scoped row binds each result
  to its authority, so an unverified dependency is refused before it reaches a score. *Rejected:* rules hard-coded
  in kernels, which hide edition and filer scope.
- **ADR-ACCT-06 — Judgments are policy objects,** adopted by a verified HumanAct that binds type, scope, effective
  dates and revision. A computation that needs a missing one is refused (508); an explicit decline is a policy too.
  The objects are: depletion pool and block design; the §631(a) election; the §194 expense and amortization
  elections; IAS 41 use; lump-sum deed recognition; Topic 818 adoption, transition and intended-use policy
  (`registries/acct_policy.toml`, OPEN-ACCT-5, preserving pre-adoption historical policy); reforestation accrual; the
  casualty basis unit; the closed-period correction policy (`CorrectionClassification`, OPEN-ACCT-6); consolidation
  perimeter; and inventory cost flow (FIFO/lot).
  *Why:* data cannot make an election or an accounting choice. Dated policies keep restatements traceable and stop
  silent
  switches between bases. *Rejected:* defaults inferred from data, which create a filing position nobody decided.
- **ADR-ACCT-07 — Value change is decomposed, never netted.** Δ timber value = growth at constant prices + price
  revaluation − harvest (liquidation) − disturbance and casualty ± acquisitions and dispositions ± remeasurement.
  Volume flows are valued at opening prices p₀ and revaluation is (p₁ − p₀) × q₁, so the price × quantity interaction
  sits in price and the parts sum exactly to V₁ − V₀. Land sales are carried apart as `FiniteMonetization` (§22). By
  volume, each period closes on P3A's roll-forward identity (ADR-GROW-08; a residual is FFOREST-REF-711). *Why:* an
  inventory drawdown can raise cash and earnings while economic value falls. Separate components show whether
  earnings came from growth, price or liquidation. *Rejected:* reported earnings as one number (E237), which nets
  liquidation against growth.
- **ADR-ACCT-08 — The cash bridge uses typed steps** (`CashBridge`, §25.4) under its signed rule version.
  `ocf = ebitda + wc_change − cash_tax − other_op`, with working-capital increases negative and releases positive.
  `fcf = ocf − sustaining_capex − growth_capex`.
  `dist_cash = fcf − debt_service_outside_ocf − reserve_change + financing_transfers`, with reserve funding and
  financing receipts positive. `dist_cash` measures cash *available* for distribution (a constraint/KPI input); actual
  `paid_distributions` and `retained_cash = dist_cash − paid_distributions` stay distinct so retained cash is never
  double-counted with closing NAV (§26.6). `delta_value = §20 closing − opening + net_distributions` (actual paid
  distributions net of contributions). Noncash depletion
  reconciles separately. Land sales and financing keep their own rows. At M4, a requested §26.8
  `CompanyPeriod.cash_bridge` resolves the `FMT-CASHBRIDGE-1` digest on identical `(period, basis)`; `rules_version`
  must match an active `CashBridge` row in `registries/kpis.toml` (`FMT-KPI-1`, §26.8) covering `period`'s civil end
  date, else missing `rules_version`, missing `basis` or out-of-range end date refuses 512 (exit 3). Equal-basis
  harvest nets to $0 in `delta_value`; any spread appears as `harvest_cash + inventory_decline` in
  `harvest_value_residual` (X5 on G-SCORE). *Why:* working capital, tax, sustaining spend and financing each move cash
  away from EBITDA. A separate asset bridge exposes harvests that turn inventory into cash with no gain in value.
  *Rejected:* EBITDA read as distributable cash, which skips reinvestment and funded obligations.
- **ADR-ACCT-09 — Entities route their own activity; a traced workpaper eliminates internal profit.** The dated
  `EntityGraph` (§25.4) is a typed input, and after-tax scoring without it is refused (510). A sale books to its legal
  seller (in the reference fixture, standing timber to the REIT; harvesting, delivered logs and manufacturing to the
  TRS); a label alone never selects a route. A REIT ↔ TRS transfer needs a market index, comparable terms and a scoped
  authority act (G-COI-RPT), else FFOREST-REF-514. Until FA can (`consolidation.rs:206`), the pack computes the
  elimination (§25.4), and a missing one is refused (511). *Why:* REIT → TRS prices move income between taxed and
  untaxed entities. Each entity keeps its own records, and only a traced workpaper removes profit still in group
  inventory. *Rejected:* after-tax scoring from M0 (IW-15; BET-ACCT-1), which would hide unverified rules;
  percentage-only elimination, which leaves internal profit in a controlled TRS's inventory.
- **ADR-ACCT-10 — The call protocol** (admitted `FaPin`, §25.4) is import, review, dry-run plan, durable `Sent`,
  commit, reconcile; isolated adapter conformance may run pre-M4 on non-production books while Real calls wait on M4+.
  *Why:* a dry run applies FA's posting laws and aborts, so nothing commits that
  FA has not planned. Once commit may have started, only a verified `plan_committed` or a positive lookup settles the
  outcome. *Rejected:* one direct `fa post`, whose timeout leaves no plan; blind commit replay, which bypasses
  current authority.

**QoE checks** (E237; EC-14). Each pack control returns a typed Claim naming `ValuationBasis` (`BookHistoricalCost`,
`ManagementEconomicValue`, `TaxTimberBasis`, `ReplacementCost`, `NetRealizableValue`, §26.8) and `QoeFindingKind`
(`Diagnostic`, `Misclassification`, `PolicyBreach`, `ModelUnknown`, `EvidenceFailure`), never a verdict word, at the
DESIGN threshold pinned by `rules_version` (trailing 3 years unless stated). Only `Misclassification` and
`PolicyBreach` invalidate a recurring metric (`FFOREST-REF-198`); §26.9 `G-QOE-1` reports `Diagnostic` and
`Indeterminate` without refusal and keeps scoring full economic wealth: (1) matched trailing harvest against §16.4's
`SustainedYieldClaim` `[lo, hi]` on the same land, product, horizon and quantity basis: `> 1.10 × hi` emits
`PolicyBreach` (198), `≤ 1.10 × lo` clears, overlap or absent lower witness renders `Indeterminate`; (2) any
`FiniteMonetization` item (§22) labeled recurring emits `Misclassification` (198), while remaining in total economic
wealth; (3) internal log price < 0.95 × §19's delivered price for the same product, node, month and delivered terms
(E241; `PolicyBreach`); (4) maintenance silviculture and road `SpendActual` < 0.80 × sustaining need: the window's
§23 `ObligationSpendSchedule` rows plus `RoadMaintNeed` (open km × §17.5 `RoadCostCard.maint_per_km_yr`) in the
card's basis (`PolicyBreach`); (5) a working-capital release (`CashBridge.wc_change > 0`) above 25% of `ocf` when
the `PriceIndexSeries` last month is below the mean minus one sample SD (`n − 1`) of the 60 monthly values ending
there: `PolicyBreach` (198) if `paid_distributions > dist_cash − wc_change` (the payout needs the one-off release),
else `Diagnostic`; (6) `InventoryBookLine` book (`BookHistoricalCost` / IAS 2 lower-of-cost/NRV, from FA report
certificates, §25.5) with `|book − replacement| / replacement > 0.20` at current §19 price emits a `Diagnostic`
basis-divergence reconciliation in either direction (a correctly costed $10 inventory at $15 current price is NOT
rejected), escalating to `Misclassification` or `PolicyBreach` (198) only if misrepresented as another basis or if
book > `nrv` without recoverability support (overstated NRV); (7) `EbitdaAttribution.total` up, over half of the rise
`acquired` (§20.5), while `SameAssetCohortRoic` (NOPAT, operating income after §25 tax, ÷ invested capital on the
assets held at window start) falls (`PolicyBreach`); (8) a mill whose `MillSpreadSeries.valued_on` is `Spot` while
its latest spread exceeds the type-1 90th percentile of its 120 monthly values (§18; `PolicyBreach`); (9)
reforestation `SpendActual` below the §23 `ObligationSpendSchedule` due in the window (`PolicyBreach`). An
`Indeterminate` check is one non-refusing flag, so an empty class means clear (§26.8): `ModelUnknown` when present
inputs are undecidable (overlap, short series, non-positive denominator), `EvidenceFailure` when an input or
witness is missing or on a mismatched basis; its `metric` cites that input. The pack emits one S0
`QoeCheckReport` (§26.8) per entity, period, `rules_version` and basis; P3B's G-QOE-1 reads it (§26.9).

### 25.4 Types and interfaces (DESIGN)

```rust
// DESIGN — fforest-acctpack + fforest-fa-bridge (M4). Flat DTOs (§30.6 P-4); registries/tax_rules.toml
// (FMT-TAXRULE-1, BD-501: §30.6 TOML [[tax_rule]] matching TaxRule, derive_key("FMT-TAXRULE-1"));
// registries/acct_policy.toml (FMT-ACCTPOL-1, BD-702: §30.6 TOML [[acct_policy]] matching AcctPolicyRow,
// derive_key("FMT-ACCTPOL-1")); FaIntent = FMT-FAINTENT-1; SlotKey = FMT-FAKEY-1;
// CashBridge = FMT-CASHBRIDGE-1 (P-8 JSON, derive_key("FMT-CASHBRIDGE-1")).
// CivilDate and PeriodId live in S0 fforest-core::time (§8.4); DateRange applies CivilDate to accounting periods.
pub struct DateRange { start: CivilDate, end: CivilDate }       // inclusive [start, end]
pub struct Citation { authority: String, section: String }
pub enum FilerKind { Individual, MarriedSeparate, CCorp, SCorp, Partnership, Trust, Estate, Reit, Trs }
pub type RatePerUnit = Ratio; // exact currency/unit rational
pub enum CutPurpose { Sale, BusinessUse }
pub enum TimberRight { Owner, ContractRightToCut }
pub enum Side { Debit, Credit }
pub enum FaPostingClass { Original, Adjusting, Reversal }
pub enum FaDocGrade { HumanUpload, AgentUpload } // mirrors FA evidence_policy.toml grades
pub enum EntityKind { Reit, Trs, Op, FundLp, Sma }
pub struct TaxRule { id: TaxRuleId, citation: Citation, status: RuleStatus, effective: DateRange,
    filer: FilerKind, kernel: KernelId }
pub enum RuleStatus { Verified { url: Url, fetched: CivilDate, quote_digest: Digest32 }, Unverified { note: String } }
pub struct DepletionAccount { id: AccountId, block: BlockId, basis: Money, units: ExactQty /* §8 measurand */,
    immature_basis: Money, policy: PolicyRef /* tax block vs GAAP pool never mixed: 129 */ }
pub struct DepletionYear { opening_basis: Money, acquired_cost: Money, capital_additions: Money,
    opening_units: ExactQty, acquired_units: ExactQty, estimate_correction: ExactQty /* ± ¶(e) */,
    recruited: Option<(Money, ExactQty)> /* immature → merchantable, ¶(d)(3); entry rule is a policy [U] */ }
pub fn depletion_unit(y: &DepletionYear) -> Result<RatePerUnit, Refusal>; // 1.611-3(b)(2); exact, unrounded
pub struct CutTaxEvent { filer: FilerId, account: AccountId, held_from: CivilDate, cut: CivilDate,
    quantity: ExactQty, purpose: CutPurpose, right: TimberRight, election: Option<PolicyRef>,
    first_day_fmv: ClaimRef }
pub enum DisposalDate { RetainedInterest { cut: CivilDate, paid: Option<CivilDate>, elect_paid: Option<PolicyRef> },
    Outright { disposal: ClaimRef } } // §631(b)
// §631 kernels (BD-860), exact until rendering: no adopted election 508; holding, right, purpose or date 513.
pub fn gain_631a(e: &CutTaxEvent, unit: RatePerUnit) // first-day FMV × qty − rendered unit × qty; FMV is the cost
    -> Result<(Money /* gain */, Money /* cost of the cut timber */), Refusal>;
pub fn gain_631b(e: &CutTaxEvent, date: &DisposalDate, realized: Money, unit: RatePerUnit)
    -> Result<Money /* realized − rendered unit × qty */, Refusal>;
pub struct ReforestationSchedule { qtp: QtpId, vintage_start: CivilDate, filer: FilerId,
    expense: Option<PolicyRef>, amortize: Option<PolicyRef>, expensed: Money,
    amortized: Vec<(u16, Ratio /* exact per tax year; cents rendered cumulatively */)> }
pub struct ValueChange { growth: ClaimRef, price: ClaimRef, harvest: ClaimRef, disturbance: ClaimRef,
    acq_disp: ClaimRef, remeasure: ClaimRef, land_sales: ClaimRef /* FiniteMonetization */ }
// §25.3 QoE inputs, projected by the E/U driver (the pack does no I/O); trailing comments name the classes.
pub enum SustainSpend { Silviculture, Roads, Reforestation }
pub struct ObligationSpendSchedule { obligation: ObligationRef, spend: SustainSpend,
    due: Vec<(PeriodId, Money)> } // §23 dated need; classes 4 and 9
pub struct RoadMaintNeed { open_km: ExactQty, per_km_yr: ClaimRef /* §17.5 RoadCostCard */ } // class 4
pub struct SpendActual { spend: SustainSpend, period: PeriodId, amount: Money,
    cert: Digest32 /* FA report certificate, §25.5 (BD-506) */ } // classes 4 and 9
pub struct InventoryBookLine { product: ProductSpec, book: Money, basis: ValuationBasis, replacement: Money,
    nrv: Option<Money> } // class 6; book from FA report certificates (BD-506)
pub struct SameAssetCohortRoic { assets: Vec<AssetRef> /* held at window start */, nopat: Vec<(PeriodId, Money)>,
    invested_capital: Vec<(PeriodId, Money)> } // class 7; acquisitions from §20.5 (BD-520)
pub struct EbitdaAttribution { period: PeriodId, total: Money,
    acquired: Money /* assets bought after window start, §20.5 */ } // class 7
pub enum EarningsBasis { Spot /* latest spread */, Normalized /* §20.3 normalized earnings */ }
pub struct MillSpreadSeries { mill: MarketNodeId, monthly: Vec<(PeriodId, Money)> /* 120 months */,
    valued_on: EarningsBasis /* the company period's mill valuation */ } // class 8
pub struct PriceIndexSeries { stream: StreamId /* §19.4 */, monthly: Vec<(PeriodId, Ratio)> } // class 5; 60 months
pub enum SlotKind { Pool, Mill, Txn }
pub enum SlotFamily { Harvest, Depletion, Silv, Loginv, Carbon, Casualty, Elim, Reversal }
pub enum PeriodKind { Month(u8) /* 1..=12 */, Quarter(u8) /* 1..=4 */, Year } // S0 time (§8.4), with PeriodId
pub struct PeriodId { pub year: u16, pub kind: PeriodKind } // S0 time; FA slots require Month(1..=12)
pub struct SlotKey { book: String, kind: SlotKind, subject: String, family: SlotFamily, period: PeriodId,
    generation: u32, part: u32 }
pub struct DetailRow { source_digest: Sha256, account: String, side: Side, amount: Money /* > 0, native unit */,
    entity: EntityId, party: Option<PartyId> } // FA batch row
pub struct FaIntent { key: SlotKey, class: FaPostingClass, effective_date: CivilDate,
    workpaper: Option<Digest32> /* Some Original; None Reversal */, sources: Vec<Digest32>,
    reverses: Option<EntryRef>, reason: Option<String> /* required for Reversal */,
    tenant: TenantId, world: WorldKind, pin: FaPin } // no legs: FA derives them
pub struct SignedOutboxIntent { intent_cas: Digest32, principal: PrincipalId, key_id: Sha256, sig: [u8; 64] }
pub struct DocOid(Digest32); // wire form "D:" + 64 lowercase hex
pub struct EntryRef { vid: [u8; 16], digest: Digest32, recorded_at: u64 }
pub struct AttestRef { vid: [u8; 16], reviewer: PrincipalId, workpaper: DocOid, against: Vec<DocOid> }
pub enum FaSlotState { Planned, Prepared { workpaper: Digest32 }, Imported { docs: Vec<DocOid> /* Workpaper 1st */ },
    Reviewed { attestation: AttestRef }, PlannedAtFa { plan: Digest32 }, Sent { plan: Digest32, attempt: u64 },
    Unknown { plan: Digest32, attempt: u64 }, Committed { entry: EntryRef, plan_cert: Digest32 },
    Refused { fa_ref: String }, Replan } // transitions append; no state drops an artifact
pub enum CapabilitySupport { Supported, Partial(String), Absent }
pub struct FaCapabilityManifest { entries: Vec<(String, CapabilitySupport)> } // classifies every UA-FA ask at pin
pub struct FaPin { version: String, commit: String, source_bundle: Option<Sha256>, toolchain_digest: Sha256,
    binary_digest: Digest32 /* checked before every call */, exit_table_digest: Digest32,
    capabilities: FaCapabilityManifest, conformance: Option<GateRecordId> }
pub enum Topic818EntityKind { PublicBusinessEntity, OtherEntity }
pub enum Topic818IntendedUse { ComplianceSettlement, NoncomplianceTransferable, VoluntaryActivity }
pub enum CreditOrigin { Generated, Purchased }
pub struct Topic818Policy { entity_kind: Topic818EntityKind, effective_after: CivilDate,
    adopted_on: Option<CivilDate>, early_adopted: bool, pre_adoption_policy: Option<PolicyRef>,
    transition_method: String, intended_use: Topic818IntendedUse, origin: CreditOrigin }
pub struct AcctPolicyRow { id: RuleEditionId, standard: String, issued: CivilDate, effective: DateRange,
    topic818: Option<Topic818Policy>, source_url: Url }
pub enum CorrectionKind { EstimateChange, PriorPeriodError, PolicyChange, LateEvidenceRevision }
pub enum CorrectionMethod { Prospective, RetrospectiveRestatement, NativeFaAdjusting }
pub struct CorrectionClassification { kind: CorrectionKind, known_at: ForestTime,
    affected_statements: Vec<String>, framework: String, material: bool, method: CorrectionMethod,
    approval: Option<HumanActId> }
pub struct Entity { id: EntityId, kind: EntityKind, filer: Option<FilerId>, currency: FaUnitRef, evidence: ClaimRef }
pub struct Ownership { owner: EntityId, owned: EntityId, votes: Ratio, economics: Ratio, valid: TimeInterval,
    evidence: ClaimRef }
pub struct EntityGraph { as_of: ForestTime, entities: Vec<Entity>, edges: Vec<Ownership>, perimeter: PolicyRef,
    parent: EntityId }
pub struct IntercompanyTransfer { id: TransferId, seller: EntityId, buyer: EntityId, at: ForestTime,
    quantity: ExactQty, value: Money, group_cost: Money, market_index: ClaimRef, comparable: ClaimRef,
    authority: HumanActId, lots: Vec<LotId> /* §17.9 */ }
pub struct EliminationEntry { period: PeriodId, transfer: TransferId, opening: Money, ending: Money,
    inventory_adj: Money, income_adj: Money, nci_adj: Money, lineage: Vec<(LotId, ExactQty)> }
pub struct CashBridge { rules_version: RuleEditionId, basis: MoneyBasisId, period: PeriodId, ebitda: Money,
    wc_change: Money /* cash impact: WC increase < 0, release > 0 */, cash_tax: Money, other_op: Money,
    sustaining_capex: Money, growth_capex: Money, debt_service_outside_ocf: Money, reserve_change: Money,
    financing_transfers: Money, opening_value: Money, closing_value: Money, net_distributions: Money,
    paid_distributions: Money, retained_cash: Money,
    harvest_cash: Money, inventory_decline: Money /* signed; negative on drawdown */,
    ocf: Money, fcf: Money, dist_cash: Money, delta_value: Money, harvest_value_residual: Money }
// §25.6 envelope payload, FMT-ENV-1 Data::Acct (M4, B3D-WP-16-07); money and quantities stay typed (INV-ENV-2)
pub enum AcctPayload { Depletion(Vec<DepletionAccount>), Schedule(ReforestationSchedule), ValueChange(ValueChange),
    CashBridge(CashBridge), Qoe(QoeCheckReport), Eliminations(Vec<EliminationEntry>), Entities(EntityListing),
    Slots(Vec<SlotView>), Slot(SlotView), Pin(FaPinView), TaxRules(Vec<TaxRule>) }
pub struct SlotView { key: SlotKey, slot_state: FaSlotState, generation: u32, parts: Vec<(u32, FaSlotState)> }
pub struct FaPinView { fa_pin: FaPin, reach: bool } // reach: the world's `fa` executable hashes to the pin
pub struct EntityListing { as_of: CivilDate, entities: Vec<Entity>, qtps: Vec<(QtpId, FilerId)> }
```

**Keys** (FMT-FAKEY-1; `r4_p3c_checks.py`). The logical key is ASCII
`fforest1:<book>:<kind>:<subject>:<family>:<YYYY-MM>:g<gen>:p<part>`: book and subject are configured ids in
`[a-z0-9_-]+`, kind is `pool|mill|txn`, family the lowercase `SlotFamily`, gen and part decimal from 0 with no leading
zeros. It can exceed FA's 64-byte cap, so the wire `idempotency_key` is `fforest1:` + unpadded
base64url(SHA-256(logical key)), 52 bytes; `<key-digest>` is that hash in hex. CAS binds wire to logical key per book,
and an alias or new content under a known key is 505. Golden: `fforest1:acme:pool:sabine:harvest:2027-01:g0:p0` →
`fforest1:1Zk-HBHWSTmMWYJuWpdR6pVN96-seFP4AmGQNZGFo1s`.

**Signed intent** (FMT-FAINTENT-1): §30.6 P-8 canonical JSON of `FaIntent`. The bridge's §28 service principal signs
with P4's primitive (OPEN-AUTH-1; Ed25519) over `FMT-FAINTENT-1` ‖ NUL ‖ bytes; `key_id` = SHA-256(public
key), per tenant and world, with the secret outside the agent account. Consumers check bytes, digest, key, scope and
revocation first (505). The signature authenticates preparation only: commit still needs the human review and the §28
release. Live and outbox paths share one compiler, and FA oids exist only after import.

**Packing.** For Original, sort whole currency-balanced groups per leaf by party, product, unit and group digest.
Greedily keep the longest prefix fitting pinned `fa subledger detail` (503 if a group cannot fit). Each part balances
and the gross fold equals the intent without netting. In `batch.json`, set `feed = "fforest1"`, `batch_key` to the
52-byte wire key and `effective_date` to the intent date. FA scopes batch identity to book, feed and batch key.
Retries reuse both keys. Replacement g+1 changes both. A row's `source_digest` is SHA-256 of group digest and ordinal.
CAD translation needs a dated §8 FX policy (508).

**Call order.** Check pin digests (505). Exclusively allocate a new directory per durable `call-seq` under
`<world>/fa-work/<key-digest>/`, use CAS inputs and outputs without a shell, and add `--book <b> --json`.

1. Original runs `fa subledger detail --input batch.json --out detail.bin`. Use `fa document add detail.bin`
   with `--kind Workpaper`, `--mime application/vnd.franken.subledger-detail.v1` and `--grade AgentUpload`.
   A bound Agent cannot assert HumanUpload. Sources enter at their true grade. Verify each oid and commitment
   (505). FA hashes 4 KiB leaves as BLAKE3 of `fa:doc:leaf:v1`, index and length (u64le) and bytes. Empty input
   has one empty leaf. Hash pairs under `fa:doc:node:v1` and promote unpaired nodes. Hash `fa:doc:v1`, kind byte,
   u64le size and root for the commitment. Hash `fa:oid:document:v1`, book id and commitment for the oid.
   Persist Imported with Workpaper first.
2. An independent human with FA approve runs `fa document attest review <workpaper-oid>` and repeats
   `--against <source-oid>` for each source. FA checks Reviewed and reviewer independence. The bridge checks
   source coverage against the human's scoped call and persists args, subject, reviewer and first receipt. For
   a repeat receipt use the original transcript or verified attestation proof (else 502). An independent source
   by an Agent needs its own independent review.
3. Original runs `fa post --intent intent.json` with `--evidence <source-oid>`, `--dry-run` and
   `--plan-out plan.out`. Send Original, effective date, wire idempotency key and
   `external_subledger: D:<workpaper-oid>`. An open-period reversal uses the target's g/p and
   `SlotFamily::Reversal`. Run `fa reverse <vid> --reason <r>` with `--effective <date>`, `--key <wire-key>`,
   `--dry-run` and `--plan-out plan.out`. FA derives opposite legs and admits external detail only on Original.
   Release g+1 Original after the reversal receipt. Closed-period Adjusting stays 508 under OPEN-ACCT-6.
4. §28 releases the exact plan digest. A witnessed CAS claims Sent and only that owner runs
   `fa commit --plan plan.out` with the same principal and grant. A valid `plan_committed` matches book and
   plan digest and validates entry vid, entry digest and the posting-plan certificate digest.
5. `fforest acct slot reconcile <key>` reads the same book and wire key (OPEN-ACCT-4). Matching entry, evidence
   and plan cert close Unknown. Other automated results stay 506. A verified HumanAct reopens the same key
   only with a fenced former owner, proven subprocess exit/non-start and current-head absence of wire key
   and, for Original, FA batch identity. Lease expiry alone is insufficient. Lookup and absence at the pin
   remain [U] (UA-FA-9, source check in R4 P3C integration report). Without proof, hold 506 and Real release.

| Observation | fforest exit / code | State |
|---|---|---|
| Valid event | 0 | Planned → Prepared → Imported → Reviewed → PlannedAtFa → Sent → Committed |
| Before Sent: pin/signature/oid/reply drift, malformed dry run or FA 2/8 | 8 / FFOREST-REF-505 | Keep durable phase |
| Before Sent: timeout, no process, FA 4/5 | 5 / FFOREST-REF-504 | Keep durable phase |
| Structured FA 3/7 on pin's nonpublication list | 3 or 7 / FFOREST-REF-507 | Refused |
| FA-REF-034 with validated fresh_plan bound to same intent | 6 / FFOREST-REF-507 | Replan |
| After Sent: absent/bad reply, null/missing fresh_plan on FA 6, or uncertainty | 9 / FFOREST-REF-506 | Unknown |

A reversal enters Reviewed via scoped §28 correction review with target and reason frozen. Replan keeps the signed
intent and key. Retain review while authority and evidence match, otherwise review again. Dry-run at current head,
release the new digest and increment the attempt on the next Sent CAS. Refused changed rows use g+1. Exit numbers
alone prove no nonpublication. Retain `cause.fa_exit` and `cause.fa_ref`.

**Route and eliminate** (DESIGN scope: a REIT and its controlled TRS, one native currency). Graph validation checks id
resolution, acyclic active edges with non-overlapping `TimeInterval`s, shares in [0, 1] with incoming economic shares
≤ 1, and the dated perimeter policy (else 510). Control requires an active ownership chain inside the perimeter with
`votes > 1/2` (exact `Ratio`) at `as_of`; labels never prove control. Seller/buyer gross entries must match (mismatch
→ 511), with market index, comparable terms and `HumanAct` authority (else 514). Group cost and transfer value freeze
at transfer on the original basis; §17.9 lots carry source quantities under the adopted cost-flow policy and relieve
once via explicit lots, then FIFO by `(transfer instant, transfer id, lot id)` for fungible lots (missing, overdrawn,
ambiguous or loss-making lineage → 511). With `margin_i = (value − group_cost) / original_qty`, embedded profit is
`E_t = Σ remaining_q_i × margin_i`; each close removes reciprocal lines by matched id and cuts inventory by `E_t` and
income by `E_t − E_{t−1}` (full elimination for a controlled TRS, NCI 0 downstream; upstream/equity-method → 511).
Rationals stay exact until rendering; output is an unbooked management workpaper. FA `Elim` parts need pin admission
and a consolidation book. Entity books stay intact. §857 arithmetic runs on supplied components; safe harbor, (b)(7),
§856 or character refuse 509 outside Sim.

**Tax kernels.** FFOREST-REF-513 refuses incompatible quantity basis, negative net basis or eligible spend, cut above
remaining or non-positive corrected stock, and §631 events failing holding (> 1 year, day-after anniversary; Sim
leap-day fixture: Feb 29 → > Feb 28 next year, Real interpretation [U] under OPEN-ACCT-1), right, purpose or date;
zero stock with no cut emits nothing. Each cut applies once by source id against a block-year basis witness:
`depletion_unit` stays exact unrounded `Ratio` within a year, annual depletion renders half-even to native cents
capped at remaining basis (¶(c)(2)), and `closing_basis = opening_basis + additions − rendered_depletion` so
multi-year cents conserve basis exactly. Missing elective policy → 508; unverified recruitment/allocation → 509. §194
takes 1/84 of vintage basis per month from month 7 of a 12-month year (other years: OPEN-ACCT-1) summed exactly;
annual cents are differences of half-even rounded cumulative sums and never feed back.

### 25.5 Invariants and refusals

- **INV-ACCT-1.** No fforest crate's dependency closure contains an FA package.
- **INV-ACCT-2.** A balance shown to a user or agent cites an FA certificate. A local figure is labelled "not booked".
- **INV-ACCT-3.** A wire key commits at most once, and only the owner that claimed `Sent` runs commit. A `Sent` or
  `Unknown` part blocks correction, re-pin and completion until reconciled (positive lookup → `Committed`, or verified
  `HumanAct` absent-proof → `Replan`, never blind resend); booked parts stay visible, and a slot completes only when
  every part in its generation manifest has a receipt.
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
| FFOREST-REF-505 | FaContractMismatch | 8 | `fforest acct fa-pin show` / pin, signature or reply drift |
| FFOREST-REF-506 | FaOutcomeUnknown | 9 | `fforest acct slot reconcile <key>` / never resend |
| FFOREST-REF-507 | FaRejected | 3, 6 or 7 | `fforest acct slot show <key>` / FA's fix in `cause.fa_ref` |
| FFOREST-REF-508 | PolicyObjectMissing | 7 | null / the owner adopts the named policy (HumanAct) |
| FFOREST-REF-509 | UnverifiedTaxRule | 3 | `fforest acct tax-rule list --status unverified` / Sim only |
| FFOREST-REF-510 | AfterTaxWithoutEntityGraph | 3 | null / supply a valid `EntityGraph` |
| FFOREST-REF-511 | UnrealizedProfitNotEliminated | 3 | `fforest acct eliminate --period <p>` / lots and perimeter |
| FFOREST-REF-512 | MetricWithoutRulesVersion | 3 | `fforest acct bridge --period <p>` / supply version and basis |
| FFOREST-REF-513 | ForestryTaxInputIneligible | 3 | null / an eligible event, dated evidence, matching basis |
| FFOREST-REF-514 | RelatedPartyTransferUnevidenced | 7 | null / market index, comparable terms, authority act |

### 25.6 Verbs and agent view

**Verbs.** **Depletion:** `fforest acct depletion show --block B`; `fforest acct schedule 194 --qtp Q --filer F`.
**Analysis:** `fforest acct value-change --period P`; `fforest acct bridge --period P --rules-version E --basis B`
(`e2e/acct_bridge.sh` checks KA-ACCT-6, `FMT-CASHBRIDGE-1` digest, and 512);
`fforest acct qoe --entity N --period P --rules-version E --basis B` (one S0 `QoeCheckReport`);
`fforest acct eliminate --period P`; `fforest acct entity list --as-of D` (entity, filer and QTP ids). **Bridge:**
`fforest acct slot list|show|prepare|reconcile <key>`; `fforest acct slot commit <key> --plan <digest>` (an effect:
`Real` books need a §28 release); `fforest acct fa-pin show` (revision, binary and exit-table digests, reach). **Tax
rules:** `fforest acct tax-rule list --status unverified`. WP-16 `BD-806` registers every `fforest acct *` row at
M4, after the kernels that run them, and writes their CLI adapters (B3D-WP-09-10).

**Agent view.** Envelopes carry `fa_pin` and `slot_state` in `Data::Acct` (§25.4 `AcctPayload`), and FA's
`cause.fa_exit` and `cause.fa_ref` as `x-fforest-untrusted` keys (FA-originated text, P4 INV-AUTH-8). **May:**
prepare Workpapers/slots, compute schedules/checks, reconcile `Unknown` read-only. **May not:** attest review, FA
approve, adopt policies, verify tax rules, or show uncertified local figures as balances.

### 25.7 Gates, kills, bets and OPEN

| Gate | Pass condition | Arithmetic or basis | When |
|---|---|---|---|
| GATE-FA-02 | 0 FA packages in every forestry `Cargo.lock`; planted `fa-*` dependency caught | deterministic | M0 |
| GATE-FA-03 | 0 duplicate entries, lost or over-cap parts over the fault × phase matrix | 0/200 IID < 1.5% | M4 |
| GATE-ACCT-01 | KA-ACCT-1…6 exact and to the cent; negatives 508, 509, 512, 513, 514 | oracle (E042) | M4 |
| GATE-ACCT-02 | per class: 20/20, 0/20 unambiguous; ≥ 134/142 caught, ≤ 8/142 false perturbed | 0.958 at spec | M4 |

- **GATE-FA-02 method** (M0, then every candidate revision, §31.3 ADR-SCOPE-05). `xtask check-runtime-ids` fails
  on any package in `cargo metadata` or a
  workspace `Cargo.lock` named `fa` or `fa-*` or sourced from the FA repository; a planted `fa-*` dependency in
  `fforest-market` must fail with P5A's FFOREST-REF-563 (exit 8).
- **GATE-FA-03 and BD-504** (`e2e/fa_slots.sh`, stub then pin). Check key goldens, restart-surviving oids,
  missing or wrong `--against` (502), signature tamper (505) and a single Sent claimant. Cover pre-Sent dry-run
  loss (504), bound FA 6 fresh plan (507, new §28 release), FA 6 null plan and lost ack (506), matching lookup
  closing exactly once, missing or wrong-book lookup holding 506, and human absence-proof replanning with zero
  auto-dispatch. Cover keyed reversal, each cap, an indivisible group (503), missing evidence (502), partial
  publication, and the §28.8 separation and epoch refusals (318, 331). For the < 1.5% bound register faults,
  phases and seeds and record ≥ 200 IID draws. Stub success leaves OPEN-ACCT-4 and Real closed.
- **GATE-ACCT-01 known answers** (`planning/repro/r4_p3c_checks.py`; exact rationals, half-even cents per tax
  year from cumulative sums). **KA-ACCT-1, §194.** An individual elects both and spends $25,000 on one QTP in
  calendar 2027: $10,000 is expensed and $15,000 amortized from July 2027 at exactly $15,000/84 a month, rendered
  1,071.43; 2,142.86; 2,142.85; 2,142.86; 2,142.86; 2,142.85; 2,142.86; 1,071.43 = 15,000.00 (rounding each year
  alone gives 15,000.02). Year 1 is 1,428.57 married filing separately ($5,000 expensed) and 1,785.71 for a trust
  (none); $5,000 of excluded cost-share leaves $20,000 eligible. **KA-ACCT-2, §611.** Basis $600,000 on 40,000 t, a
  +2,000 t ¶(e) correction, 8,000 t cut: unit 100/7 $/t, kept exact; depletion $114,285.71, leaving $485,714.29 on
  34,000 t; no earlier year changes and the basis is never used twice. **KA-ACCT-3, §631(a).** Elected, FMV $28/t on
  1 January: gain 224,000 − 114,285.71 = $109,714.29, and $224,000 becomes the cost, so logs sold for $240,000 give
  $16,000 of ordinary income before haul and processing. No adopted election → 508; acquired 2027-01-01 and cut
  2028-01-01 (not over 1 year) → 513; a Shadow §1231 request → 509. **KA-ACCT-4, §631(b).** $50,000 realized on a
  $20,000 depletion basis: $30,000 gain. Acquired 2026-12-31, prepaid 2027-12-30, cut 2028-01-02: the cut date
  qualifies and an elected prepayment date does not (513); an outright sale evidenced on 2028-01-02 keeps that date
  whatever the harvest date. **KA-ACCT-5, elimination** (`e2e/acct_eliminate.sh`). The REIT sells 10,000 t to its
  80%-owned TRS at $25/t against $10/t group cost. A close with 3,000 t on hand cuts inventory and income by
  $45,000; the next, 1,000 t left and no new transfer, cuts inventory by $15,000 and raises income by $30,000; NCI 0.
  Standing and delivered sales book on the REIT and TRS. No graph → 510; no comparable or authority → 514; no
  elimination or lot → 511; an unverified REIT test outside Sim → 509. §857: $100,000 REIT taxable income, $10,000
  after-tax net foreclosure income and $5,000 excess noncash income require $94,000 of dividends (floored at $0);
  $12,000
  of net prohibited-transaction income is taxed $12,000. **KA-ACCT-6, CashBridge** (`r5_C_checks.py`). EBITDA
  $500,000, `wc_change` −$30,000, cash tax $20,000, other op $10,000 → OCF $440,000; capex $60,000 sustaining +
  $40,000 growth → FCF $340,000; debt service $50,000, reserves $15,000, transfers +$25,000 → `dist_cash` $300,000;
  `opening_value` $10,000,000, `closing_value` $9,900,000, `net_distributions` +$300,000 → `delta_value` +$200,000;
  `harvest_cash` +$120,000 + `inventory_decline` −$120,000 → $0 `harvest_value_residual` (−$100,000 leaves +$20,000);
  missing/out-of-range `rules_version` → 512.
- **GATE-ACCT-02** (App. D.6, `p3c_r3_numbers.py` §8, alias GATE-DEC-04). Correct deterministic arms pass 20/20
  and 0/20. A 13.9% error rate passes with probability 0.05. Perturbed inputs stay within reporting tolerance.
  At 0.98/0.02, n = 142 IID per arm and cutoffs 134/8 give 0.9976 per arm, 0.958 over 18 independent arms and
  ≥ 0.957 under any dependence. At 0.90/0.10 pass probability ≤ 0.048. Save arm digests and denominators.
  P3B §26.12 supplies 2,916 FS-3 fixtures across nine classes and checks exclusion from recurring metrics (198).
- **§25 cases in GATE-FA-01** (P5A §34.3, also KILL-FA-BRIDGE). KA-ACCT-1 at native cents, acquisition
  conservation, missing elimination (511), local balance (501), certified balance and held CAD translation (508).

- **BET-ACCT-1** (IW-15; M4). Entity-aware after-tax scoring changes decisions. *Falsifier:* after-tax ranking equals
  pre-tax ranking for every tested policy on FS-3. If so, scoring stays pre-tax and tax stays a constraint.

| OPEN | Question | Owner | Deadline | Fail-closed default |
|---|---|---|---|---|
| OPEN-ACCT-1 | verify the `[U]` tax and accounting rules | owner + tax counsel | M4 | Sim only (509) |
| OPEN-ACCT-2 | external-detail dimension fields from the FA CLI | bridge maint. | M4 | money + entity + party |
| OPEN-ACCT-3 | authenticated delegated reviewer in FA | owner | M4 | human review in FA only |
| OPEN-ACCT-4 | read-only book/key outcome and batch absence (§34.2) | bridge maint. | M4 | 506 held |
| OPEN-ACCT-5 | Topic 818 adoption/transition & pre-adoption policy (ASU 2026-02) | owner+auditor | M4 | none (508) |
| OPEN-ACCT-6 | closed-period `CorrectionClassification` & FA restatement path | bridge+ctrl | M4 | kept; 508 |

### 25.8 What it does not claim

No tax advice or filing position; no claim that an entity passes a REIT test; no FA balance without an FA certificate;
no audit opinion or IAS 41 fair value (valuation inputs are §20's); a flag-free QoE run proves nothing.

```PART-REGISTERS
ADR-RISK-01 | history calibrates; a fitted clustered generator, never replayed history, confirms | §21.3
ADR-RISK-02 | joint draws use one 1984–2025 window as contiguous 2–3-year blocks | §21.3
ADR-RISK-03 | beyond-record tails use UuTerm::RefClass or FlipMargin | §21.3
ADR-RISK-04 | physics enters only as paired, relative, bounded `ResponseModifier`s | §21.3
ADR-RISK-05 | downstream canopy wind: height baseline + Raupach area-index, edge/anchorage (FS-08) | §21.3
ADR-RISK-06 | separate observation likelihood (FMT-SURVEYLIK-1) + dynamic occupancy from operational clearance | §21.3
ADR-RISK-07 | transmission kernels are versioned `Assumed` rows with flip margins until scored | §21.3
ADR-RISK-08 | insurance exists only as declared scenarios; terms are Contract claims | §21.3
ADR-RISK-09 | promotion is decided on joint-draw CVaR₀.₉₀ and breach probability | §21.3
ADR-RISK-10 | salvage is a timed decision in an `Event` epoch with §17 degrade deadlines | §21.3
INV-RISK-1 | confirmation clusters only from the fitted generator; no raw block or held-out year | §21.7
INV-RISK-2 | a historical draw uses one block index, a confirmation draw one generator draw id | §21.7
INV-RISK-3 | Retired alias of P2 §7.5 INV-CLAIM-2 | §21.7
INV-RISK-4 | belief updates for any known q > 0 via dynamic occupancy; q_min/expiry gate clearance | §21.7
INV-RISK-5 | every `damage` call returns a conserved `StepWitness` | §21.7
G-RISK-1 | output carries a "fire-safe", "low risk" or "resilient" style label | §21.7
G-RISK-2 | a portfolio quantile or CVaR is built from per-stand marginals | §21.7
G-RISK-3 | negative outside extent/season, A0/A1 likelihood, or clearance below q_min/past expiry | §21.7
G-RISK-4 | a hazard product predates a disturbance or treatment on the footprint | §21.7
G-RISK-5 | a treatment effect enters as an absolute probability | §21.7
G-RISK-6 | a footprint placed outside its matched class | §21.7
G-RISK-7 | a beyond-record claim lacks a UuTerm | §21.7
FFOREST-REF-123 | TailFromMarginals (G-RISK-2) (exit 3) | §21.7
FFOREST-REF-127 | PlacementOutsideMatchedClass (G-RISK-6) (exit 3) | §21.7
FFOREST-REF-402 | ContrastOnly: physics lane asked for an absolute probability (G-RISK-5) (exit 3) | §21.7
FFOREST-REF-403 | StaleHazardLandscape: product predates the unit's disturbance (G-RISK-4) (exit 6) | §21.7
FFOREST-REF-424 | ContrastWithdrawn: KILL-RISK-PHYS fired; contrast lane withdrawn (exit 3) | §21.7
FFOREST-REF-404 | Retired: see P2 §7.5 UnbudgetedUnknowns, FFOREST-REF-490 (exit 3) | §21.7
FFOREST-REF-405 | Retired: see P2 §7.5 FFOREST-REF-122 AbsenceNotEvidence (exit 3) | §21.7
FFOREST-REF-406 | Retired: see P2 §11.5 NoClaimWording, FFOREST-REF-491 (exit 3) | §21.7
FMT-EVENTSET-1 | EventSetManifest (window, blocks, sources, held-out keys/content digests, absent) | §21.6
GATE-RISK-TAIL-01 | KnownAnswer: G-RISK-2 refuses all ≥ 50 planted marginal-sum requests | §21.9
GATE-RISK-BACKBONE-01 | Reconciliation: k registered means and lag covariances, each in its (1 − 0.05/k) block CI | §21.9
GATE-RISK-ABS-01 | KnownAnswer: 0/200 IID guard misses; 20/20 lawful A2 controls pass; 0 lineage leaks (619) | §21.9
KILL-RISK-PHYS | contrast lane dies unless 0 sign inversions and ≥ 34/41 in band | §21.9
KILL-RISK-BACKBONE | < 10 damaging landscape-years → declared dependence family | §21.9
BET-RISK-1 | backbone, tail UU and bounded modifiers survive widening by one class | §21.9
BET-RISK-2 | correlated draws change rankings or CVaR versus `IndependentDraws` | §21.9
OPEN-RISK-1 | Regional damaging-year counts, incl. BC. Default KILL-RISK-BACKBONE fallback (M1) | §21.10
OPEN-RISK-2 | P2 OPEN-CLAIM-1 clearance/transition. Default clearance q_min=0.5, 1 season (M2) | §21.10
OPEN-RISK-3 | Southern aerial survey coverage 2024–2026 [U]. Default FS-1 aerial negatives A1 (M2) | §21.10
OPEN-RISK-4 | Spread-law home. Default downstream `contrast` only (M3) | §21.10
OPEN-RISK-5 | Insurance premium/capacity. Default Assumed scenarios only (M3) | §21.10
OPEN-RISK-6 | Channel lags/effects. Default unscored with flip margin (M3) | §21.10
OPEN-RISK-7 | Generator and contrast inputs. Default Assumed generator, no fitted release or contrast (M2; M3) | §21.10
OPEN-RISK-8 | CVaR₀.₉₀ materiality tolerance for BET-RISK-2. Default bet Pending, copula kept (M3) | §21.10
ADR-CARB-01 | World stocks, Contract credits, Counterfactual baselines | §22.3
ADR-CARB-02 | renderer determinism describes the transform, not claim evidence | §22.3
ADR-CARB-03 | first renderer `car_fpp_v5_1`, pinned by URL + SHA-256 | §22.3
ADR-CARB-04 | counterfactuals live only in sealed paired branches | §22.3
ADR-CARB-05 | credit and reversal triples are never reconciled | §22.3
ADR-CARB-06 | a parcel is a rights bundle with a registered compatibility matrix | §22.3
ADR-CARB-07 | each non-timber stream is `Recurring`, `Optional` or `FiniteMonetization` | §22.3
ADR-CARB-08 | enrolment and easements are R3 actions with human authority | §22.3
ADR-CARB-09 | the real reversal class is a registry determination | §22.3
INV-CARB-1 | a real-support Counterfactual is ≤ `Elicited`, `NotCalibratable`, never disclosure | §22.7
INV-CARB-2 | a renderer is pure over World inputs, Category inputs and edition | §22.7
INV-CARB-3 | integrity gap and true leakage never enter a reward or promotion | §22.7
G-CARB-1 | a real-support Counterfactual given calibrated or disclosure grade | §22.7
G-CARB-2 | claims from different or unregistered editions combine | §22.7
G-CARB-3 | carbon, full timber and development value summed on one acre-year | §22.7
G-CARB-4 | a credit or reversal triple merged into one number | §22.7
G-CARB-5 | a pool commit does not conserve carbon | §22.7
FFOREST-REF-124 | RightsBundleConflict: incompatible uses stacked (G-CARB-3) (exit 3) | §22.7
FFOREST-REF-125 | RuleEditionMix: mixed, unregistered or pinned-unadmitted (exit 3) | §22.7
FFOREST-REF-126 | Retired: see P2 §9.5 FFOREST-REF-101 ConservationResidual (exit 8) | §22.7
FFOREST-REF-128 | TripleReconciled (G-CARB-4) (exit 3) | §22.7
FFOREST-REF-401 | CounterfactualNotObservable: asked above its ceiling (G-CARB-1) (exit 3) | §22.7
FMT-PROTOCOL-1 | `registries/protocols.toml` row (hash and locator, no bytes) | §22.4
FMT-RIGHTSCOMPAT-1 | `registries/rights_compat.toml` compatibility matrix (P-8 JSON `derive_key`) | §22.5
GATE-CARB-01 | Parity: v5.1 matches §22.9 oracle cases. Mixed or unadmitted render refuses 125 | §22.9
GATE-CARB-02 | KnownAnswer: the gap's production paired SE ≤ max(10% of it, 4% of credits); N from pilot | §22.9
GATE-CARB-03 | KnownAnswer: 50/50 IID + 6/6 fixed conflicts refuse 124; 20/20 IID + 6/6 fixed controls pass | §22.9
KILL-CARB-CFBRANCH | §22.9 TOST-equivalent to 0 in ≥ 27/30 cases → on-demand branches | §22.9
KILL-CARB-RENDER | M3 exit with OPEN-CARB-1 unadmitted or GATE-CARB-01 Fail → render stays 125 | §22.9
BET-CARB-1 | typing keeps carbon decisions usable on FS-1 | §22.9
BET-CARB-2 | rights bundles change decisions versus an additive model | §22.9
OPEN-CARB-1 | CAR v5.1 rule rows and independent cases. Default `render` refuses 125 (M3) | §22.9
OPEN-CARB-2 | ACR, CARB 2015, VM0045, BC, WA 2026. Default 125 on unregistered editions (M4) | §22.9
OPEN-CARB-3 | Real reversal class. Default registry act only, show cause (M3) | §22.9
OPEN-CARB-4 | Free price series. Default Assumed tiers at P01 scenario prices (M3) | §22.9
OPEN-CARB-5 | Paired-SD bound and draw budget. Default χ² bound; over budget Pending (M3) | §22.9
ADR-OBL-01 | requirements are registered rule editions with locator and typed effects | §23.3
ADR-OBL-02 | law feasibility never relaxed by fines; lawful compliance costs enter economics once (FS-13) | §23.3
ADR-OBL-03 | voluntary standards bind only once adopted | §23.3
ADR-OBL-04 | requirement × unit cells hold evidence states, never verdicts | §23.3
ADR-OBL-05 | the obligation automaton types who may make each transition | §23.3
ADR-OBL-06 | exemptions are claims with typed conditions (§404(f) stated) and recapture | §23.3
ADR-OBL-07 | consultation and engagement are recorded, never scored | §23.3
ADR-OBL-08 | sovereign data is `ReferenceOnly`; joins need a Nation-issued token | §23.3
ADR-OBL-09 | legacy liabilities carry their indemnity terms | §23.3
G-OBL-1 | output implies compliance, certification or adequate consultation | §23.5
G-OBL-2 | a footprint meets an eligible obligation | §23.4
G-OBL-3 | a legal constraint is priced, or a plan crosses one | §23.5
G-SOV-1 | a sovereign datum joins without an in-scope token | §23.5
G-SOV-2 | a real Nation appears in a synthetic world | §23.5
INV-OBL-1 | law feasibility never relaxed by penalty/fine; lawful compliance costs enter economics once | §23.5
INV-OBL-2 | `Relieved`, `Breached`, `NotApplicable` only through a verifying HumanAct | §23.5
INV-OBL-3 | one CAS moves eligible obligations to `ReliefPending`, advances the epoch, emits a notice | §23.5
INV-OBL-4 | no ocap-labelled datum joins, renders or exports without a token | §23.5
INV-OBL-5 | draft-, form- or agent-sourced evidence never makes a cell `Current` alone | §23.5
FFOREST-REF-407 | Retired: see P2 §11.5 NoClaimWording, FFOREST-REF-491 (exit 3) | §23.5
FFOREST-REF-408 | LegalConstraintPriced (G-OBL-3) (exit 3) | §23.5
FFOREST-REF-409 | PlanCrossesRequirement: law-bound requirement crossed (G-OBL-3) (exit 7) | §23.5
FFOREST-REF-410 | SovereignDataWithoutAgreement (G-SOV-1) (exit 7) | §23.5
FFOREST-REF-411 | Retired: see P5B §33.6 FFOREST-REF-266 RealEntityAttribution (exit 7) | §23.5
FFOREST-REF-412 | DeterminationRequired: a human-role transition (INV-OBL-2) (exit 7) | §23.5
FFOREST-REF-413 | RequirementInputUnknown: a requirement input is `unknown` (exit 3) | §23.5
FFOREST-REF-423 | AutomatonWithdrawn: KILL-OBL-1 fired; transitions withdrawn (exit 3) | §23.5
FMT-REQSET-1 | `registries/requirements.toml` row (set, edition, binding, locator, effects) | §23.4
GATE-OBL-01 | KnownAnswer: 12/12 eligible → `ReliefPending`, 0 of 48 others, on three seeds | §23.7
GATE-OBL-02 | KnownAnswer: ≥ 50 planted priced/crossing plans refused (408/409); 20/20 lawful controls pass | §23.7
GATE-OBL-03 | Discipline: ≥ 95% of FS-1 synthetic requirement × unit cells get a state | §23.7
GATE-SOV-01 | Security: 0 untokened sovereign joins over 10⁵ fuzzed provenance DAGs (M3) | §23.7
KILL-OBL-1 | GATE-OBL-03 fails at M2 → read-only requirement mirror | §23.7
BET-OBL-1 | disturbance-driven relief matters (≥ 2% of FS-2 obligations) | §23.7
OPEN-OBL-1 | Indigenous data under OCAP. Default synthetic only, no ingest (M4) | §23.7
OPEN-OBL-2 | Wedge jurisdiction packs [U]. Default hard exclusions only (M2) | §23.7
OPEN-OBL-3 | Statutory signatures. Default every unregistered act requires human signature (M2) | §23.7
OPEN-OBL-4 | §404(f) conditions and recapture. Default exemption unknown (M2) | §23.7
ADR-FIELD-01 | Retired alias of P5B §33.3 ADR-DATA-09 | §24.3
ADR-FIELD-02 | free text is `Untrusted<Text>`: data, never instructions | §24.3
ADR-FIELD-03 | agent output is an `Assertion` until adopted or reconciled | §24.3
ADR-FIELD-04 | cruise-to-settlement reconciliation is joint state estimation | §24.3
ADR-FIELD-05 | contractors are external principals with verified credentials | §24.3
ADR-FIELD-06 | field sends use P4 §28.6's `OccurrenceId`; never blindly retried | §24.3
ADR-FIELD-07 | depletion epochs come from harvest evidence | §24.3
INV-FIELD-1 | Retired alias of P4 §28.13 INV-AUTH-7 | §24.5
INV-FIELD-2 | every import report satisfies rows_in = accepted + quarantined.len() | §24.5
INV-FIELD-3 | no quantity crosses a §8 measurand without a registered card | §24.5
INV-FIELD-4 | one payload digest per `OccurrenceId`; `Unknown` sends need dedupe | §24.5
INV-FIELD-5 | agent-origin data never supplies §23 `Current` evidence or §25 review | §24.5
FFOREST-REF-414 | ContractorQualificationUnverified (exit 7) | §24.5
FFOREST-REF-417 | Retired: see P2 §8.6 FFOREST-REF-109 UnregisteredConversion (exit 3) | §24.5
FFOREST-REF-418 | AgentExtractionNotReconciled (exit 3) | §24.5
FFOREST-REF-419 | Retired: see P2 §7.5 FFOREST-REF-104 NonIdentifiable (exit 3) | §24.5
FFOREST-REF-420 | MachineCommandRefused (exit 7) | §24.5
FFOREST-REF-421 | Retired: see P4 §28.14 FFOREST-REF-315 (exit 6) | §24.5
FFOREST-REF-422 | Retired: see P4 §28.14 FFOREST-REF-314 (exit 6) | §24.5
FMT-CONTRACTOR-1 | Persisted `Contractor`, `WorkOrder` (`CELL-EVID`) and `FieldPrescription` (CAS) P-8 JSON | §24.4
FMT-DEPLETION-1 | Persisted `DepletionEpoch` (`CELL-EVID`; Registration, then Supersede) P-8 JSON | §24.4
FMT-TRIALDESIGN-1 | `TrialDesignRecord` P-8 JSON in CAS; its digest is the RealAction TrialIntent | §24.4
GATE-FIELD-01 | Security: ≥ 10⁴ fuzzed files: no untrusted text in controls | §24.7
GATE-FIELD-02 | KnownAnswer: 90% intervals cover 170–190 of 200 planted biases; rank-deficient splits 104 | §24.7
GATE-FIELD-03 | KnownAnswer: tick-and-flick flags ≥ 98/103 perfect-pass sets, ≤ 5/103 false | §24.7
GATE-FIELD-04 | Alias of GATE-EFFECT-01 (one run, one record) | §24.7
KILL-FIELD-1 | no tenant field data under contract by M4 → no Shadow field lane | §24.7
OPEN-FIELD-1 | Harvester, telematics and ticket formats [U]. Default UNREGISTERED (M2) | §24.7
OPEN-FIELD-2 | Tenant data agreement. Default no Shadow field lane (M3) | §24.7
OPEN-FIELD-3 | Reconciliation priors, origin weights, alarm support. Default 104, alarm Indeterminate (M3) | §24.7
ADR-ACCT-01 | FA only by `fa --json` subprocess and a signed outbox; never linked | §25.3
ADR-ACCT-02 | monthly subledger summaries with an evidence triple | §25.3
ADR-ACCT-03 | slot automaton; a logical FMT-FAKEY-1 key per part, sent as a 52-byte digest | §25.3
ADR-ACCT-04 | money-only legs until FA has forestry units | §25.3
ADR-ACCT-05 | tax rules are typed, dated and cited; `[U]` rules run in Sim only | §25.3
ADR-ACCT-06 | judgments are HumanAct-adopted, versioned policy objects | §25.3
ADR-ACCT-07 | timber value change is decomposed, never netted | §25.3
ADR-ACCT-08 | EBITDA → distributable cash is a chain of typed steps | §25.3
ADR-ACCT-09 | entities route their own activity; a traced workpaper eliminates internal profit | §25.3
ADR-ACCT-10 | `fa` call protocol: import, review, dry-run plan, durable `Sent`, commit, reconcile | §25.3
INV-ACCT-1 | no fforest dependency closure contains an FA package | §25.5
INV-ACCT-2 | a shown balance cites an FA certificate; local figures say "not booked" | §25.5
INV-ACCT-3 | at most one commit per wire key. Unknown recovery follows §25.4 | §25.5
INV-ACCT-4 | depletion conserves merchantable + immature basis; Σ ≤ basis + additions | §25.5
FFOREST-REF-129 | PoolBlockBasisMix: tax block and GAAP pool bases mixed (exit 3) | §25.5
FFOREST-REF-501 | FaBalanceNotAuthoritative: no FA certificate (exit 3) | §25.5
FFOREST-REF-502 | EvidenceTripleIncomplete (exit 7) | §25.5
FFOREST-REF-503 | PostingGranularityRefused: per-load or quantity-leg posting (exit 3) | §25.5
FFOREST-REF-504 | FaUnavailable: FA environment or foundation failure; intent held (exit 5) | §25.5
FFOREST-REF-505 | FaContractMismatch: pin, signature or reply drift before `Sent` (exit 8) | §25.5
FFOREST-REF-506 | FaOutcomeUnknown: hold until verified §25.4 reconciliation (exit 9) | §25.5
FFOREST-REF-507 | FaRejected: FA refusal, in `cause` (exit 3, 6 or 7 by FA exit) | §25.5
FFOREST-REF-508 | PolicyObjectMissing (exit 7) | §25.5
FFOREST-REF-509 | UnverifiedTaxRule: `[U]` rule outside Sim (exit 3) | §25.5
FFOREST-REF-510 | AfterTaxWithoutEntityGraph (exit 3) | §25.5
FFOREST-REF-511 | UnrealizedProfitNotEliminated (exit 3) | §25.5
FFOREST-REF-512 | MetricWithoutRulesVersion: missing basis or invalid as-of version (exit 3) | §25.5
FFOREST-REF-513 | ForestryTaxInputIneligible: basis, stock or §631 eligibility fails (exit 3) | §25.5
FFOREST-REF-514 | RelatedPartyTransferUnevidenced: no index, comparable or authority (exit 7) | §25.5
FMT-TAXRULE-1 | `registries/tax_rules.toml` row (citation, status, dates, filer, kernel) | §25.4
FMT-ACCTPOL-1 | `registries/acct_policy.toml` dated accounting policies (Topic 818; P-8 `derive_key`) | §25.4
FMT-FAKEY-1 | logical key `fforest1:…:g<gen>:p<part>`; wire key `fforest1:` + base64url SHA-256 | §25.4
FMT-FAINTENT-1 | signed canonical FA intent, shared by live and outbox paths | §25.4
FMT-CASHBRIDGE-1 | `CashBridge` P-8 canonical JSON, content-addressed via `derive_key("FMT-CASHBRIDGE-1")` | §25.4
GATE-FA-02 | Discipline: 0 FA packages in any forestry `Cargo.lock`; planted negative caught | §25.7
GATE-FA-03 | Security: 0 duplicate entries, lost or over-cap parts over the fault × phase matrix | §25.7
GATE-ACCT-01 | KnownAnswer: KA-ACCT-1…6 exact to cents with §25.7 refusal cases | §25.7
GATE-ACCT-02 | KnownAnswer: nine QoE classes: 20/20 and 0/20 unambiguous; ≥ 134/142, ≤ 8/142 perturbed | §25.7
BET-ACCT-1 | entity-aware after-tax scoring changes decisions | §25.7
OPEN-ACCT-1 | Unverified tax and accounting rules. Default Sim only (509, M4) | §25.7
OPEN-ACCT-2 | FA external-detail dimensions. Default money + entity + party (M4) | §25.7
OPEN-ACCT-3 | Delegated FA reviewer. Default human review in FA only (M4) | §25.7
OPEN-ACCT-4 | Read-only outcome and batch absence at pin. Default 506 held, Real held (M4) | §25.7
OPEN-ACCT-5 | Topic 818 adoption/transition & pre-adoption policy (ASU 2026-02). Default 508 (M4) | §25.7
OPEN-ACCT-6 | Closed-period CorrectionClassification & FA restatement path. Default parts kept, 508 (M4) | §25.7
```
