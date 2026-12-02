# fforest-gym contract

Status: supplied policy decision kernel implemented (partial BD-234, §27.4).
The sealed environment, authoritative policy format and arena remain planned.

## Purpose, layer, closure and unlock

Owns (§31.4 atlas): sealed worlds, env, policies, baselines, scores, arena;
the future fforest-sealer bin uses a separate OS user (INV-P1).
The implemented wire and policy modules are pure K4. They depend only on
S0 fforest-core; they do not read files, clocks, environment variables,
network services, runtime state or sealed-world data. Closure: main.

## Supplied policy decision kernel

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

## Deterministic evaluation and transactions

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
  supply all due tiers in that call. The planned environment's same-date
  event/phase multiplexing and full DecisionEpoch ordering are separate work.

## Actor projection and domain

ChannelSpec declares a kind, access class and optional domain axis.
Only Actor channels may be read by a DAG or supplied in an ActorFrame.
Hidden channel metadata is neither inspected, copied nor hashed; only its
forbidden name/access class is retained. Unknown and duplicate frame channels
refuse. Every supplied observation carries a ClaimRef and available_at;
future-known observations refuse 108, even if the DAG would not read them.
Claim admission and any non-leak proof remain the driver's responsibility.

An absent observation or an observation with value None remains missing.
Reading either invokes refusal 605, never a manufactured zero. An untaken
branch can contain an unavailable observation without causing that read.
Every validity-box axis must bind uniquely to an actor channel with the same
measurand or code class. A point outside every box invokes the 605 hook.
An empty box is unconstrained; an empty list of boxes admits no point.

## Exact arithmetic and limits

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

## Typed action projection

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

## Identities and public boundaries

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

## Refusals and validation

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

## Split or retirement

At M2 the arena boundary splits (§31.4); its contract moves with the parts.
