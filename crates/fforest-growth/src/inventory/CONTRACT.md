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
`ModelCandidateId`, `Score`, `PairedBound`, `SkillTest`, `FamilyUpdate`, `RollForwardRecord`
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
refuses pairing or joining draws across distinct `RealizationSetId`s; FFOREST-REF-706 (exit 3)
refuses submitting cached projections as evidence; FFOREST-REF-715 (exit 3) refuses `qmc_axes`
longer than `MAX_SOBOL_DIM` (10; see §34.4 row UA-FSIM-13); FFOREST-REF-718 (exit 3) refuses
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
