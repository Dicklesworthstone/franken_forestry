# fforest-growth contract

Status: partial implementation (§0.4), exact-input inventory, packed stands, supplied member
advancement and physical harvests (BD-150/155/164/181), with the INV-GROW-2 witness guard.
Version: inventory-transition-v1 local audit records. Determinism: exact bounded fractions,
canonical cell/booking ordering and exact interpretation of finite IEEE-754 witness inputs.

## Purpose, layer, closure and unlock

Owns (§31.4 atlas): growth families, belief, card reader; modules state, families, inventory,
regen, fit and cards. Layer: K1 forest/hazard (§31.5). Closure: main. Unlocked at M0.
The implemented inventory and state slices depend only on fforest-core and std. They perform
no I/O, clock access, source authentication, randomness or ledger writes.

## Ownership and exclusions

Inventory implements a pure biological-capital roll-forward over explicit admitted stocks
and flows. State validates numerical per-product StepWitness conservation independently of
the exact inventory identity. The caller supplies biological quantities; the crate does not
invent coefficients or estimate growth.

Calibrated growth families, regeneration, fitting, response
cards, assimilation, evidence-ledger integration and model-output quantization remain pending.
The cards boundary is still planned. This slice does not close BD-150/159/164/165.

### Stand tree lists (BD-150, ADR-GROW-12)

WorldTreeSlab takes an explicit roster keyed by realization, particle and StandId.
It stores records in nine fixed-width columns (27 bytes of payload per tree) with
u32 CSR offsets. StandView borrows one list. Its density calculation returns TPA,
basal area in ft²/ac (π/576 × DBH² × TPA for DBH in inches) and basal area of
strictly larger trees for each record. Empty listed stands are distinguishable from
absent lists. Heights use feet. Callers own stand identity, measurement protocol,
species and defect/damage cards, and all source validation.

Construction and add_records canonicalize lists and IDs. Staged cohort additions
merge in one second-buffer rebuild and swap only on success. The slab refuses duplicate
lists or IDs, absent destinations, invalid crown percentages, negative or nonfinite
tree measurements and u32 record-count overflow. Origin packs a 14-bit cohort and
a planted, natural or ingrowth tag. The local FFOREST-GROWTH-TREE-SLAB-1 digest
binds the roster, IDs and all packed record fields independently of insertion order.
This slice has no biological coefficients, per-stand slack optimization, calibrated
ingrowth timing or checkpoint format. It does not close BD-150.

### Five-year member projections (ADR-GROW-07, BD-155)

BoundFiveYearTerms binds complete per-record inputs to one MemberId, WorldKind,
LandbaseId, growth calendar and opening time, list key and opening record digest.
Inputs are five-year inside-bark squared diameter growth in square inches, a
dimensionless inside/outside bark ratio, height increment in feet and five-year
mortality probability. The supplying member evaluates these after applicable
boundary treatments. The binding validates the roster, ranges and finite values.
The caller owns member/source admission and the site's actual growth-year dates.

A projection for Δt whole years uses τ = Δt/5, adds τ times the five-year
inside-bark diameter increment divided by bark ratio to outside-bark DBH, adds
τ times the height increment, and compounds survival over τ. Stable logarithmic
and increment forms preserve small losses and small diameter increments. The
full five-year endpoint needs no partial law. Requests for 1–4 years require
CompoundSurvivalLinearIncrements (PartialCycleUndeclared, plan refusal 702).
Inputs bound to another context or stale opening are rejected. Returned f64
values are physical estimates conditional on the supplied terms. Each new annual
opening needs freshly evaluated terms, including its density and competition.
Read-only projection does not insert ingrowth. BoundFiveYearTerms::advance computes its own
projection, stages f32 diameter, height and surviving-TPA storage, and commits the affected
list only after validating the complete replacement. It takes the caller's explicit closing
ForestTime and returns a closing context; growth-year dates are never inferred as 365-day spans.
Storage changes are reported separately from biological growth and mortality. Posting
volumes still requires an independent product witness and inventory reconciliation.
StandStepSummary reports opening, mortality and closing expected tree density (trees/ac),
and opening, gross growth, mortality and closing outside-bark basal area (ft²/ac).
Summation follows canonical record order with compensated accumulation. Growth applies
to opening TPA; mortality uses the projected DBH after growth. Each flow is computed
directly; closing balances opening + gross growth − mortality to floating-point
precision. Basal area measures stem cross-sectional area at breast height. Estimating
merchantable timber volume requires height, taper and product rules.

Run `cargo run -p fforest-growth --example stand_projection` for a synthetic one-year
stand projection with both TPA and basal-area flows. FVS-SN fitting, parity, volume
equations and gate completion remain pending.

### Boundary harvests (ADR-REG-05, BD-181)

prepare_harvest stages physical removals from one listed stand. From-below prescriptions target
residual trees per acre or basal area, proportional prescriptions remove a declared permille,
and final harvest retains an explicit permille. Equal diameters are ordered by record ID;
a partial final cohort is permitted. Targets at or above opening stock are explicit no-ops.
HarvestLimits checks the affected record count before allocating the staged output.
Every request retains its StepContext, supplied source
and explicit WasteDisposition. These declarations do not establish legal treatment authority.

PreparedHarvest binds the complete opening record digest. Commit rejects a changed opening or
context and swaps a validated replacement atomically. All non-density record fields and the
other stands remain unchanged; fully removed records retain zero TPA. RemovedTree retains
the original record, actual stored residual and removed density, so a later final cut reads
the residual stand rather than counting the thinning again. Removed density and basal area
are physical stand outputs, not merchantable product quantities or inventory bookings.

Member terms bound before a state-changing harvest become stale. Recompute them on the
residual stand before advancing growth. The slab has no authoritative event clock: the caller
owns chronological sequencing and real growth-calendar boundaries, including no-op operations
whose record digest does not change. This physical kernel does not implement response cards,
regime legality, regeneration, calibrated yield or full BD-155/BD-181 acceptance.

## Public types and formats

Inventory exports AgeProductCell, InventoryContext, InventoryPeriod, InventoryStock,
InventoryState, CellChange, Remeasurement, HarvestBooking, Reclassification, InventoryBatch,
RollForward, DrainReport, GrowthToDrain, InventoryTransition, InventoryLimits and advance_inventory.
State exports ProductVec, StepWitness and ValidatedStepWitness. Product order is Sawlog,
ChipNSaw, Panelwood, Pulpwood, Pelletwood and Biomass.
Harvest exports HarvestRequest, HarvestPrescription, ResidualTarget, WasteDisposition,
HarvestLimits, PreparedHarvest, HarvestReport and prepare_harvest. Projection advancement
returns StandAdvance with the biological projection, closing context/digest, stored totals
and per-record TreePackingAdjustment values.

Inventory audit bytes use canonical P-8 JSON and BLAKE3 derive-key contexts
FFOREST-GROWTH-INVENTORY-STATE-1, FFOREST-GROWTH-INVENTORY-INPUT-1 and
FFOREST-GROWTH-INVENTORY-TRANSITION-1. They bind the complete world, Landbase version, calendar,
explicit time boundaries, age/product granularity, admitted method/unit/basis metadata and
exact fractions. Input identity includes inactive and out-of-period history and source references.
These are derived local audit exports, not the complete frozen FMT-BELIEF-1 schema or authority.

## Invariants and guards

Each cell satisfies exactly: closing = opening + growth - mortality - realized harvest
+ signed remeasurement + reclass_in - reclass_out. Closing stock is independently supplied.
Only explicit remeasurement is signed; all stocks and physical flows are nonnegative.
No residual plug, implicit conversion or rounding is permitted.

MeasuredQty retains an admitted method edition, basis, full unit definition and exact fraction.
Only extensive Mass, Volume and Carbon with an SI definition enter. Log-scale/nominal and
intensive quantities are excluded. Binary64-origin values are refused even if integer-valued.
The caller first quantizes an engine float under an explicit logged rule, retains that record,
and then admits the exact result. Automatic model-flow quantization remains future work.

Inputs share one WorldKind, LandbaseId and GrowthCalendar. Explicit ForestTime endpoints form a
nonempty half-open interval and continue the opening state's boundary. Site-zone mapping and
source availability are caller-owned; the kernel never treats an annual interval as 365 days.

Harvest corrections form nonbranching acyclic chains with explicit predecessors. Repeated
booking IDs are errors, never silently deduplicated. Distinct IDs count separately even if their
source matches; a source may allocate quantities to multiple cells. Only live leaves dated inside
the interval contribute harvest. Every supplied historical row is validated.
Every supersession edge crossing the opening boundary refuses and requires a rebuild from the
earliest affected period. Current-to-future corrections are permitted. Revisions entirely before
the opening still require caller-owned assurance that the supplied opening has been rebuilt.

Reclassification creates both legs between age/product cells of the same stand. Both cells must
be in the opening roster, including zero-valued destinations. Every cell has exactly one change.
Cross-stand acquisition/disposition needs separate future flows. All cells reconcile before a
next state or report is returned. Drain is realized harvest only; mortality remains separate.
Ratios stay at stand/age/product granularity and zero harvest returns NoDrain.

StepWitness requires finite nonnegative terms and absolute residual divided by the largest stock
or flow no greater than 1/1,000,000. With all five flows zero, opening and closing must be exactly
equal, even for large nonzero stocks. Exact binary fractions prevent cancellation, overflow or
subnormal underflow from hiding a residual. This numerical tolerance is distinct from the exact
inventory identity.
Reclassification in/out sums also match exactly across products of the stand; a one-sided
reclassification cannot create stock while passing the per-product numerical checks.

InventoryLimits bounds cell, history and transfer counts before graph construction. WorkBudget
bounds exact multiword arithmetic. Exhaustion returns a typed error and no partial state.

## Refusals

FFOREST-REF-711 is the exact identity or booking/transfer failure (exit 3).
FFOREST-REF-701 is a numerical witness failure, including nonfinite or negative inputs and
unexplained no-flow stock changes (exit 8). Neither falls back to generic 101.
Context mismatches use 114 (world), 119 (Landbase) and 118 (calendar/period continuity).

InventoryError also names malformed/missing/duplicate cells, unsupported dimensions,
unquantized binary origins, negative quantities, incompatible measurement contexts,
changed unit definitions and resource/arithmetic limits. No numerical substitute is returned.

## No claims

No biological growth model, source admission, calibration, observed-world authenticity, forecast
skill, disclosure-grade inventory, ledger posting, frozen belief codec or gate completion.
Exactness establishes accounting identity over supplied quantities, not empirical accuracy.
No price or carbon protocol enters growth. Tests and the probe are synthetic arithmetic fixtures.

## Stack, lifts and analogues

Uses core MeasuredQty, WideFrac, WorkBudget, unit and method admission, world/time/calendar and
identifier types, canonical JSON, BLAKE3 and specialized conservation refusal envelopes.
Algorithms use std ordered collections.

## Verbs and gates

cargo test -p fforest-growth covers independently supplied closing-stock known answers,
10,000 deterministic integer-oracle worlds, exact fractions, large cancellation, unbooked flows,
correction graphs, repeated bookings, paired transfers, context guards, metadata-bound audit
identity, resource limits, atomic failures and numerical witness edge cases.

cargo run -p fforest-growth --example inventory_probe demonstrates a synthetic two-cell annual
roll-forward, harvest drain and a missing-harvest refusal. No registered fforest command is added.
BD-165 gate records and full model-output integration remain pending.

Boundary harvest and partial-cycle tests exercise thin/grow/final-cut continuity, deterministic
selection, partial and zero-density cohorts, explicit retention, small residuals under extreme
openings, packing effects, stale context rejection, untouched neighboring stands and atomic
late-record failures. These tests use supplied synthetic terms and prescriptions.

## Split or retirement

At M2 inventory moves to fforest-belief and cards to fforest-cards with their contracts (§31.4).
