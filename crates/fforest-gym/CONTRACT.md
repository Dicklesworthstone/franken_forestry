# fforest-gym contract

Status: M0 sealer stack implemented — sealer socket wire (BD-865), separate-OS-user `fforest-sealer` binary + `peer` + `FMT-MILLKEY-1` (BD-080), socket protocol + tag-4 `mill_key` (BD-081), `CELL-GYM` 0600 ownership + in-service sealed replay + `campaign open|close` (BD-082), separation probe library `arena::probe` (BD-083), in-process type seal `arena::seal` (BD-084), and toy deterministic world + four planted canaries `arena::toy` (BD-085) — alongside supplied policies, annual forest execution, partial operating-cash valuation, and bounded paired comparisons (partial BD-231/233/234/239/730). Authoritative M1 policy/trace/worldspec formats remain planned.

## Purpose, layer, closure and unlock

Owns (§31.4 atlas): sealed worlds, env, policies, baselines, scores, arena;
the future fforest-sealer bin uses a separate OS user (INV-P1).
The implemented wire, policy, env and score modules are pure K4. The wire and
policy value layer uses S0 fforest-core; env composes the K1 fforest-growth
annual cycle. The episode operating-cash adapter also composes K3 fforest-market
custody, contract replay and dated valuation; the numerical comparisons use S0.
A policy adapter implements env::Controller, preserving the
policy-to-env dependency direction. These modules do not read files, clocks,
environment variables, network services, runtime state or sealed-world data.
Closure: main.

## Ownership and exclusions

Owns the supplied policy kernel, the annual environment projection, the bounded
paired comparisons and the episode operating-cash adapter described below. It
does not own claim admission, feasibility rules, authority or financial balances
(the driver and the supplied providers), physical growth (fforest-growth),
custody, contracts and valuation (fforest-market), or the sealed environment,
policy registration and arena (planned in this crate, not implemented).

### Supplied policy decision kernel

policy::check(PolicyProgram, CheckContext) admits a bounded, topological,
typed DAG and freezes its actor channel schema, quantity coordinates, money
definitions, initial state, domain, hooks, tier entries and limits.
It returns an opaque CheckedPolicy. CheckedPolicy::bind creates private
PolicyState tied to that exact artifact. CheckedPolicy::decide takes
a caller-supplied ActorFrame and the complete set of tiers due at its
logical time, returning an immutable DecisionBatch of typed action intents.

This interface is a complete in-process decision kernel for supplied inputs.
It does not establish that a claim is true, a schedule is due, a reservation
exists, a financial or physical action is feasible, or an actor has authority.
Consumers must perform those admissions before executing an intent.

### Actor projection and domain

ChannelSpec declares a kind, access class and optional domain axis.
Only Actor channels may be read by a DAG or supplied in an ActorFrame.
Hidden channel metadata is neither inspected, copied nor hashed; only its
forbidden name/access class is retained. Unknown and duplicate frame channels
refuse. Every supplied observation carries a ClaimRef and available_at;
future-known observations refuse 108, even if the DAG would not read them.
Claim admission and any process-level non-leak proof remain the driver's
responsibility. The supplied annual driver admits the complete opening and
closing frames before publication and passes only the stored opening frame
and due tiers to the controller.

An absent observation or an observation with value None remains missing.
Reading either invokes refusal 605, never a manufactured zero. An untaken
branch can contain an unavailable observation without causing that read.
Every validity-box axis must bind uniquely to an actor channel with the same
measurand or code class. A point outside every box invokes the 605 hook.
An empty box is unconstrained; an empty list of boxes admits no point.

### Supplied annual environment

env::AnnualEnvironment owns a complete WorldTreeSlab, its digest-bound
CycleClock, private controller state, current ActorFrame, management stand
settings, regeneration obligations, epoch/end state and trace root. The
constructor requires one common annual boundary and calendar, a complete
canonical stand roster, and unique actor stand names. Sim and Shadow worlds
are admitted; Real and Replay worlds are refused. Supplied horizon, limits,
initial state and controller identity are bound into the environment identity.
This is a discovery/execution projection, not an authoritative WorldSpec.

step takes a KernelCtl, the next annual boundary, all due tiers, explicit
growth/observation recipe identities, optional supplied survival evidence,
and pure feasibility, growth and observation providers. The controller sees
only its current admitted ActorFrame and due tiers. Hidden physical state,
future observations, the horizon, growth terms and kernel seed are not passed
through that actor interface. The native Controller trait is trusted
discovery code; State::clone must fork all mutable controller state. The
checked policy adapter uses the existing privately owned PolicyState.

`ObservationState` is a constructor-private read-only view for trusted observation
providers. It joins the physical closing boundary, forest, clocks and stand setup
with optional owned commercial and harvest-resource books. `step_observed` and
`step_with_requirements_observed` accept this view, with explicit optional
commercial input; an attached account still requires that input. Existing
observation APIs retain their signatures through adapters. The view is built
after all physical/resource commits in the private staged snapshot, and the
returned frame is admitted before anything is published. An observer error or
invalid frame rolls back both books, the forest and controller together.

The actor still receives only explicitly selected admitted channels. No hidden
resource book, future quota or cash report is automatically inserted into its
frame. `observation_state()` exposes the current published view to the driver,
including the original opening, without replacing the existing actor frame.
`HarvestResourceState::current_window` selects a currently active half-open
interval; bounded exact `remaining` queries preserve fractions without narrowing
to wire Ratio or a binary float. An observer can compare the exact remainder to
a supplied threshold and expose a declared Bool channel, allowing a checked
policy to change its next decision as capacity is consumed. Continuations retain
the actual closing frame alongside the inherited resource usage.

Decisions occupy [opening, horizon). The closing observation is admitted even
when it is the final observation at the horizon. No actor is evaluated at H.
An ended environment returns the same FinalObservation and trace without
running callbacks, consuming work, or advancing clocks. ExternalTruncation
keeps the bootstrap flag; AbsorbingEnd removes it. Absorption is a trusted
supplied environment input, not an action or an inferred land sale.

#### Feasibility and executable actions

Every non-abstention intent requires seven explicit, ordered supplied results:
Units, GreenUp, Smz, Aac, Capacity, Cash and Authority. Every result binds an
evidence source, availability time, optional exclusive expiry and
Pass/Fail/Indeterminate verdict. Missing, reordered, future, expired,
indeterminate or failing evidence cannot grant permission. The environment
checks this protocol; it does not invent the underlying rules, financial
balances, authority, calibration or supporting evidence.

The executable subset is deliberately finite:

- SitePrep changes the supplied site-preparation state used for later
  establishment; its physical response remains the growth provider's job.
- Dispersed Retain sets a share from 0 through 1,000 before a cut.
- FromBelow Thin accepts a positive residual TPA or basal-area target in
  the current management-age window and uses the existing harvest kernel.
- FinalHarvest uses its age window, supplied retention and explicit waste
  disposition. At most one cut is allowed per stand per annual transaction.
- Plant accepts positive typed species/stock doses and an available supplied
  survival table. Multiple planting intents form one age-one establishment
  batch with distinct cohort indices. Planting is admitted following a final
  cut, for an open regeneration obligation, or on an empty physical stand.
  A new management rotation starts at age one; retained physical cohorts
  keep their original origin/age metadata.
- Regenerate(Plant) creates or tightens a positive plant-by requirement after
  a final cut or against an existing open obligation. It cannot extend a
  deadline. Abstain remains an explicit no-op in the action log.

All other treatments, unsupported geometries, Sell and Measure refuse.
Reserve requires the explicitly attached commercial account described below;
the original physical-only entry point still refuses it. No intent is silently
dropped and no cash, revenue, measurement or authority effect is fabricated.
Within each tier the declared
execution order is preserved; tiers execute Company, Ownership, Stand.
Preparation must precede planting, and retention must precede the cut it
governs. Existing growth kernels admit actual tree geometry, density,
species support, biological context and supplied survival terms.

#### Atomicity, obligations and resource limits

The whole annual operation runs against one private snapshot. Policy state,
tree removals, mortality/growth, age-one establishment, clocks, management
ages, plant-by obligations, final observation and receipt encoding publish
with one final assignment. Failure at any point, including a late observation,
byte ceiling or final cancellation poll, leaves all owned state unchanged.
Failed decisions retain inspectable proposed-action logs with applied=false.
Rollback cannot undo effects in a caller callback, so providers must be pure.

The driver reserves all world stand-years from the caller's one shared budget
before actor or growth execution. The child cycle receives only that
reservation. The receipt returns the remaining budget for subsequent steps.
Native annual growth claims DeterministicPerIsa, never portable bit-exact
arithmetic. Cancellation is polled before work, between actions/phases, and
immediately before publication. Resource ceilings bound stands, physical
records, actions, obligation history, epochs and receipt bytes; callers may
lower but cannot raise them.

A nonzero final removal (or a cut emptying the stand) can create the supplied
plant-by obligation. Requirements persist through empty stands and across
epochs. A successful planting records satisfaction at the planting boundary,
not the later age-one establishment boundary. Crossing an unmet deadline
refuses the whole transition; reaching the deadline exactly still permits
planting at that boundary. A later Regenerate action may tighten a deadline
but cannot postpone it. Original obligation identity/source are retained.

#### Discovery checkpoints and supplied traces

checkpoint and restore are opaque in-process Discovery operations.
Evaluation mode refuses both with 622. Checkpoints contain the entire owned
snapshot and trace, bound to the initial environment, policy and horizon.
Restore validates those bindings and the controller/physical digests before
replacing state. A checkpoint from another world, policy, horizon or initial
state cannot be transplanted. Replay requires the same pure external
providers; no process isolation or immutable provider implementation is
established by this API.

Successful receipts use FFOREST-SUPPLIED-ENV-1, not FMT-GYMTRACE-1. Their
canonical bytes bind opening/closing state digests, action order and guard
evidence, physical growth digests/member identity, harvest source and
establishment event identities, observations, obligations, supplied recipe
identities, seed commitment, actual determinism and logical stand-year cost.
The owned receipt also retains the complete physical cycle reports; canonical
bytes do not serialize every floating-point report field. Trace roots chain
complete successful supplied step projections.
They are inspectable supplied projections, not registry certificates or an
authoritative wire format. Full subannual phases, delayed measurements,
reservation release, financial settlement, calibrated WorldSpec production,
sealed-process restrictions and authoritative score/arena integration remain
separate work.

tests/annual_env.rs covers the continuous cut/plant/grow known answer,
late-guard/model/observation rollback, every cancellation poll, shared work
reservation, persistent and tightened regeneration requirements, final
observation/bootstrap behavior, complete checkpoint replay and transplant
refusal, action ordering, unsupported intents, and repeated hidden-growth
changes with fixed actor bytes. examples/annual_policy.rs executes the
checked policy through two annual steps and reproduces its trace after
restoration using explicitly synthetic growth, survival and guard inputs.
Execution results belong to the test run, not to these source declarations.

### BL-6 micro-basket ownership schedule

`baselines::solve_micro_basket` exhausts the hold-or-final-cut alternatives for
each supplied stand (partial BD-238, §27.8). The objective maximizes total
incremental opening PV over hold, in whole USD cents on the supplied money
basis. Alternative values include the supplied economics of any replanting.
The driver supplies whole merchantable cubic metres for each stand/period
alternative, inclusive period bounds, an optional maximum change between
consecutive periods and undirected adjacency pairs with a minimum separation
in annual periods. A separation of one prevents same-period harvests. Each
alternative represents a cut already considered eligible in that period.
Source and availability bind the assumptions before the first decision.

The result retains the canonical stand choices, annual totals, objective,
examined and feasible counts, problem digest and controller identity. The
problem, solution and controller state each use the FMT-CAS-1 root of a
canonical P-8 object containing `kind`, `version` (1) and `body`. Their
respective kinds are `MicroBasketProblem`, `MicroBasketSolution` and
`MicroBasketControllerState`. The solution cites its problem and the
controller state cites its schedule and next period. Ties
select the lexicographically first stand-id-ordered roster with hold before
cuts and earlier periods first. Exhausting a problem with no feasible roster
returns its digest and count. The kernel reserves one solver iteration per
roster up front and polls cancellation during enumeration. Limits are 16
stands, 16 periods and one million rosters.

The schedule implements `env::Controller` and requires consecutive ownership
epochs. It proposes a final cut in the supplied age window with on-site slash
and optionally a same-epoch bare-root CMC replant. Environment guards, actual
tree removals, survival, and obligation checks run at execution. Forecast
volume and incremental PV remain supplied planning quantities. This controller
covers local discovery; the registered frozen slate, multi-draw schedule
checker, M2 face topology and realized cash scoring have separate contracts.
Run `cargo run -p fforest-gym --example micro_basket` to solve the two-stand
case and advance both selected cuts through the annual forest environment.

### Supplied bounded comparisons

`score` implements the fixed-n raw paired-mean `bounded-mean-1` numerical
kernel: exact alpha spending arithmetic, caller-reviewed whole-domain support,
outward logarithm/square-root bounds, approximation-aware paired contrasts and
the complete required-comparison intersection. See
[`score/CONTRACT.md`](src/score/CONTRACT.md) for its trusted review boundary,
one-sided error semantics, resource limits and pending durable/sealed integration.

### Policy episode to operating cash

`score::episode` connects complete annual policy traces and immutable harvest
receipts to checked custody, delivery invoices, explicit payments and declared
expenses. It produces dated partial operating PV and a conservative money
enclosure while retaining all terminal stock and obligations unvalued. Its
native terminal summaries require DeterministicPerIsa; financial arithmetic
remains exact/outward. See
[`episode/CONTRACT.md`](src/score/episode/CONTRACT.md) for complete joins, limits,
known-answer examples and the boundary before full owner-value scoring.

### Cash and capacity in annual execution

`env::commerce` attaches an immutable operating book before the first decision.
It owns the opening cash balance, exact action prices, explicit carry treatment,
practical capacity windows and inherited reservations. `step_with_commerce`
executes Reserve intents and advances that account with the same atomic forest,
controller, observation and receipt transaction. Complete-batch reservations
must fit practical capacity; all action costs and the closing carry payment
must fit funds already available at the opening. Only unique actual invoice
payment receipts can add funds. Future receipts, recognized revenue, unpaid
invoices and repeated credits cannot finance the current decision.

The commercial observer receives the staged closing account. Discovery
checkpoints retain its balance, pending reservations and credited history;
the raw physical step cannot bypass an attached account. The composed
`step_with_requirements_and_commerce` also enforces the frozen harvest rules.
`score::episode::recorded_commercial_costs` reconstructs the committed costs,
and scoring checks their amounts, dates and evidence plus every credited
payment against the checked episode cash. Unexpired capacity commitments at
the horizon prevent a total terminal value under the current separable tables.
This slice does not execute ownership sales, measurements or external payments.
See [`commerce/CONTRACT.md`](src/env/commerce/CONTRACT.md).

The complete-book observation APIs compose cash, physical capacity and guarded
harvest history in the same transaction. Tests in `resource_feedback.rs` execute
an actual checked policy over multiple decision years and a continuation; the
commercial suite tests joint capacity/cash feedback, atomic observation failure,
missing account input and canonical equality with the legacy observation APIs.

### Frozen continuation and terminal accounting

`score::continuation` admits stock-sensitive exact-corner tables, checks every
declared axis edge and binds an explicitly reviewed uniform error statement.
Unsupported, coupled or uncertified queries return a fallback requirement.
Its registered `FMT-CAPPROG-1` table codec supports validated restoration rather
than trusting cached certification. `score::terminal` applies the same frozen
recipe to the actual terminal stand age, stock and supported live species. It
combines original dated cash, terminal continuation and once-only future
planting costs using exact/outward discount proofs. Open duties on one stand
share one planting provision at their earliest deadline; satisfied duties stay
in actual operating cash. Missing asset coverage or cost/proof evidence prevents
a total-value bound. Recipe restoration and evaluation replay recheck inputs.
See [`continuation/CONTRACT.md`](src/score/continuation/CONTRACT.md) and
[`terminal/CONTRACT.md`](src/score/terminal/CONTRACT.md). These supplied-model
results do not establish calibrated continuation, sealed feasibility or promotion.

### Reference continuation execution

`env::continuation` freezes a reference controller, later annual horizon and
additional commercial terms before the original episode starts. At external
truncation it creates a new lineage-bound environment from the actual physical
and economic handoff. Forest, management, clock, current observations, balance,
reservations, payment replay history and duties survive; the new reference
controller starts with its own state and trace. The original stays ended.
`env::requirements::ContinuationRequirements` derives the child's prehistory
from checked original history, preserving green-up and every substantive rule.
Unknown earlier history remains unknown outside the observed interval. This
supplied execution path is distinct from sealed continuation admission.
See [`continuation/CONTRACT.md`](src/env/continuation/CONTRACT.md).

### Value through an executed continuation

`score::terminal::evaluate_continued_episode_value` joins an original episode to
its actual frozen-reference tail. It rechecks the opaque handoff, complete cash
histories, common dynamics and original rate anchor. Exact parent payments may
fund the tail without entering revenue twice. Original and tail dated cash are
combined before discount rounding, with only the final tail mark and remaining
provisions. Source handoff marks and provisional liabilities are not added.
The guarded variant freshly audits both histories under one remaining budget;
only the same inherited pending duty fulfilled on time can resolve its source
finding. Fully invoiced source receivables can continue through exact cumulative
contract replays; only new post-handoff receipts enter tail revenue. Every open
source contract must remain represented, and final unpaid balances withhold total
value. Source unsold wood and uninvoiced deliveries remain unsupported. This
remains a supplied reference policy and final model.
See [`continued/CONTRACT.md`](src/score/terminal/continued/CONTRACT.md).

### Paired actual episode value

`score::terminal` recomputes candidate and comparator episodes against one frozen
recipe and shared opening forest, management setup, canonical opening
observations, annual schedule and model/random conventions. It differences original dated cash and future provisions
before discount rounding. Identical complete stand handoffs cancel shared
terminal uncertainty; different handoffs retain both enclosures and an exact
comparator-width diagnostic. The guarded path joins both complete requirement
histories and grants `compliant_contrast` only when both audits are Compliant.
Missing coverage in either arm withholds the contrast. Canonical replay rechecks
the actual inputs and complete paired result under one shared logical budget.
See [`paired/CONTRACT.md`](src/score/terminal/paired/CONTRACT.md). This is supplied
model accounting; sealed admission remains pending.

### Paired value through executed continuations

`evaluate_paired_continued_episode_value` applies the comparison to two original
episodes and their actual inherited-state reference tails. Original opening
conditions, continuation recipe, reference controller, final horizon and dynamics
must agree. The evaluator recomputes each joined episode, then differences all
original dated cash and only final provisions and forest marks before rounding.
Only complete identical final handoffs cancel terminal uncertainty. Both arms
must have complete final coverage. The guarded variant also requires identical
original normalized harvest rules and re-audits all four histories; derived
child harvest histories may differ with the actual policies' actions. A qualified
contrast requires both continued reports to be compliant. The whole operation
shares one remaining logical budget and supports byte-exact replay.
See [`continued_pair/CONTRACT.md`](src/score/terminal/continued_pair/CONTRACT.md).

### Computed harvest requirements

`env::requirements` freezes explicit topology, preopening harvest history and
per-stand rules. It previews the complete physical action batch to enforce
green-up, annual clearcut limits, exact residual basal-area retention and
timely planting before the annual transaction commits. Independent supplied
cash/capacity/authority checks remain binding. Constructor-private guarded
receipts prove that every step was checked under the same immutable rules;
auditing validates the full chain against the actual current environment.
Missing evidence and pending planting remain Indeterminate. This is an
in-memory supplied-rule API, not a new persisted legal-requirement format.
See [`requirements/CONTRACT.md`](src/env/requirements/CONTRACT.md).

### Public-projection twin recovery verifier (`ff-wp-09-zki.5`, `ff-wp-09-zki.6`)

`arena::public_projection` defines `OpaqueIdMap`, `PublicStepProjection`, `PublicTranscript`,
`FirstMismatch`, `TwinEquivalenceReport`, and `verify_twin_public_projection`. It verifies
field-for-field pre-release public equivalence across twin sealed futures that share policy,
principal, request class, world type, observable cut, spend ceiling, and seed coordinates
while varying one hidden post-cut observation. Random opaque identifiers must be paired in
a pre-frozen bijective `OpaqueIdMap`; unexpected envelope fields (`extra_fields`) are never
stripped; single-admission and single-spend counts are enforced across interrupted commits
and authenticated retries; and post-release differences must match the revealed post-cut
observation.

## Public types and formats

### M0 sealer socket wire (BD-865)

`fforest-gym::wire` (layer K4, importing S0 `fforest-core` types only) freezes the M0
sealer socket wire (§27.4, §27.7, B3D-WP-02a-01/-09, B3D-WP-02b-01/-02/-03,
B3D-LEAD-02/-05): `Quote`, `QuoteBody`, `QuoteId`, `CampaignId`, `EndpointId`, `Budget`,
`Tightening`, `ConfirmationRequest` (`FMT-CREQ-1`), `EstimateRequest`, `Disposition`,
`Reason`, `ReceiptCore`, `SealerAttestation`, `Receipt` (`FMT-RECEIPT-1`),
`TranscriptRoot`, `TranscriptEntry` (`FMT-TRANSCRIPT-1`), `TranscriptHead`,
`CommitResult`, `CallKind`, `SealerRequest`, and `SealerReply`.

All persisted binary encodings use the §12 binary rule (u16le version 1, fields in
declaration order, fixed-width LE integers, checked UTF-8, lowest-terms `Ratio`, u8
tags; noncanonical, short, trailing, or unknown-version bytes refuse `FFOREST-REF-218`).
Domain-separated digests use `FMT-CREQ-1/quote`, `FMT-CREQ-1/request` (excluding
`quote`), `FMT-RECEIPT-1/core`, and `FMT-TRANSCRIPT-1/entry` (with `root_0 = [0; 32]`).
Signing preimages use `FMT-TRANSCRIPT-1/head\0` and `FMT-RECEIPT-1/attestation\0`
(Receipt bytes minus `sealer.sig`). Socket frames use a u32le length prefix capped at
1 MiB (`1_048_576` bytes; longer refuses `FFOREST-REF-110`), call tags `0..=3`, reply
status `0` (result) or `1` (P-8 JSON of S0 `Refusal`). Golden fixtures live under
`tests/golden/wire/`.

### In-process type seal (BD-084)

`fforest-gym::arena::seal` (layer E, re-exported at `fforest-gym::seal`, B3D-WP-02b-02) exposes
opaque `SealKey` and `SealedTruth<T>` whose `mint` and `open` are `pub(in crate::arena)`. See
[`arena/CONTRACT.md`](src/arena/CONTRACT.md) for the compile_fail doctests, positive twins,
same-seed intrusion tests, wire non-leak tests, and the ADR-GYM-04 process-boundary caveat.

### M0 sealer binary, peer credentials, `FMT-MILLKEY-1`, and `CELL-GYM` Custom record kinds (BD-080..085)

- `fforest-gym::peer` (layer E): wraps `fforest-runtime`'s safe OS credential boundary
  (`own_uid`, `peer_uid`, `role_required` emitting `FFOREST-REF-330`, exit 7) with
  `#![forbid(unsafe_code)]`.
- `fforest-gym::millkey` (layer E): owns `FMT-MILLKEY-1` (`MillScope`, `scope_digest` under
  `FMT-MILLKEY-1/scope`, `derive_rank_key` under `FMT-MILLKEY-1/rank`, P-8 canonical encode/decode,
  and creation-time mode `0400` custody writer `write_custody`).
- `fforest-gym::arena` (`layout`, `crypto`, `toy`, `protocol`, `probe`, layer E) and the
  `fforest-sealer` binary (`src/bin/fforest-sealer.rs`, layer E): implement §27.7 socket calls
  `0` estimate, `1` commit, `2` receipt, `3` status, and `4` `mill_key` (`fforest-mirror` only),
  `campaign open|close` administration, `CELL-GYM` (`LedgerCell(7)`) mode `0600` persistence,
  in-service sealed replay (`219/8` redacted on divergence), P1–P5 separation probe (`618/7`
  when absent, `NonDecisionReason::Unsealed` score labelling), and the BD-085 toy deterministic
  world (`toy-bitwise-kernel`) with four 64-hex planted canaries (seed, world, scratch, canary file).
- **`CELL-GYM` `RecordKind::Custom(u16)` numbers** (never reused; `B3D-WP-02b-06(d)`, `B3D-WP-02b-14`):
  - `Custom(701)`: sealer-private campaign record (contract digest, `principals_digest`, open/closed state, and optional `WedgeForest` workload commitment).
  - `Custom(702)`: single-batch durable quote consumption (`(peer_uid, QuoteId)`) + `TranscriptEntry::Admitted` + optional opaque workload commitment.
  - `Custom(703)`: campaign transcript events (`Opened`, `Finalized`, `Closed`) + in-service sealed replay verdict + post-admission quarantine/reconciliation evidence.
- `fforest-gym::arena::workload` (layer E, `ff-wp-10-o5t.16`): binds executor-confirmed workload identity (`WorkloadKind` `ToyM0` vs `WedgeForest`, world name, growth family, campaign, ordinal, authorized build & sealer key, landbase, task & pre-cut history, policy, procedure, stream coordinates, ordered `BL-0..BL-7` baseline slate with multiplicities, and eval config) into an opaque `WorkloadCommitment` (`FMT-CREQ-1/workload`) independently reconstructed at the execution boundary from loaded components. Real sealed forest stepping runs `env::AnnualEnvironment` and `baselines::solve_micro_basket` inside `arena` with hidden realizations sealed in `SealedTruth<ForestWorldTruth>`, reconciles exact arm multisets (`reconcile_arm_slate`), measures `core_us`/`blocked_us`/`replay_us` via `fforest_runtime::wall_clock()`, refuses pre-close details with `610/6`, preserves spend and quarantines post-admission defects without auto-retry, and recovers consumed quotes and closed transcripts across service restarts.

### Typed action projection

wire::TierAction represents Stand, Sell, Reserve, Measure and Abstain
intents. Supported Stand actions use the §15.4 fields: SitePrep, Plant,
Herbicide, Fertilize, Thin, Prune, Defer(Age/Date), FinalHarvest, Regenerate
and Retain. SpeciesCode is a data-only FIA integer tag in this supplied
projection, pending the planned common S0 FIA DTO.

Sell supports LumpSumStanding, PayAsCut, Delivered, Auction, Negotiated,
LongTermSupply and CostPlusProposed. Reserve uses the existing S0
ProductClass and exact quantity; action feasibility and product qualification
are downstream responsibilities.
Reserve does not infer a product-to-quantity-basis contract; the execution
boundary must admit that exact binding, including mass or log-scale bases
when applicable.

Emit arguments follow field declaration order. IDs, codes and enum tags
are Scalar::Id; integer numeric fields and vector lengths are integral
Scalar::Ratio. A vector is a literal length followed by its items; an
Option is a literal Bool presence flag followed by its value when present.
Enum tags, vector lengths and Option-presence flags must be literal nodes
so action shape and arity are checked before execution. Value fields can be
dynamic expressions. Dates use canonical ForestTime microsecond text in Id.
Age windows, integer field ranges, repeated stands and nonpositive reservation
quantities are checked before publishing a batch. Unsupported Observed and
PriceBand defer triggers refuse 612 pending their observation/interval
contracts; there is no generic action escape hatch.

### Identities and public boundaries

The authoritative FMT-POLICY-1 versioned binary format, .pol parser, policy
registration, CAS publication and GATE-GYM-KA-01 freeze are not implemented
by this slice. Their existing format contracts are unchanged.

Checked supplied inputs use FFOREST-SUPPLIED-POLICY-1 over their P-8
projection. Context definitions and interpreter identity are included.
The planned interpreter identity uses the two little-endian u16 version
fields under FMT-POLICY-1/interpreter; state schemas use the P-8 list of
slot kinds under FMT-POLICY-1/state-schema.

The runtime state digest additionally binds policy identity, slots and last
epoch. Decision identity uses FFOREST-SUPPLIED-POLICY-1/decision and binds
the policy, time, rung, opening/closing state digests, canonical actor
observations and claim references, all per-tier visit counts, handled
refusals and emitted declaration-order arguments. None is a certificate,
registered policy, ledger event, calibrated claim or permission grant.

### Convergence to authoritative formats

- **Existing pure kernels:** `policy` (`CheckedPolicy`, `PolicyError`), `env`
  (`AnnualEnvironment`, `ControllerFailure`, `EnvInitError`, `StepError`), and `score`
  (`episode`, `bounded`), alongside M0 authoritative slices `wire` (`BD-865`) and `arena::seal`
  (`BD-084`).
- **Frozen legacy `FFOREST-SUPPLIED-*` domains (16, ratcheted by `xtask check-formats`):**
  `FFOREST-SUPPLIED-ENV-1/{action,binding,checkpoint,plant-by,seed,state,step,trace}`,
  `FFOREST-SUPPLIED-OPERATING-CASH-1/{action-expense,carry-expense,endpoint,expenses,report}`,
  and `FFOREST-SUPPLIED-POLICY-1{,/decision,/state}`.
- **Target authoritative B3 formats & beads:** `FMT-POLICY-1`, `FMT-GYMTRACE-1`, and
  `FMT-WORLDSPEC-1` (`BD-230..249`; refusal block `601..629`).
- **Refusal adapters:** `PolicyError::to_refusal`, `ControllerFailure::to_refusal`,
  `EnvInitError::to_refusal`, and `StepError::to_refusal` emit owned S0 `Refusal` envelopes
  directly once a target `601..629` code is promoted to owned, and deterministically emit an owned
  M0 fallback code carrying `refNNN` in the locator prior to M2 promotion (never exit 1).
- **Ratchet rule:** Legacy `FFOREST-SUPPLIED-*` domains may only retire as WP-07 B3 codecs land;
  no new `FFOREST-SUPPLIED-*` domain is permitted.

## Invariants and guards

### Deterministic evaluation and transactions

- Operands name strictly earlier nodes. Every node, including unreachable
  nodes, is checked. Scalar types retain money unit/basis and quantity unit;
  every quantity unit has one explicit admitted measurand/basis binding.
  Cmp, Add, and Sub require identical scalar coordinates; addition and
  subtraction require numeric kinds. Mul is Ratio times numeric; Div is
  numeric divided by Ratio, or identical numeric coordinates yielding Ratio.
- Select is lazy. Its untaken branch does not read observations, evaluate
  arithmetic, stage effects or consume runtime visits. And and Or are
  eager in this supplied semantics version.
- Values and decoded effect intents are memoized once per epoch. Every
  actual tree-expanded visit is nevertheless charged, including repeated
  visits to a shared DAG node and all hook execution. Memoization never
  discounts the evaluation budget.
- Explicit tier ordering is Company, Ownership, Stand, independent of enum
  declaration order. Writes take effect after an entry succeeds, in node
  index order. A distinct State node first read in a later tier sees those
  writes; an already evaluated shared State node retains its memoized value.
  An effect node commits at most once in the complete epoch.
- A refusal discards that entry's pending actions and writes before invoking
  a declared hook. A hook may reuse a memoized intent whose earlier staging
  was discarded. Missing hooks return UnsupportedAction(code); cycles
  and exhausted work return ineligible 624.
- The entire decision runs against a cloned private state. A failure in the
  last tier, arithmetic, hook, state bound or receipt encoding publishes no
  partial batch and leaves the caller's complete state and epoch unchanged.
  A successful decision swaps the state exactly once.
- This supplied API accepts one complete decision per distinct ForestTime;
  duplicate and reordered times refuse with unchanged state. The caller must
  supply all due tiers in that call. The annual environment supplies exactly
  one such decision per opening boundary. Same-date event/phase multiplexing
  and full DecisionEpoch ordering are separate work.

### Exact arithmetic and limits

No arithmetic uses floating point or an implicit conversion. S0 exact values
retain admitted quantity bases; money retains the immutable accounting-unit
version, scale and economic basis. Ratio scaling of quantity can add exact
decimal places, preserving at least the input's declared scale; a fraction
with a denominator other than powers of two and five refuses. Money scaling
must produce integral minor units. Overflow, zero divisors and results needing
rounding refuse 612 instead of approximating.

The plan ceilings are 4,096 stored DAG nodes and tree-expanded nodes per
entry, depth 64, 16,384 runtime visits per epoch per tier (hooks included),
and 65,536 canonical bytes of BoundedState. Declarations may lower these
ceilings. The state's own max_bytes can tighten its bound. Exact multiword
arithmetic has a fixed additional work ceiling of 2^24 per complete epoch.

The supplied boundary also bounds stored operand edges at 65,536, channels
at 4,096, quantity bindings at 256, aggregate domain axes/code entries at
4,096, scalar/identifier text at 1,024 bytes, and encoded program bytes at
4 MiB. Child lists are bounded before copying, including unreachable nodes.
State kind/schema checks and the canonical state-byte limit are rechecked
before any successful state transition becomes visible.

## Refusals

The returned PolicyError carries a registered, non-retired RefusalCode reference.
It does not construct a completed S0 Refusal envelope; gym teaching/driver
catalogue rows remain separate. Refuse and hook codes are validated against
the registered-code reader, including codes not yet owned by that envelope.

612 covers malformed DAGs, incompatible kinds/coordinates, action shapes,
checked arithmetic, wrong artifact state, duplicate/reordered epochs and
unknown/duplicate frame channels. 601 covers hidden channel access. 108
covers availability lookahead. Domain/missing observations invoke 605 or a
matching predeclared hook. Resource failures use 624.

tests/policy.rs exercises lazy arithmetic, exact numeric and financial
coordinates, actor projections, domains, all supported action families,
expanded work accounting, hook rollback/reuse/cycles, tier ordering,
same-date retry refusal, one-shot state, final-tier rollback, identity
binding and state byte ceilings. examples/policy_probe.rs demonstrates a
threshold decision that emits one FinalHarvest intent and remembers it.
Execution results belong to the test run, not to these source declarations.

## No claims

Passing the tests under tests/ (policy, annual_env, bounded_comparison,
discounted_enclosure, episode_cash) shows only that these supplied kernels
behave as specified on supplied inputs. It does not show that a supplied claim, schedule, reservation, feasibility
result or authority is true (the driver admits those); a sealed environment,
process isolation or non-leak proof; the authoritative FMT-POLICY-1 or
FMT-GYMTRACE-1 formats, policy registration or the GATE-GYM-KA-01 freeze;
calibrated growth or WorldSpec production; or a full owner-value score.
Receipts, digests and trace roots are not certificates, registered policies,
ledger events or permission grants.

## Stack, lifts and analogues

Uses `fforest-core`, `fforest-claim`, `fforest-growth`, `fforest-market`, `fforest-ledger`, and
`fforest-runtime` by path (layer E modules only reach S1 `fforest-ledger` and `fforest-runtime`;
K4 modules remain pure); no external franken-stack crate directly, and no lift or analogue row.

## Verbs and gates

The `fforest-sealer` binary serves host-local sealer administration and socket execution (`serve`,
`campaign open|close`, `check-layout`, `client`, `millkey-fixture`), and `fforest ledger replay
--campaign` queries `status` through `SealerClient`. Library entry points: `wire` M0 sealer socket
codecs/frames (BD-865), `peer`, `millkey`, `arena::{layout,probe,protocol,seal,toy}`, `policy::check`,
`CheckedPolicy::bind`/`decide`, `env::AnnualEnvironment`, `score` `bounded-mean-1`, and
`score::episode`; examples `wire_probe`, `policy_probe`, `annual_policy`,
`bounded_comparison_probe`, and `episode_cash`. `GATE-SEAL-01` (`registries/attacks.toml`,
`xtask check-seal`) and `GATE-GYM-*` rows of `registries/gates.toml` measure it.

### `GATE-CAL` sealed challenge conditions (`BD-882`)

Pure K4 `r#gen::cal_challenges` applies frozen `FMT-CALPLAN-1` legs (`Mortality`, `HaulShock`,
`MillClosure`) from period 13 through 24, computes exact `MortalityVolume` and `Stumpage` targets
with `cal_two_mill_kat.json`, and seals realized targets behind `FFOREST-REF-601` (exit 7).
Exercised via `fforest-gym --lib cal_challenges::tests`, `cal_challenges_probe`, and
`e2e/cal_challenges.sh`.

## Split or retirement

At M2 the arena boundary splits (§31.4); its contract moves with the parts.
