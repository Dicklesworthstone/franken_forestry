# fforest-market::regime contract

Status: supplied physical compilation exists as a functional slice of BD-181. Formal §0.4 completion remains open.
Determinism: deterministic supplied floating growth on one ISA; no exact or portable floating guarantee.

## Purpose, layer, closure and unlock

The K2 market/ops regime boundary joins the existing growth, harvest and regeneration kernels. Closure: main.
It compiles one explicitly supplied stand trajectory without introducing another biological implementation.

## Ownership and exclusions

`physical::compile_physical_regime` consumes a stand opening, complete StepContext, explicit civil/site-year
boundaries, scheduled actions and a callback supplying fresh five-year growth terms. The callback receives the
actual post-treatment stand, all prior interventions, its current context, seed and knowledge date. No extra
thinning-release multiplier, natural ingrowth, taper, yield or price is inferred.

## Public types and formats

PhysicalRegimeSpec, SiteBoundary, ScheduledAction, PhysicalAction, PhysicalSource and SuppliedGrowthTerms
carry the declarations. Optional SuppliedSurvival and PlantByRequirement make establishment assumptions and
plant-by constraints explicit. CompiledPhysicalRegime has private state and exposes immutable event receipts,
terminal records/context, obligations, complete canonical diagnostics and domain-separated identities.
Harvest events retain constructor-private `CommittedHarvest` receipts. The existing
`woodflow::harvest_bucking::buck_committed_harvest` can merchandise an earlier removal after the complete
trajectory finishes, using its original tree geometry and exact removed density without cutting again.
These diagnostics are not an admitted FMT-REGIME-1 RegimeColumn or legal-authority receipt.

## Invariants and guards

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

Typed PhysicalCompileError retains the underlying growth, harvest, planting, calendar, resource and source
failure. Unsupported Exact/BitwisePortable execution requirements are rejected for this floating kernel.
The result claims neither completed legal checking nor a new S0 refusal envelope for unfinished catalogue rows.

## No claims

No calibrated growth, treatment authority, legal regime admission, observed trigger, response-card admission,
automatic merchandising, owner cash, solver certificate or registered CLI verb is supplied here. BD-180/181 and their full
gates remain open. No beads are closed by this partial physical integration.

## Stack, lifts and analogues

Uses fforest-core, fforest-claim and fforest-growth; no franken-stack crate directly,
and no lift or analogue row.

## Verbs and gates

`cargo test -p fforest-market --test physical_regime` covers continuous thin/grow/cut/plant/grow accounting,
fresh residual callbacks, mixed-stock establishment, repeated cuts, downstream merchandising without another
debit, late failure, source timing, obligations,
resource stops and cancellation. `cargo run -p fforest-market --example physical_rotation` is a synthetic example.

## Split or retirement

At M2 `slate` and `rows` become `fforest-schedule` (K3); physical regime compilation stays with its owning boundary.
