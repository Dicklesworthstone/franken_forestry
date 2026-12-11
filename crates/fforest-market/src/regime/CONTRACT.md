# fforest-market::regime contract

Status: §15.4–§15.8 regime types, closed `ObservedQuantity` table, digest-checked synthetic Sim rule editions (`editions_sim.json`), legality checker (`FFOREST-REF-140/141/142/144/146`), response-card class-key/box admission (`FFOREST-REF-143`, partial BD-181), `KILL-REG-LEGAL` frozen reviewed-library fallback, `GATE-REG-LEGAL-01` 60 hand-authored legality dispositions (`BD-182`), and `FMT-REGIME-1` P-8 codec exist alongside supplied physical compilation (partial BD-181). Formal §0.4 completion and registered-host `FMT-GATEREC-1` gate export remain open.
Determinism: `types`, `legality`, `admission`, `gate_legal`, and `fmt_regime` are exact deterministic P-8/BLAKE3/SHA-256 (with `L-02` `det::pow` for the 95% bound); `physical` is deterministic supplied floating growth on one ISA with no exact or portable floating guarantee.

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

Civil year boundaries and increasing instants are explicitly mapped by the caller, not timezone-inferred.
Actions retain unique event/step identities and explicit chronological order; harvest precedes same-boundary
planting. Sources must be available at the knowledge time. A declared plant-by constraint cannot be replaced
with a monetary cost or a zero-dose planting. Overdue requirements fail; future obligations remain pending.

The compiler owns a private stand copy, so success or any late failure leaves the opening slab unchanged.
One KernelCtl meter covers the invocation, plus bounded action/record/receipt sizes and cumulative record work.
Cancellation and resource stops publish no partial compiled trajectory. Evidence meets every source with a
Derived ceiling and retains the limits of supplied growth and survival inputs.

## Refusals

`legality::check` and `fmt_regime` emit catalogue-backed S0 refusals:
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
- `FFOREST-REF-146` (`RuleEditionUnknown`, exit 3): unknown rule edition, synthetic edition outside
  `WorldKind::Sim`, or spec outside `docs/delivery/gates/GATE-REG-LEGAL-01/library/manifest.json` when its
  family is killed by `KILL-REG-LEGAL`.
- `FFOREST-REF-218` (`DigestMismatch`, exit 8 / malformed wire or wrong `Observed.at` unit / tampered
  `spec.id` / tampered `editions_sim.json`).

Typed PhysicalCompileError retains the underlying growth, harvest, planting, calendar, resource and source
failure. Unsupported Exact/BitwisePortable execution requirements are rejected for this floating kernel.

## No claims

No calibrated growth, treatment authority, real-world/jurisdiction rule editions, registered-host `FMT-GATEREC-1`
export (`docs/delivery/gates/GATE-REG-LEGAL-01/<digest>.json`), full `RegimeColumn` product-envelope compilation
(`BD-181`), executable slate (`BD-183`), automatic merchandising, owner cash, solver certificate, or registered CLI
verb (`BD-186`, `e2e/regime_verbs.sh`) is supplied here. `BD-180`, `BD-181`, and `BD-182` remain open; no beads are
closed by these partial slices.

## Stack, lifts and analogues

Uses fforest-core, fforest-claim and fforest-growth; no franken-stack crate directly,
and no lift or analogue row.

## Verbs and gates

`cargo test -p fforest-market --lib regime::` covers all 16 `BD-180` legality/codec tests and all 13 `BD-182`
`GATE-REG-LEGAL-01` unit/property tests (`legal01_sixty_specs_thirty_thirty`, `legal01_each_family_present`,
`legal01_legal_accepted`, `legal01_illegal_family_code_exit3`, `legal01_mandatory_action_only_cases`,
`legal01_misdisposition_logs_kill_per_family`, `legal01_dispositions_independent_of_compiler`,
`legal01_specs_cite_synthetic_editions`, `legal01_missing_card_class_key_coverage`,
`legal01_plant_steps_name_species`, `legal01_killed_family_runs_only_manifest_specs`, `legal01_bound_kat`, and
`legal01_order_invariance_property`). `cargo test -p fforest-market --release --lib -- --ignored gate_reg_legal_01`
executes the full 60-spec `GATE-REG-LEGAL-01` test and emits canonical `GATE_MEASURE_JSON` / `GATE_RESULTS_JSON`;
`e2e/regime_legal.sh` runs `register_legal01_run_slot`, all 60 specs via `examples/regime_legal_probe.rs`, and the
`KILL-REG-LEGAL` library check. `cargo test -p fforest-market --test physical_regime`
covers continuous thin/grow/cut/plant/grow accounting, fresh residual callbacks, mixed-stock establishment,
repeated cuts, downstream merchandising without another debit, late failure, source timing, obligations,
resource stops and cancellation. `cargo run -p fforest-market --example physical_rotation` is a synthetic example.
`e2e/regime_verbs.sh` remains deferred to `BD-186`.

## Split or retirement

At M2 `slate` and `rows` become `fforest-schedule` (K3); physical regime compilation stays with its owning boundary.
