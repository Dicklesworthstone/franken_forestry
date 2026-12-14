# fforest-gym::env::requirements contract

Status: exists. Version: 1. Determinism: DeterministicPerIsa.

## Purpose, layer, closure and unlock

This K4 annual environment boundary supplies the concrete harvest-constraint slice
of plan §27.5 and the assumed mb-req-1 fixture in §27.9. It freezes declared rules
before the first decision, previews every decoded harvest in the same annual
transaction, and refuses infeasible or unresolved hard requirements before the
physical forest advances. Exact residual-area comparisons use the actual packed
preview, while the overall physical preview retains per-ISA determinism.

## Ownership and exclusions

This module owns complete-batch adjacency green-up, the annual count of nonzero
final harvests, stand minimum residual basal area, and checks that required
planting has an enforceable deadline. The parent environment owns controller
execution, staged physical mutation, obligations, checkpoint restore and annual
trace receipts. Growth owns harvest and establishment physics. Independently
supplied unit, capacity, cash and authority checks remain in force.

The caller supplies an explicit complete topology, opening harvest-history
coverage and stand rules. Missing declarations remain unknown. These are assumed
fixture inputs; this module does not interpret law, admit jurisdictional evidence,
deduce spatial buffers or certify that a source was truthful. It does not implement
pooled risk limits, woodflow, financial prices, tax, or sealed evaluation.

## Public types and formats

HarvestRequirementSpec contains normalized StandAdjacency edges, explicit
OpeningHarvestHistory coverage and StandRequirement rows. The constructor-private
CheckedHarvestRequirements binds those rules to the initial environment snapshot.
RequirementContext carries the frozen rules, complete GuardedStep history and a
separate bounded exact-arithmetic allowance.

AnnualEnvironment::step_with_requirements produces GuardedTransition and an opaque
GuardedStep pairing actual StepReceipt with HarvestAssessment. Each assessment
includes tri-state findings, exact RetentionProof values, physical preview roots,
action identities, actual annual receipt identities, independent supplied checks and budget accounting. Failures retain
an assessment when one was completed. RequirementAudit checks the current receipt
chain and reports pending or overdue planting without erasing obligations at the
horizon. Clones of a completed assessment share its immutable contents.
`GuardedStepError::step` owns a boxed `StepError`. Callers can inspect
`error.step.actions` directly or move the original step out with
`*error.step`. A retained assessment keeps its full findings and supplied
checks after the caller drops the failed step.

step_with_requirements_observed preserves the same checked history and assessment
while passing the complete read-only staged ObservationState to a trusted
observer. It composes optional commercial input and physical resources without
opening another admission path. The resulting ActorFrame is checked before
publishing the guarded transaction; resource/cash observations are explicit
selected channels and never an automatic actor privilege.

GuardedStep, HarvestAssessment and RequirementAudit remain checked in-memory
values. Full normalized immutable rule equality binds history, and existing
StepReceipt identities authenticate actual transitions. No public constructor
for GuardedStep or HarvestAssessment is exposed.

ContinuationRequirements derives a new checked rule binding from the complete
source audit and an opaque actual continuation handoff. Its canonical binding
record uses the registered FMT-GYMTRACE-1 family with version 1 and explicit
SuppliedContinuationRequirements / SuppliedContinuationCutHistory kinds. It
commits the original and derived normalized rules, source history, exact source
snapshot and child opening. Record bytes cannot construct an audit or establish
legal authority. The original checked rules and audit remain available for a
subsequent shared-budget valuation audit.

## Invariants and guards

All same-date proposed final cuts participate in green-up and annual count checks,
including cuts in different controller tiers. A harvest retaining all trees does
not count as a nonzero final cut. A thinning that removes all actual stored stock
counts as a final-cut equivalent, including when a positive residual target packs
to zero. A known prior adjacent cut can establish
noncompliance even if other history is missing. Compliance requires declared
coverage of every earlier annual boundary inside the green-up interval.

Minimum residual basal area compares exact sums of DBH squared times stored TPA
using bounded WideInt arithmetic. The common basal-area factor cancels. A request
for ten percent retention cannot excuse a packed residual below ten percent.
Establishment after a cut does not increase the residual retention proof.

Frozen rules require one row per actual stand and explicit nonzero rule, history
and historical-event source identities. Undirected edges are canonicalized
and duplicate, self or foreign edges refuse. Complete guarded history must begin at
the frozen opening, preserve actual step trace links and action identities, and
reach the current snapshot and boundary. A raw step with caller all-pass checks
cannot substitute for a guarded step. Reordered or missing history refuses.

Computed checks can only strengthen supplied checks. Cash or authority failure
cannot become a pass through stand rules. Check, preview, exact arithmetic, allocation
limits and cancellation all finish before the staged state is published. Shared
kernel work and the bounded exact-arithmetic meter govern assessment work.

A future open planting obligation is Indeterminate in an audit. It may remain open
while a future legal decision can still satisfy it; a step crossing its deadline
without planting refuses before growth. Ending does not discharge it.

### Continuation history

Derivation requires an actual externally truncated source and its pristine
lineage-bound child. It validates every guarded source step against the exact
handoff, retains original pre-episode clearcuts and appends every actual nonzero
final cut, including full-stock thinning. The same adjacency, green-up, annual
cut limit, residual basal-area and reforestation rules govern the reference
policy. Crossing the horizon cannot erase a nearby cut or create a fresh legal
allowance. Inherited planting duties retain their identities and deadlines.

When pre-episode history was unknown, derived coverage begins only at the
source's actual opening. The executed interval can eventually cover a green-up
window, but cannot establish absence of older cuts. Source findings remain
visible even when later execution satisfies a pending duty. Row and encoded
workspace bounds are checked before cloning rule/history data; derivation and
audit share one remaining logical budget and poll cancellation before returning.

## Refusals

The typed API retains refusal codes and the parent environment's existing error
adapter. Codes 108 and 110 cover temporal and declaration errors; 111 covers
bounded roster, work ceilings; 118 covers deadline overflow;
218 covers encoding; 220 covers an unsupported determinism claim; and 242 covers
cancellation or logical work exhaustion. Exact arithmetic returns its existing
bounded wide-arithmetic error code.

Hard requirement failure carries 606; missing required evidence carries 607;
foreign, omitted, reordered or incomplete guarded history carries 612. Overdue
planting carries 141. Existing unit/capacity/cash/authority checks retain their
original failure order and codes, including 305 for authority. These library
operations have no process exit code. The parent adapter preserves its registered
fallback behavior for typed codes not yet in the active refusal catalogue.

## No claims

Passing these fixtures does not establish real-world legal compliance, spatial SMZ
geometry, a calibrated forest, optimal planning, complete M-B delivery, financial
solvency, counterfactual causality, a sealed challenge result or risk-tail
qualification. The private frozen rule association identifies supplied assumptions; it does
not establish their truth or authority. Durable requirement audit export awaits
the applicable registered format and validated codec.

## Stack, lifts and analogues

Uses fforest-core canonical records, forest time, kernel controls and bounded
wide-integer arithmetic, together with fforest-growth pure harvest previews and
the parent annual environment. Adds no external dependency, lift or runtime.

## Verbs and gates

This is a library API without a new CLI verb. Focused integration fixtures in
harvest_requirements test simultaneous adjacency, annual limits, exact green-up
boundaries, missing evidence, actual packed retention, complete guarded history,
pending and satisfied planting, independent authority checks, checkpoint replay,
cancellation and work exhaustion. Existing annual_env tests protect the unguarded
step API. Repository static checks still apply; this slice alone is not evidence
for a sealed evaluation or a full plan gate.
The continuation_requirements fixtures additionally test inherited actual and
pre-episode cuts, incomplete historical coverage, retained simultaneous limits,
exact source/child lineage, full source-history order, budget and cancellation.

## Split or retirement

Keep these supplied annual rules separate from future admitted legal requirement
interpretation. If spatial geometry, multi-period harvest scheduling or legal
evidence admission adds independent ownership, split it with its own contract.
Preserve explicit assumptions, tri-state findings and before-mutation checking
when moving these concrete constraints behind a broader requirements engine.

