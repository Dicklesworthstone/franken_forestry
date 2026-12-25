# fforest-growth::inventory contract

Status: partial implementation (§0.4), BD-164 exact admitted-input roll-forward and the
supplied-score posterior/prediction slice of BD-846.
The transition contract below uses inventory-transition-v1 local audit records,
exact fractions and canonical order; the separate posterior module is described below.

## Purpose, layer, closure and unlock

Boundary module of fforest-growth (§31.6) owning inventory and belief state. Layer: K1 forest/hazard,
inside fforest-growth (§31.5). Closure: main. Unlocked at M0. The transition kernel uses
fforest-core; the posterior module additionally uses the K0 fforest-claim evidence meet.
Neither reads or writes a ledger or authenticates evidence.

## Ownership and exclusions

Implements ADR-GROW-08 at stand × five-year age class × ProductClass granularity. A complete
opening roster, explicit interval, admitted growth/mortality, signed remeasurement, realized
harvest history and paired reclassification reconcile against independently supplied closing
stocks. BeliefSpec, EvidenceCut, realization draws, full observation-model assimilation
and regime contrasts are pending.

### Supplied posterior module

`inventory::posterior` separately combines supplied growth/mortality/ingrowth likelihoods
over a common condition roster, with held-out lineage refusal and cutting exclusions.
Its immutable posterior predicts county-supported net merchantable ft³/ac/year through
analytic normal-mixture quantiles, retaining model/source/target/interval bindings and
bounded logical work. It does not alter physical inventory stocks or synthesize a growth
term, and its numerical execution uses the pinned deterministic math lift rather than
the transition kernel's exact fractions. Evidence is capped at ModelledUncalibrated and
weakened by every value and selection source. The complete inputs, refusal behavior,
resource limits and tested numerical scope are in the [growth contract](../../CONTRACT.md).

This supplied-score update does not implement FIA likelihood evaluation, biological
fitting, variance calibration, the complete FMT-BELIEF-1 family schema or the authoritative
observation-model assimilation pipeline. No empirical coverage or preferred-family claim
follows from its model-probability interval.

## Public types and formats

InventoryState::new admits a complete explicit roster under one InventoryContext containing the
complete WorldKind, LandbaseId and GrowthCalendar. InventoryPeriod has checked half-open
ForestTime endpoints; it never infers an instant from a calendar-year count.

advance_inventory borrows state and batch, returning InventoryTransition only after every cell
passes. Results include RollForward and DrainReport rows, live harvest, next state, input identity,
opening identity and transition identity. Every report preserves period and age/product cell.

Local P-8 audit exports use FFOREST-GROWTH-INVENTORY-STATE-1, FFOREST-GROWTH-INVENTORY-INPUT-1 and
FFOREST-GROWTH-INVENTORY-TRANSITION-1 BLAKE3 derive-key contexts. Complete UnitRow, MeasurandId,
exact fraction, context and history are digest-bound. There is no authority-conferring decoder
or claim of complete FMT-BELIEF-1 implementation.

### Belief persistence and shared world draws (partial BD-159 / BD-160)

`inventory::belief` provides `EvidenceCut` (implementing K0 `fforest_landbase::BindsLandbase`),
`BeliefScope`, `BeliefSpec` (enforcing `MAX_SOBOL_DIM = 10` via `FFOREST-REF-715` and the
`B3D-WP-05a-15` `(scope, w_world, r_stand)` matrix via `FFOREST-REF-718`), immutable frozen
`RealizationSet` (retaining the S0 `RealizationSetId` newtype and original `r` indices under
`prefix`), `Evidence` (reusing `fforest_landbase::Vintage` and enforcing short tons + `Green`
basis on `ScaleTicket.green_tons`), append-only pure `EvidenceLog` (`push` and `supersede` only),
`ModelCandidateId`, `Score`, `PairedBound`, `NullCellCounts`, `SkillTest`, `FamilyUpdate`, `RollForwardRecord`
(additive exact-quantity DTO beside `RollForward`), and strict P-8 canonical JSON v1
`fmt_belief::{encode, decode}`.

- `CELL-EVID` ledger record kind (never reused; `B3D-WP-05a-04`, `B3D-WP-02b-14`):
  - `Custom(501)`: `GrowthEvidence` — canonical `FMT-BELIEF-1` `Evidence` event body (no author requirement).
    Ledger policy flag for this entry: `author_required = false`.

`inventory::draws` partitions a `GrowthFamily`'s active axes into priority-ordered L-06 Sobol/Owen
axes (`<= MAX_SOBOL_DIM = 10`; M2 upstream extension tracked in §34.4 row UA-FSIM-13) and
canonical-order keyed `Philox4x32-10` axes (`FFOREST-PHILOX-1`), realizes frozen shared world
draws, draws equicorrelated stand log-residuals (`range_m = 0 m` in `MeasUnit(5)` else
`FFOREST-REF-218`) and keyed site-index draws, computes area-weighted `ownership_total`, refuses
cross-set `join_on_r` with `FFOREST-REF-703`, evaluates `ConvergenceAxis { W, Rs }`, and provides
the closed-form FS-09 common-mode share calculation via `lift::det::sqrt`.

### §14.7 VOI wire data types (`inventory::voi`, BD-220 / B3D-WP-06b-19)

`inventory::voi` declares the §14.7 value-of-information wire data types (`VoiEstimate`
with all 13 fields in verbatim plan order, `VoiVerdict` with 4 variants, and `VoiWhy` with
3 variants) and strict P-8 `Canonical` codecs as data only for `BD-221` to populate and
`fforest-market::value::cards` (`DecisionCard`) to reference.

### Observation operators, `FMT-MEAS-1`, Landbase site wiring, and assimilation (partial BD-161)

- `inventory::measurements` parses `registries/measurements.toml` (`FMT-MEAS-1`) via the S0 §30.6
  subset parser (`fforest_core::registry::parse`, refusing subset violations with `FFOREST-REF-527`
  and schema/order/duplicate/reference/scale errors with `FFOREST-REF-218`), resolves digest-pinned
  `ObsLawSpec` references (`derive_key("FMT-MEAS-1")`), enforces exact §27.4 `ObservationStress`
  spellings via a local K1 `ObservationStressKind` enum (no `K1 -> K4` back-edge onto
  `fforest-gym`), computes operative `law_changed`, refuses rows missing owner-filed error-scale
  parameters with `FFOREST-REF-714` (exit 3), and encodes/decodes canonical P-8 `CruiseTally`
  (preserving unvisited `None` points separately from visited empty `Some([])` points, with exact
  base-10 numerical `(species, dbh_in, ht_ft)` sorting) and `StemFile` payloads.
- `inventory::site` wires `LandbaseView::stand_site` and `LandbaseView::fvs_sn_eco_unit`
  (dropping `EvidenceClass`, never zero-filling `Known::Unknown`), filters `AxisMember` slices via
  `inputs_known` (refusing `FFOREST-REF-700` when none remain), verifies and decodes P-8
  `TreeMapStandPrior` payloads, delegates G-DATA-OBS guards (`FFOREST-REF-255`/`256`, `Transferred`
  only, plus `refuse_absence_coerced_to_zero` `FFOREST-REF-254`), and draws area-weighted TreeMap
  components via exact `u128` cross-multiplication. Assimilation checks the
  observation design, imputation method, field and decoded stand identity.
  It resolves every positive-area list and checks densities before drawing
  any component (218 on missing lists or negative TPA). A coverage hole
  stays unknown in the sampler and refuses 254 at the inventory boundary.
  An explicit zero-density row on covered ground remains distinguishable.
- `inventory::obs` defines `ObservationOperator` with strictly five implementations crate-wide
  (`CruiseOperator`, `ScaleTicketOperator`, `HarvesterStemsOperator`, `TreeMapOperator`,
  `TreatmentOperator`; `INV-GROW-7`, `ADR-GROW-05`), handling all seven §27.4 stress modes through
  resolved law struct fields with zero duplicate sampler paths, plus Gamma–Poisson negative-binomial
  helpers, wet-to-dry moisture conversion, 64-ratio `admit_stand_level_card` (`FFOREST-REF-710`),
  atomic `apply_observed_treatment` (`FFOREST-REF-143`/`109`/`710`, appending `None` as the fourth
  element per `B3D-LEAD-21e`), and `effective_planting_density_tpa`.
- `inventory::assimilate` implements `BitwisePortable` `regenerate_r1_from_tally`,
  `reweight_resample_r8` (log-sum-exp normalization, systematic resampling at `(u + i) / 8`, and
  keyed multiplicative lognormal jitter when `ess_before < 4.0`), and `assimilate` returning
  `Assimilated` ordered by canonical raw UTF-8 `StandId` bytes. The supplied prior events
  must reproduce the cut root, and the new cut time must lie between the prior cut and kernel time.
- `assimilate_r8` retains a single stand's particle lists, normalized weights and ancestry
  across sequential cruises, scale tickets and harvester files. Pass the previous posterior
  and its cut with the original frozen spec and realization set. First observation uses the
  supplied equal-mass particles, later observations multiply their likelihoods by retained
  mass, preserving zero support. Resampling restores equal weights and uses the preceding
  event root to separate successive draws. Replacing particles, changing roster, changing
  stand, or repeating an already applied observation refuses 218. Projection digests still
  identify only physical slabs. The in-memory posterior is a derived cache, never evidence.
- `R8Posterior::opening_slab` checks the complete original realization roster and rebuilds
  the physical lists under their actual realization and particle keys. It verifies the
  projection digest before returning, charging the caller's meter once per list and once
  per record. Callers retain `world()`, the evidence cut and each list's posterior mass
  separately. A different roster refuses 703 and a malformed binding refuses 218.

### Certified paired regime contrast (partial BD-163, ADR-GROW-04)

`inventory::contrast` provides `PhysicalCurrency`, opaque `ContrastEvaluator<V>` (`ADR-GROW-13`;
zero `fforest-market` or `fforest-carbon` dependency, `INV-GROW-16`), `ContrastCurrency`,
`ConversionContext` / `scalar_production` (delegating `GreenTons` and `BiomassCarbonStock` to
registered `fforest_core::units::apply_card` conversion cards with zero embedded factors),
`FluxDecomposition` and exact `WideFrac` largest-remainder `quantize_flux_shares` (denominator
`10_000`, `>= 500/10_000` mechanism-axis admission, ties by canonical `FluxAxis::ALL` discriminant
order), `FlipAxis`, `ContrastFlip` (populated via `inventory::contrast_flip` on Indeterminate
contrasts, empty when certified), `GrowthDetectorKind` and
`GrowthDetectorFinding` (always emitting all six §27.11 detectors, only `FormLineageMonoculture`
blocking), `RegimeContrast` with canonical P-8 `FMT-BELIEF-1/contrast-by-r` and
`FMT-BELIEF-1/contrast` (`RegimeContrastRef`) digests, exact HalfEven scale-6 `out_of_box_value`
quantization at site `growth.contrast.oob` (`RoundingRecord`), `form_lineage_variant_tag`,
`compute_data_overlap` (G-LINEAGE; `UsfsCalibration`/`None` → `Known::Unknown(Unrecorded)`, never
`0`), exact `WideFrac` `hits_validity_outer_tenth`, explicit-boundary `interior_events`, keyed
`resample_paired_draws`, deduplicated `rule4_grid` / `rule4_enclosure` (`K = 1 -> 5`, `2 -> 13`,
`8 -> 289`), `ContrastArm`, `ArmRun`, `ContrastRequest`, and `regime_contrast` (reusing
`families::paired_validity` and `draws::evaluate_boundary_convergence`).

For a single-species Sim stand, `inventory::production::convert_stand_production` takes
solid ft³/ac witnesses and uses the cube of the registered foot-to-metre ratio once.
The input method is `fforest-stem-volume-v1`. Cards must match the product, species,
calendar region and available validity axes. The scalar and row calculations share one
reduction and require matching output methods and units. Green mass uses short tons
and biomass carbon uses metric tonnes of elemental carbon. Each nonzero removal is
converted at its own boundary. The terminal stock enters production once. This point
calculation supplies no dispersion estimate or claim of calibrated carbon storage.

### Flip-margin bisection (partial BD-885, §14.4)

`inventory::contrast_flip` implements `flip_grid`, `flip_default`, `flip_override_for`,
`flip_grid_source`, `quantize_flip_margin`, `exact_flip_ceiling`, `bisect_flip_axis`,
`contrast_flips_with_records`, and `contrast_flips` (returning `Result<_, Refusal>` to match
`regime_contrast` rather than prose `StepRefusal`). For each `FlipAxis` in `FlipAxis::ALL` order
(`MortalityScale`, `ResponseEdge`, `AccretionShift`), it re-steps both `ContrastArm` arms over the
baseline valid draws with one `StepOverride` hook moved, scans the pinned 9-point grid (memoizing
evaluated ratios, including the shared neutral default across axes, for `<= 146` paired evaluations
total), selects the adjacent sign-change bracket nearest `x0` (ties keeping the first grid pair),
refines with 40 exact `Ratio` halvings (using `i128` GCD reduction), quantizes `end - x0` (or
nearer `edge - x0`, ties keeping the lower endpoint) via exact integer `RoundingRule::TowardZero`
at scale `14` at site `growth.contrast.flip` (`MeasUnit(21)`, Dimensionless `"1"`), and emits exact
scale-14 `FlipBound::Bounded` ceilings linked to the pinned `planning/snapshots/plan_final.md`
§14.4 `DocRef::ReferenceOnly` (`sha256:80d74cffead2d72132e3b0232f2f38863161f804b4b7ab445be6df5218b76523`).
`families::StepOverride::scoped_to_axis` scopes overrides passed by `step_selection` strictly to
each axis's owned hook (`B3D-WP-05a-27`, `B3D-WP-05a-37`).

### Cruise, scale, and conversion reconciliation (partial BD-176, §14.7)

`inventory::reconcile` implements pure K1 `BitwisePortable` reconciliation over the §14.4 per-lot
log-ratio bias model (`ChainLink::{Cruise, Scale}` rejecting `"mill"` with `FFOREST-REF-110` per
`B3D-WP-05b-09`, `LotStands` caller-supplied stand lists rejecting mixed-lot tickets filed in stand
`EvidenceLog`s per `B3D-WP-05a-69` with zero WP-06 imports, `BiasScope`, `BiasEquation`,
`ConversionPolicy` defaulting to `RefusalOnlyDefault` under `OPEN-GROW-15` so scale tickets stay
descriptive and leave `β_conv` mean and variance bit-identical, exact rational `WideFrac` rank
checking via `exact_rank` / `row_increases_rank`, `nonidentifiable` resolving separating
`FMT-MEAS-1` rows and emitting `FFOREST-REF-704`, information-form `staged_update` matching joint
`reconcile` at full rank to `< 1e-9` relative, and canonical P-8 `FMT-BELIEF-1/reconcile`
`JointBias` digests).

### Proper scoring and held-out skill testing (partial BD-172, §14.4)

- `inventory::score` provides pure K1 closed-form `crps_normal`, `crps_normal_mixture`, `mae`,
  `mae_normal_mixture`, and `normal_mixture_quantile` over typed `ScalarValue` / `NonNegativeScale`
  / `NonNegativeWeight` / `NormalLaw` / `NormalMixture` using only pinned `lift::det` math (zero K4
  `fforest-verify` import, `FFOREST-REF-524`), verified against a byte-copied App. D.7 parity
  fixture (`tests/fixtures/skill/crps_kat.json`).
- `inventory::skill` provides `inflate_member` (residual SD `σ̂_m` and 80% central-coverage `k_m`
  blocking all `FiaHoldoutManifest` plot lineages), `null_predict` / `NullModel` (age class
  `⌊stdage_y / 5⌋` × `siteclcd` × `stdorgcd` with `exact` → `pooled_origin` → `age_only` fallback,
  fail-closed `Unknown` `stdage_y` exclusion leaving the panel for both bounds per `B3D-LEAD-12`
  and `B3D-LEAD-13b`, and 80% `k_null` bisection), `select_single` (`B3D-WP-05b-05`), `pilot_sigma`
  and pure `format_open_grow_12_adr` (`meas_year <= 2014`, `OPEN-GROW-12`), four-input
  `reform_candidate_id` (`FormSpecHash`, `FitReceipt`, inflation digest, `FMT-FIAPAIR-1/lineage-set`
  digest; refusing `FFOREST-REF-717` on holdout-lineage overlap), diagnostic-only `diagnostics`
  (`ess_over_n` and `log_bf`, never read by `preferred`), `skill_test` / `skill_test_detailed`
  (equal-county-weight paired reductions with Student-t `C − 1` df, 4-test IUT max-p, step-down
  Holm at `α`), and `require_preferred_family` (`FFOREST-REF-712`).

### Simulation-based calibration (`GATE-GROW-SBC-01`, partial BD-162, §14.8)

- `inventory::sbc` implements pure K1 `BitwisePortable` simulation-based calibration over `BD-161`'s
  single `CruiseOperator` and `apply_observed_treatment` (zero shadow simulator, `INV-GROW-7`),
  using `SeedRoot` domain `GATE-GROW-SBC-01/v1` (with `/<fixture>` per mismatch mode), frozen P-8
  planted-loblolly fixtures inside the M-FVS-SN box (`age U[5,25]`, `TPA U[300,700]`, `SI U[55,85]`),
  single-stand `BeliefSpec` (`w_world = 64`, `r_stand = 8`), `R_s = 8` `reweight_resample_r8`,
  keyed systematic resampling (`/sbc-resample`, 64 draws), randomized tie-breaking ranks (`/sbc-tie`,
  65 values in 13 bins of 5), exact `lift::det::exp` `χ²₁₂` survival (`32.9095` at `α = 1/1000`),
  all 10 named quantities plus `TreatedMinusControlEffect`, all 7 §27.4 `ObservationStressKind`
  deliberate-mismatch fixtures (including paired zero-effect `TreatmentDependent` with `BD-171`
  `zero_effect_response_card` filing a `MiscalibrationFinding` with `supported_treatment_benefit_claim = false`),
  and fail-closed `FFOREST-REF-714` / `FFOREST-REF-218` / `FFOREST-REF-620` guards.
- `GATE-GROW-SBC-01` M0 slot `fixture-v1` is frozen in `registries/gates.toml`; live recording
  waits on owner-filed error scales in `registries/measurements.toml` (`B3D-WP-05a-61`) and an
  owner-registered build host in `registries/hosts.toml`.

### Biological-capital roll-forward and `GATE-GROW-ROLL-01` (partial BD-164, partial BD-165, §14.3, §14.8)

- `inventory::rollforward` implements `ADR-GROW-08` (`RollForward` aliasing `FMT-BELIEF-1`
  `RollForwardRecord`, K1 `HarvestBooking`, `CellWitness`, `RemeasureInput`, `BookedFlow`,
  `DrainRow`, `DrainTable`, `PerAcreView`, `LandbaseAreaAmendment`, `CrossDrawRollForwardSummary`):
  exact `WideFrac` pre-commit `INV-GROW-2` `conservation_check` refusing `FFOREST-REF-701` (exit 8)
  on non-finite/negative terms, non-zero residual under all-zero flows (`B3D-WP-05a-84`), or
  relative residual `> 10^-6`; S0 `UnitRegistry::exact_from_f64` quantization at `growth.rollforward`
  (`HalfEven`, scale 6, returning `RoundingRecord` with `F64Bits`, refusing `FFOREST-REF-121` on
  missing rounding and `FFOREST-REF-218` on non-finite inputs); largest-remainder closure strictly
  over model flows (`growth`, background `mortality`) with booked `harvest`/`remeasure`/`damage`
  untouched and never silently deduplicated; two-row age-class transition moves (`B3D-WP-05a-11`,
  `-85`); exact `verify_commit` refusing `FFOREST-REF-711` (exit 3, never beside `101`); and
  `drain_by_age_product` (`E212`, `compile_fail`-guarded against any single cross-row ratio).
- `inventory::rollforward::gate` implements `GATE-GROW-ROLL-01` (`SeedRoot` domain
  `GATE-GROW-ROLL-01/v1`, 10^4 deterministic worlds, frozen P-8 fixtures `P1`–`P3` returning `711`
  with untouched model flows, and control `C1` returning `701` before `verify_commit`). `M1`
  `fixture-v1` is frozen in `registries/gates.toml`; live `xtask gate record` export waits on an
  owner-registered build host in `registries/hosts.toml`.

### §14.1 FIA-pair population likelihood operator (partial BD-846)

- `inventory::fia_pair` implements the pure K1 FIA-pair population likelihood operator over
  `FiaPairCorpus`: `EcoCrosswalk::fvs_sn` resolution into `SiteDraw.fvs_sn_eco_unit` (`m-fvs-sn`
  never calls lookup directly and refuses `FFOREST-REF-700` on `Unknown`, while `m-fia` scores
  ECOMAP07 directly), common-support `DropCounts` by `(MemberId, DropReason)`, removal/cutting
  (`trtcd == 10` or `FiaTreeStatus::Removed`) exclusion, `LatentEndpointEiv` growth scoring keeping
  nonpositive increments (`D1 <= D0`), cloglog mortality and Poisson ingrowth log-likelihoods,
  shift-invariant log-sum-exp `family_weights`, 200-step analytic Gaussian-mixture bisection
  `mixture_interval`, `check_holdout_lineage` (`FFOREST-REF-717` exit 3) gating, and canonical
  P-8 `FiaPairCalibrationRecord` (`FMT-BELIEF-1/fia-pair-cal`). Synthetic fixtures only; live FIA
  state snapshot ingestion and calibration gate records remain open.

## Invariants and guards

Exact identity: opening + growth + remeasurement + reclass_in
= closing + mortality + harvest + reclass_out. Only remeasurement may be signed.
Unit definition, basis and measurement method agree within each cell; there is no implicit
conversion. Extensive Mass, Volume and Carbon with a positive SI definition enter; log-scale, nominal
and intensive quantities do not. Binary64-origin inputs, even integers, require caller-owned
explicit logged quantization before entering this exact-input slice.

There is one change per opening cell. All cells validate before any result returns; a failed
transition preserves opening state/digest. Periods continue the exact opening boundary and
preserve world, Landbase and calendar. The caller owns site-zone mapping and evidence availability.

Harvest supersedes names a booking ID, while source IDs may be shared by separate allocations.
Missing predecessors, cycles, forks and repeated IDs refuse. Distinct IDs sum independently.
Resolve the full history before filtering live leaves to [start, end); validate inactive and
out-of-period rows too. Retroactive changes to prior opening stock require a caller-owned rebuild.
Every correction edge crossing the opening boundary is refused, even when a later correction
crosses back. Current-to-future corrections are allowed; revisions entirely before the opening
remain subject to caller-owned history consistency because the state cannot infer a prior rebuild.

Reclassification creates matching legs within one stand and requires explicit source/destination
cells, including zero opening for newly occupied classes. Self-transfers, cross-stand transfers,
duplicate transfer IDs and out-of-period transfers refuse.

Drain is realized harvest; mortality remains separate. No combined growth/drain ratio spans age
or product classes. Zero harvest is NoDrain with growth retained. Count and arithmetic limits
fail closed without partial state.

## Refusals

FFOREST-REF-711 (exit 3) covers unexplained exact residuals, malformed/duplicate correction
history, invalid reclassification and out-of-period remeasurement. FFOREST-REF-703 (exit 3)
refuses pairing or joining draws across distinct `RealizationSetId`s; FFOREST-REF-704 (exit 3)
refuses non-identifiable population-bias updates and names the separating measurement;
FFOREST-REF-706 (exit 3) refuses submitting cached projections as evidence; FFOREST-REF-708
(exit 3) refuses caller-supplied `mechanism_axes` on `ContrastRequest`; FFOREST-REF-709
(exit 3) refuses oracle outputs submitted as evidence; FFOREST-REF-710 (exit 8) refuses unadmitted
or mismatched `stand_level` response-card disaggregation; FFOREST-REF-712 (exit 3) refuses
unsupported preferred-family claims lacking passing paired skill bounds; FFOREST-REF-714 (exit 3) refuses
unregistered evidence kinds or `FMT-MEAS-1` rows missing required error-scale parameters;
FFOREST-REF-143 (exit 3) refuses treatments lacking a matching response card;
FFOREST-REF-254/255/256 (exit 3) guard absent-as-zero coercion, single-pixel imputation stand
truth, and measured-imputation claims; FFOREST-REF-715 (exit 3) refuses `qmc_axes`
longer than `MAX_SOBOL_DIM` (10; see §34.4 row UA-FSIM-13); FFOREST-REF-717 (exit 3) refuses
registering a candidate whose training lineage set meets the frozen `FiaHoldoutManifest`;
FFOREST-REF-718 (exit 3) refuses
unsupported `(scope, w_world, r_stand)` tuples. FFOREST-REF-114/119/118
identify world/Landbase/calendar or continuity mismatch. Typed InventoryError covers invalid
or incomplete rosters, unsupported quantities, metadata mismatches, negative values,
unquantized binary origins and resource failures.
FFOREST-REF-701 remains the separate state::StepWitness guard, not an inventory tolerance.
Negative physical inventory stocks or flows expose FFOREST-REF-711.

## No claims

The inventory transition kernel makes no biological forecast. The separate posterior
module provides only the supplied-input, uncalibrated predictions described above.
Neither establishes calibration, source authentication, disclosure-grade inventory,
full observation-model assimilation, a ledger commit, authority to act or a passing gate.
Automatic model-output quantization, residual allocation and the frozen belief format
are not implemented.

## Stack, lifts and analogues

Uses core exact fractions, admitted quantities, checked time/calendar and identifier types,
canonical JSON and specialized conservation refusals. Analogue A-03 (registries/lifts.toml),
the planned cruise-targeting fs-voi pattern, remains future work and is not used here.
BD-780 moves that citation with this module to fforest-belief at M2.

## Verbs and gates

Tests cover independent closing-stock cases and 10,000 synthetic integer worlds; unbooked
harvest/mortality/reclassification; repeated identities and distinct double bookings;
correction graphs; units/bases/methods; age/product reports; atomic failure; audit identity;
period/world/Landbase mismatch; quantization boundary; and resource limits.
inventory_probe is a synthetic example. No CLI registration, FMT-BELIEF-1 freeze,
GATE-GROW-ROLL-01 record or bead closure is claimed.

## Split or retirement

At M2 this boundary becomes fforest-belief (K1); move this contract with it.
