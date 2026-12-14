# fforest-market::regime contract

Status: §15.3–§15.8 and §16.4 regime types, closed `ObservedQuantity` table, digest-checked synthetic Sim rule editions (`editions_sim.json`), legality checker (`FFOREST-REF-140/141/142/144/146`), response-card class-key/box admission (`FFOREST-REF-143`), K3 `slate` (`ExecutableBaseline`, `AnalyticalComparator`, `StandRegimeSlate`), `ADR-REG-01` `RegimeColumn` compilation (`compile_regime_columns`, `FFOREST-REF-145` `UndebitedYield`, `INV-REG-4/5/6/8`), `compare` (`RegimeComparison`, `ContrastVerdict`, `FlipQuantity`, `FlipThreshold`, `CarryChoice`/`FFOREST-REF-147`, `CompiledRegimeArm`, `INV-REG-7`, `BD-184`), `search` (`ADR-REG-07` `RegimeGrammar`, `RegimeSearchReport`, `FFOREST-REF-139` `GrammarTooLarge`, nested `16/32/64` race, disjoint `64`-draw holdout, deterministic Holm-Bonferroni screening; `BD-183`/`BD-186`), `KILL-REG-LEGAL` frozen reviewed-library fallback, `GATE-REG-LEGAL-01` (`BD-182`), `GATE-REG-KA-01` integration suite (`BD-185`), `GATE-REG-SEARCH-01` integration suite (`BD-183`), and `FMT-REGIME-1` P-8 codec exist alongside supplied physical compilation (`BD-181`). Formal §0.4 completion, `BD-735` `KA-ADV-INTERIOR` cross-check, registered CLI verbs + E2E scripts (`BD-186`), and registered-host `FMT-GATEREC-1` gate exports remain open.
Determinism: `types`, `legality`, `admission`, `slate`, `compare`, `gate_legal`, and `fmt_regime` are exact deterministic P-8/BLAKE3/SHA-256/WideFrac (with `L-02` `det::pow` for the 95% bound); `compile`, `CompiledRegimeArm`, and `physical` execute deterministic floating growth and thinning on one ISA with canonical P-8/BLAKE3 column and terminal-state digests and deterministic `fforest-core::rand` observation noise (`INV-REG-8`).

## Purpose, layer, closure and unlock

The K2 market/ops regime boundary joins the existing growth, harvest and regeneration kernels. Closure: main.
It compiles one explicitly supplied stand trajectory without introducing another biological implementation.

## Ownership and exclusions

`physical::compile_physical_regime` consumes a stand opening, complete StepContext, explicit civil/site-year
boundaries, scheduled actions and a callback supplying fresh five-year growth terms. The callback receives the
actual post-treatment stand, all prior interventions, its current context, seed and knowledge date. No extra
thinning-release multiplier, natural ingrowth, taper, yield or price is inferred.

### Site-conditioned physical rotations

`compile_site_regime` freezes one set of species coefficients and support limits for the supplied
site. Each annual step calls `SiteGrowthModel::bind` on the staged stand after all preceding
interventions. Diameter competition and annual mortality hazard therefore respond to the residual
density. Established seedlings join the following growth interval. A missing live species,
out-of-support predictor, future source, expired work budget or invalid intervention prevents a
completed trajectory. The caller's stand is immutable.

Site-model receipts retain the canonical coefficients once in species order, their declared source
and availability, and each interval's opening, model member, projection and packed closing. Growth
evidence is capped at ModelledUncalibrated. Input and treatment evidence can lower that ceiling.
The supplied-per-record compiler retains its original receipt encoding. Either trajectory can
supply committed cuts to the existing merchandising and dated owner-cash calculations.

`physical_cash_probe` holds actions, area, unit prices, settlement timing and the terminal mark
fixed and compares the resulting final-harvest proceeds and 5% DCF across both growth inputs.
The values are conditional on the supplied biological and financial assumptions.

## Public types and formats

### §15.4 regime types, legality checker, and FMT-REGIME-1 (partial BD-180)

`types` defines §15.4 `RegimeSpec`, `Trigger`, `Action` (`Plant` naming one `SpeciesCode` and `StockClass`
imported from `fforest-growth::state`), `SitePrepKind`, `HerbicideKind`, `ThinKind`, `ThinTarget`,
`AgeWindow`, `Cmp`, `WastePolicy`, `RegenMethod`, `RetentionKind`, `ObsSource`, `ObservedQuantity`,
`RegimeEvent`, `SuccessorTrigger`, `Sign`, `RegimeCurrency` (importing `PhysicalCurrency` from
`fforest-growth::inventory`), `LegalityReceipt` (constructor-private `evidence: EvidenceClass`),
`AdmittedRegimeCashLine` (constructor-private `INV-REG-1` admission witness), `RegimeColumnDigest`, and
`RegimeRuleId` (re-exporting S0 `fforest_core::ids::RuleId` without redefining it).
`observed_quantities()` freezes the closed four-quantity M0–M1 stand observable table (`ba_ft2_ac`, `tpa`,
`qmd_in`, `sdi_reineke`, `CruisePlot` only). `legality` exposes `SimEditionTable` over the embedded
digest-checked `editions_sim.json` (`EvidenceClass::Assumed`, Sim-world only) and `check`. `fmt_regime`
implements canonical P-8 `FMT-REGIME-1` encoding/decoding and domain-separated digests pinned against
`tests/golden/regime/fmt_regime_1.json`.

### Response-card admission (`BD-181`), `KILL-REG-LEGAL` fallback, and `GATE-REG-LEGAL-01` (`BD-182`)

`admission` exposes `LegalityFamily`, `action_treatment_kind`, `StandTreatmentContext`, `admit_regime_cards`,
`AdmittedRegimeCompilation`, `compile_admit_regime`, `ReviewedLibraryEntry`, `ReviewedLibraryManifest`,
`FamilyKillSwitch`, `KillRegLegalGuard`, and `compile_admit_with_kill_switch`. Every silvicultural treatment action
(`SitePrep` other than `None`, `Herbicide`, `Fertilize`, `Thin`, `Prune`) is admitted through
`fforest_growth::cards::applicable_card` against the stand's §26.5 `StandClassRule.class_key`
(`GrowthValidity.regimes`) and validity box at the treatment date (`B3D-WP-05b-14`), refusing `FFOREST-REF-143`
(exit 3) when uncovered or out of box. `gate_legal` evaluates 60 hand-authored specs (30 legal, 30 illegal across
six families, every `Plant` naming its FIA `SpeciesCode`, including mandatory-action-only cases) against independent
dispositions loaded by `gate_legal::fixtures` (which imports zero compiler/regime code), citing digest-verified
synthetic Sim editions (`editions_gate.json`, `rule_texts.json`, `EvidenceClass::Assumed`) and verifying the frozen
`KILL-REG-LEGAL` reviewed library under `docs/delivery/gates/GATE-REG-LEGAL-01/library/`.

### §16.4 slate enums and §15.3/§15.4 `RegimeColumn` compiler (`BD-181`)

`slate` defines §16.4 `ExecutableBaseline` (`LawfulHold(RegimeId)`, `MinimumComplianceAction(RegimeId)`),
`AnalyticalComparator` (`InfeasibleHold { regime, barred_by }`, `CustomNonExecutable { regime, reason }`),
and constructor-checked `StandRegimeSlate` (`B3D-WP-05b-12`, `ADR-REG-05`, `INV-REG-3`), keeping illegal holds
strictly out of executable baselines/candidates and verifying spec digests and rule-edition consistency.
`compile` exposes `StandBeliefRef`, `OpeningEvent` (using `fforest_landbase::coverage::OpeningKind`), `CashItem`,
`CashEvent` (`QtyValue`), `ValidityReport`, `TerminalStateDigest` (`StandSliceRef` + `StandMeta` P-8 digest per
`B3D-WP-05a-06`), `RegimeColumn`, `CompileReport`, `ObservationNoiseKey`, `shared_observation_unit_noise`
(`INV-REG-8`), `SimulatedObservation`, `RecordedObservationRead`, `YieldClaimOverride`, `AnnualGrowthRates`,
`StandCompileInput`, `CompileContext`, and `compile_regime_columns`. Each `(stand, r)` column runs through
`fforest-growth::{state, cards, harvest, projection, regen}` and `fforest-landbase::LandbaseView::stand_footprint`,
checking thinning release boxes (`ADR-GROW-11`, `OPEN-GROW-17`) and repeated-dose saturation (`B3D-WP-05a-77`)
before committing cuts, combining thinning release via `apply_thinning_response` (`B3D-WP-05a-76`), batching
same-date `Plant` actions into one `PlantingSpec` sorted by `(species, step_idx)` (`B3D-WP-05b-24`, `B3D-LEAD-21e`),
emitting reforestation `ObligationRef` hard constraints (`INV-REG-6`), omitting final-harvest columns without
refusal when `stand_footprint` is `Unknown(NoEvidence)` (`B3D-FINAL-23`), and refusing `FFOREST-REF-145`
(`UndebitedYield`, exit 3) whenever an external final-harvest yield claim disagrees with kernel-debited removals
(`INV-REG-4`).

The column retains each original thinning or final cut in `committed_harvests`, in execution
order with its step index. The immutable kernel receipt can be consumed by woodflow without
another slab debit. The P-8 column body keeps its existing schema.

A triggered final cut starts a civil-day window for the next `Regenerate`. For that declaration
and its contiguous site preparation and explicit planting steps, age advances from the actual age at
harvest. Later rotations wait for a fresh boundary with a live cohort. Growth and validity continue
to use the actual trees. A clearcut ends the old stand's treatment responses and site preparation.
A declaration supplies no stock. Only explicit `Plant` steps produce an age-one `PlantingReport`
in `planting_reports`. The planting date must meet the deadline, even across a leap year.
Natural methods refuse 700 under OPEN-REG-2. No field validation follows from a synthetic obligation.

### Shared harvest rows (§16.3)

`StandMenu` and `Selection::from_menus` accept a nonempty, variable-sized
prescription menu for each stand, including singleton mandatory actions.
The two-column `StandChoice` entry point uses the same checker and search.
Exact value followed by offered order fixes each stand's priority before
capacities are applied. Coupled search also caps the total offered columns
at 65,536. An empty menu refuses rather than inserting a hold prescription.

`rows::Selection` checks one full-horizon column from each ordered stand
pair against inclusive additive resource bands on one supplied scenario.
It accepts a feasible independent optimum, otherwise uses exact branch
and bound with suffix resource ranges and a separable upper bound. The
checker recomputes all rows and the value from the original selection.
Equal values prefer the first arm at each stand. A coupled search is
limited to 128 stands and 65,536 stand-row combinations, with separate
node and arithmetic work limits. Only a completed search may report
infeasibility. The caller supplies admissible columns and common units.
This slice provides no policy, legal or multi-draw plan certificate.

### Posterior stand openings (§14.7, §15.4)

`compile::posterior_inventory` measures all eight lists of each realization in an assimilated
stand. It uses the same density and cubic-foot product definitions as the opening stock.
The report retains the stand, world, cut, landbase, original realization ids, spec, set,
physical digest and conditional particle masses. Each world has equal weight. Per-world
means and pooled marginal means and empirical 5th, 50th and 95th percentiles cover trees
per acre, basal area in ft²/ac, total stock in ft³/ac and the six products in ft³/ac.
Percentiles use the first value with cumulative mass at least the requested fraction.
Total percentiles come from complete lists. Separate product percentiles need not add.

The opening and measurements share a cancellable meter. Each list costs one iteration
plus one per live record for reconstruction and nine more for measurement. A future cut
refuses 108, a foreign realization roster 703 and an invalid binding or Exact request 218.
The report describes the supplied ensemble, with no field calibration or authorization.
`cargo test -p fforest-market --test posterior_inventory` covers a cruise straddling a
product boundary, zero posterior mass, draw identity, timing, budget and cancellation.

### Posterior supplied regime projections (§14.7, §15.4)

`compile::project_posterior_regime` projects each original inventory list through the
supplied physical regime compiler. `PosteriorRegimeRequest` supplies the common stand
metadata, class, climate, regime and legality receipt; `CompileContext` supplies the
calendar, validity, member and rates. Every original world and all eight particles,
including zero-mass lists, retain their identity, conditional mass and complete column.
Each list is isolated before compilation so the existing first-list convenience path
cannot substitute another particle. The observation cut, original physical digest,
spec and frozen realization set stay bound to the result. A failed path withholds the
entire report.

`RegimeProduction` measures terminal stock, all committed removals, and their sum once
per complete path, in cubic feet per acre and the six-product order. Trees per acre and
basal area describe terminal stock only. Per-world means and pooled marginal bands use
the original posterior masses and equal world masses. Zero-mass paths remain visible
but contribute no probability. Total percentiles are computed from complete paths;
adding separate product percentiles is not a valid total.

This bounded API accepts one Sim stand, cubic physical currency, horizons of 1–200
years, and a common supplied diameter-growth member. It reports inventory uncertainty
under those supplied rates and site assumptions; it does not interpret draw parameter
vectors as calibrated growth laws, price the output, or authorize management. The
growth boundary must equal the observation cut. Its numerical guarantee is
`DeterministicPerIsa`, matching the supplied physical compiler; stronger requests
refuse 218, foreign rosters refuse 703, future cuts refuse 108 and non-Sim worlds
refuse 146.

Reconstruction and all path work share one meter. Before each compilation the meter
charges one stand-year per list-year and `(opening records + Plant actions + regime
steps + 1) × (horizon + 1) + 23` iterations for bounded record/action work and measured
quantities. Cancellation is polled at path boundaries and before publication. Budget
exhaustion and cancellation return no partial projection and do not mutate the
posterior. `cargo test -p fforest-market --test posterior_regime` checks all original
identities and weights, unchanged inventory, supplied growth, harvest conservation,
total versus product bands, scope and timing refusals, exact budgets and cancellation.

### §15.4 regime comparison, flip thresholds, and `CompiledRegimeArm` (`BD-184`)

`compare` defines §15.4 `RegimeComparison`, `ContrastVerdict` (`Certified { sign }` rejecting `Sign::Zero`,
`Indeterminate { margins: Vec<FlipMargin> }`), `FlipQuantity` (`AgeGross`, `MortalityK`, `ResponseBand`),
`FlipThreshold`, `AgeGrossInput`, `AgeGrossFlip`, `CopiedK1Flip`, `CompiledRegimeArmConfig`, and
`CompiledRegimeArm` (implementing `fforest_growth::inventory::contrast::ContrastArm` over `BD-181`'s shared
`StepOverride`-aware compilation loop, `B3D-WP-05a-86`). `inherit_verdict` and `build_regime_comparison` enforce
strict `INV-REG-7` certification inheritance (copying `RegimeContrast::contrast_ref()` verbatim per
`B3D-WP-05a-92`, binding K1 `ContrastFlip` bytes unchanged to `decision: Digest32` as §8.4 `FlipMargin` per
`B3D-WP-05b-17`, and optionally attaching a checked §7.4 `FMT-ROBUST-1` `DecisionRobustness` digest per
`ADR-REG-03`). `compare_regimes_via_growth` passes `&dyn ContrastEvaluator<V>` straight through to K1
`regime_contrast` without naming any concrete §20 `value` type (`B3D-WP-05a-91`, `ADR-REG-06`, enforced by
`xtask check-layers` `FFOREST-REF-524` with planted fixture `no_lev_algebra_in_regime`). `flip_age_gross`
evaluates §15.1's exact rational closed form only when continuation is fixed and cash lines are unchanged,
delegating changed cash lines to the caller's §20 repricer; `flip_mortality_k` and `flip_response_band` copy
K1 `MortalityScale` and `ResponseEdge` flips verbatim without re-bisecting; `check_full_domain_sign_enclosure`
refuses endpoint-only sign certification on the FS-14A quadratic foil `f(x) = (x - 0.5)^2 - 0.1`.

### Supplied physical compilation (partial BD-181)

PhysicalRegimeSpec, SiteBoundary, ScheduledAction, PhysicalAction, PhysicalSource and SuppliedGrowthTerms
carry the declarations. Optional SuppliedSurvival and PlantByRequirement make establishment assumptions and
plant-by constraints explicit. CompiledPhysicalRegime has private state and exposes immutable event receipts,
terminal records/context, obligations, complete canonical diagnostics and domain-separated identities.
Harvest events retain constructor-private `CommittedHarvest` receipts. The existing
`woodflow::harvest_bucking::buck_committed_harvest` can merchandise an earlier removal after the complete
trajectory finishes, using its original tree geometry and exact removed density without cutting again.
These diagnostics are not an admitted FMT-REGIME-1 RegimeColumn or legal-authority receipt.

## Invariants and guards

### §15.4–§15.6 legality and trigger guards (`INV-REG-1`, `INV-REG-2`, `INV-REG-3`)

`RegimeSpec::compute_id` hashes P-8 canonical `RegimeSpec` strictly excluding `id` under domain `"RegimeId"`.
`LegalityReceipt` and `AdmittedRegimeCashLine` keep private fields so external callers cannot forge an
admitted receipt or cash line without passing `legality::check` (`INV-REG-1`). `Trigger::Observed` admits
only the four closed M0–M1 quantities via `CruisePlot` with positive `max_vintage_d` and matching `QtyValue`
unit (`INV-REG-2`). `SimEditionTable::load_builtin` verifies the pinned BLAKE3 digest of `editions_sim.json`
and rejects any non-`Assumed` row; synthetic editions are refused outside `WorldKind::Sim`. Every
`FinalHarvest` must declare a `WastePolicy`, and lawful hold/defer (or mandatory action where hold is
illegal) is required (`INV-REG-3`). Legality refusals follow fixed deterministic precedence
`146 < 142 < 218 < 140 < 141 < 144` independent of check evaluation order.

### Supplied physical compilation guards

Every growth step uses the current residual records. Thinning and final harvest debit that live state.
Same-boundary planting actions enter one next-boundary establishment batch; species and stock cohorts remain
separate, survivors start at age one, and establishment survival is applied once. Retained trees grow during
that first year. Zero-density old identities remain in the terminal roster. A subsequent compilation can use
the terminal state without replaying establishment.

For supplied five-year terms, the compiler measures gross stem growth on the post-harvest
records and mortality at projected size in each opening product. Surviving trees that cross
a diameter threshold transfer their projected volume to the stored closing product. When
routes split or merge, a common binary increment keeps the two transfer totals exactly equal.
Age-one establishment enters accretion at that boundary, including the last boundary.
Signed storage adjustments record the effect of packing projected survivors into the slab.
The 701 guard checks the measured flows against independently read stocks before any adjustment.

Thinning admission uses the same diameter order before and after removal. All trees of a given
diameter see only strictly larger live trees. If summation order could change the floored
release cell, the original record-order calculation decides admission.

Civil year boundaries and increasing instants are explicitly mapped by the caller, not timezone-inferred.
Actions retain unique event/step identities and explicit chronological order; harvest precedes same-boundary
planting. Sources must be available at the knowledge time. A declared plant-by constraint cannot be replaced
with a monetary cost or a zero-dose planting. Overdue requirements fail; future obligations remain pending.

The compiler owns a private stand copy, so success or any late failure leaves the opening slab unchanged.
One KernelCtl meter covers the invocation, plus bounded action/record/receipt sizes and cumulative record work.
Cancellation and resource stops publish no partial compiled trajectory. Evidence meets every source with a
Derived ceiling and retains the limits of supplied growth and survival inputs.

## Refusals

`legality::check`, `fmt_regime`, `compare`, and `search` emit catalogue-backed S0 refusals:
- `FFOREST-REF-139` (`GrammarTooLarge`, exit 2): `RegimeGrammar` expands to more than `4,096` specifications
  (`ADR-REG-07`, `BD-183`/`BD-186`).
- `FFOREST-REF-140` (`IllegalActionSequence`, exit 3): non-monotone sequence, infeasible age window,
  thin/harvest before establishment, zero planting dose, invalid retention share, or unlawful `Defer`.
- `FFOREST-REF-141` (`RegenerationOmitted`, exit 3): missing or overdue `Regenerate` after `FinalHarvest`.
- `FFOREST-REF-142` (`TriggerUnobservable`, exit 3): unknown `QuantityId`, unsupported `ObsSource`, zero
  `max_vintage_d`, or sealed-truth trigger.
- `FFOREST-REF-143` (`NoResponseCard`, exit 3): no admitted `ResponseCard` covers the treatment kind for the
  stand's §26.5 `class_key` (`GrowthValidity.regimes`) and validity box at the treatment date (`BD-181`,
  `B3D-WP-05b-14`).
- `FFOREST-REF-144` (`MissingHoldColumn`, exit 3): missing lawful hold/defer (or mandatory action where hold
  is illegal) or omitted `WastePolicy` on `FinalHarvest`.
- `FFOREST-REF-145` (`UndebitedYield`, exit 3): external final-harvest yield claim disagrees with kernel-debited
  tree-list removals or claims positive yield without a debited harvest (`INV-REG-4`, `BD-181`).
- `FFOREST-REF-146` (`RuleEditionUnknown`, exit 3): unknown rule edition, synthetic edition outside
  `WorldKind::Sim`, or spec outside `docs/delivery/gates/GATE-REG-LEGAL-01/library/manifest.json` when its
  family is killed by `KILL-REG-LEGAL`.
- `FFOREST-REF-147` (`CarryUnstated`, exit 2): `regime compare` or LEV request omits explicit
  `--carry included|excluded` (`ADR-REG-06`, `BD-185`).
- `FFOREST-REF-218` (`DigestMismatch`, exit 8 / malformed wire or wrong `Observed.at` unit / tampered
  `spec.id` / tampered `editions_sim.json`).

Typed PhysicalCompileError retains the underlying growth, harvest, planting, calendar, resource and source
failure. Unsupported Exact/BitwisePortable execution requirements are rejected for this floating kernel.

## No claims

No calibrated growth, treatment authority, real-world/jurisdiction rule editions, registered-host `FMT-GATEREC-1`
export (`docs/delivery/gates/GATE-REG-{LEGAL,KA,SEARCH}-01/<digest>.json`), `BD-735` frozen `KA-ADV-INTERIOR`
case cross-check, full `FMT-ENVELOPE-1` merchandising/bucking integration (`BD-200`), automatic owner cash pricing
(LEV remains strictly in K4 `fforest-market::value` per `ADR-REG-06`), solver certificate, async CLI job runner
(`search01_runs_as_async_job`, `e2e/regime_search.sh`, `e2e/regime_ka.sh`), or registered CLI verb (`BD-186`,
`e2e/regime_verbs.sh`) is supplied here. `BD-180`, `BD-181`, `BD-182`, `BD-183`, `BD-184`, `BD-185`, and `BD-186`
remain open; no beads are closed by these partial slices.

## Stack, lifts and analogues

Uses fforest-core, fforest-claim, fforest-landbase, and fforest-growth; no franken-stack crate directly,
and no lift or analogue row.

## Verbs and gates

`cargo test -p fforest-market --lib regime::` covers all 16 `BD-180` legality/codec tests, all 23 `BD-181`
`RegimeColumn` / `slate` unit, metamorphic & regression tests (`no_card_refused`, `undebited_yield_refused`,
`lawful_outside_option_or_mandatory_action_present`, `illegal_hold_barred_from_executable_slate`,
`columns_regenerate_bitwise`, `obligations_emitted_as_constraints`, `observation_noise_shared_across_policies`,
`latest_observation_within_vintage_or_defer`, `thin_release_residual_over_reference_no_double_count`,
`assumed_card_sim_only`, `no_card_covers_class_key_refused`, `two_species_plant_stages_two_records`,
`whole_stand_opening_footprint_from_landbase`, `opening_without_footprint`,
`terminal_state_is_slice_plus_standmeta_digest`, `slate_enums_match_16_4`,
`metamorphic_removing_treatment_changes_only_fired_stand`, `empty_release_support_refuses_thin_143_open_grow_17`,
`slate_rejects_tampered_spec_and_cross_edition_candidate`, `slate_admit_candidate_rejects_existing_comparator`,
`thin_path_decays_across_years_and_saturated_repeat_thin_neutral`,
`retain_action_sets_final_harvest_retention_permille`,
`observed_thin_respects_age_window_and_negative_yield_claim_refused`), all 14 `BD-184` `regime::compare`
unit/property tests (`comparison_inherits_certification`, `indeterminate_carries_margins`,
`flip_age_gross_ka1a_2274_18`, `flip_age_gross_ka1b_2279_34`, `flip_age_gross_reprices_when_cash_lines_change`,
`flip_mortality_k_copies_k1`, `flip_mortality_k_never_rebisected`, `flip_response_band_copies_k1`,
`fs14a_foil_refused_sign_certification`, `flip_margin_copies_k1_exactqty_unchanged`,
`compiled_regime_arm_matches_compile`, `comparison_contrast_is_regime_contrast_ref`,
`evaluated_currency_passes_evaluator_through`, `indeterminate_verdict_never_upgraded_property`),
and all 16 `BD-182` `GATE-REG-LEGAL-01` unit/property/regression tests (`legal01_sixty_specs_thirty_thirty`,
`legal01_each_family_present`, `legal01_legal_accepted`, `legal01_illegal_family_code_exit3`,
`legal01_mandatory_action_only_cases`, `legal01_misdisposition_logs_kill_per_family`,
`legal01_dispositions_independent_of_compiler`, `legal01_specs_cite_synthetic_editions`,
`legal01_missing_card_class_key_coverage`, `legal01_plant_steps_name_species`,
`legal01_killed_family_runs_only_manifest_specs`, `legal01_bound_kat`, `legal01_order_invariance_property`,
`legal01_killed_family_blocks_cross_family_manifest_spec`,
`legal01_missing_age_not_fabricated_on_observed_trigger`, `legal01_kill_assessment_order_invariant_multi_spec`).
`cargo test -p fforest-market --release --lib -- --ignored gate_reg_legal_01`
executes the full 60-spec `GATE-REG-LEGAL-01` test and emits canonical `GATE_MEASURE_JSON` / `GATE_RESULTS_JSON`;
`e2e/regime_legal.sh` runs `register_legal01_run_slot`, all 60 specs via `examples/regime_legal_probe.rs`, and the
`KILL-REG-LEGAL` library check. `cargo test -p fforest-market --test gate_reg_ka_01` covers 16 `BD-185` `GATE-REG-KA-01` exact-rational checks
and `-- --ignored gate_reg_ka_01` runs the full deterministic gate target; `cargo test -p fforest-market --test
gate_reg_search_01` covers 11 `BD-183` `GATE-REG-SEARCH-01` checks (including the 200×256 null simulation under
`GATE-REG-SEARCH-01/20261128`, `-$100/ac` holdout plant, and `98,816` spec-draw count) and `-- --ignored
gate_reg_search_01` runs the gate target. `cargo test -p fforest-market --test physical_regime`
covers continuous thin/grow/cut/plant/grow accounting, fresh residual callbacks, mixed-stock establishment,
repeated cuts, downstream merchandising without another debit, late failure, source timing, obligations,
resource stops and cancellation. `cargo run -p fforest-market --example physical_rotation` is a synthetic example.
`e2e/regime_verbs.sh`, `e2e/regime_ka.sh`, and `e2e/regime_search.sh` remain deferred to `BD-186`.

## Split or retirement

At M2 `slate` and `rows` become `fforest-schedule` (K3); physical regime compilation stays with its owning boundary.
