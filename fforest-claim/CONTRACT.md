# fforest-claim contract

Status: partial implementation (§0.4), not a frozen WP-01 API. Determinism: exact integer/rational arithmetic and canonical DTO bytes in the implemented kernels.

## Purpose, layer, closure and unlock

Owns (§31.4 atlas): claims, evidence-class composition, knowledge states, negative evidence and no-laundering rules.
Layer: K0 epistemic/data (§31.5). Closure: main. Unlocked at M0. The crate depends only on `fforest-core` and std;
the kernels read no ledger, clock, files, network, environment or randomness.

## Ownership and exclusions

Implemented portions of BD-042/043/044/045/047:

- `claim::evidence`: the exact NL-2 meet, partial comparison, conversion ceiling and Value/Selection/Audit class projection.
- `claim::interval`: immutable typed interval regions, semantic-kind guards and strict P-8 DTO round trips.
- `claim::state`: dated immutable state projections, explicit state facts and NL-5 conjunction.
- `claim::color`: NL-1 composition over the full direct-input roster with retained source datasets.
- `claim::calibration`: the Contract-only meet of already checked calibration flags.
- `claim::representation`: all seven checked representation DTOs, contextual category membership,
  exact-unit checks and canonical P-8 round trips.
- `claim::provenance`: bounded direct-edge metadata, exact 33-byte records, CAS spill preparation
  and authenticated resolution of the complete direct input roster.
- `claim::support`: additivity/support admission, exact disjoint or overlap-merged atom coverage,
  checked coarse FIA support and directional landbase-amendment decisions.
- `claim::conservation`: exact admitted input/output balances and G-CONS residual diagnostics.
- `absence`: A0–A4 classification for an already split footprint; exact negative-survey Bayes updates; explicit
  repeat-visit joint laws; occupancy transitions/bounds; separate clearance sensitivity, coverage and expiry checks.

The full immutable `Claim`, FMT-CLAIM-1/2, `Color`, FMT-ASSESS-1 and capability-backed assessment construction
remain pending. `StateAssessment` is explicitly a narrower projection, not a substitute for those objects.
Measurand-family admission, geometric atom generation, family-transform admission, causal identification,
calibration verification, UU terms,
ledger-backed provenance storage, authority signatures and the complete NL-1…NL-14 derivation engine
are not implemented here.

## Public types and formats

`claim::color::compose_all` projects supplied `Color` DTOs without minting an assessment. Estimated
absorbs and discards unsupported output dispersion. Validated inputs intersect every regime axis;
a disjoint domain degrades to Estimated, and conflicting units refuse even if an earlier pair is
disjoint. The sorted unique direct-input dataset roster is retained separately and hashed once under
FMT-ASSESS-1/color-dataset. Pairwise folds must not substitute intermediate hashes for source datasets.
An all-Verified composition requires an explicit transform output enclosure; input interval hulls
cannot establish that enclosure. Tests cover exact endpoints, codes, unit conflicts, malformed labels,
source ordering, duplicate datasets and exhaustive small-roster rank/permutation laws. This is a
BD-045 library slice; authenticated leaf assessments and the complete Claim constructor remain pending.

`EvidenceClass` is re-exported from S0 `fforest_core::units`, which also owns checked `DistSpec` and `DecayLaw` DTOs.
No `Ord` or `PartialOrd` is defined for evidence classes; callers must use the explicit partial comparison/meet.
Different transferred AOA IDs meet at ModelledUncalibrated. Selection inputs cap evidence exactly like Value inputs;
Audit inputs do not affect evidence class. All-edge confidentiality/world joins belong to the future Claim constructor.

`ClaimInterval` preserves `IntervalEnds`, `IntervalKind`, level, target, population, horizon, conditioning, method
and `IntervalScope`. It has getters only. Closed endpoints are compared exactly at every i128 mantissa and u8 scale,
without floating arithmetic. Same raw unit IDs are required; unit/basis admission and checking against a containing
claim's quantity are separate responsibilities. One-sided endpoints remain one-sided. Probability-bearing regions
require a level in (0,1); enclosures and identified sets prohibit levels. The interval DTO follows §10.6 P-8 forms;
these standalone bytes are not a full FMT-CLAIM-2 artifact or a certified region.

`StateAssessment` freezes a ClaimId, time, Anchor, PolicyDigest and computed KnowledgeState. Every source fact must
be supplied explicitly; there is no default "good" assessment. Input state projections must share the same time,
anchor and policy. Constructing one neither verifies the referenced claim body nor grants calibration or authority.

`ObservationModel` binds q, false-positive rate f and an optional correlated-group digest. `OccupancyTransition`
binds closed probability intervals for colonization and extinction. Their strict P-8 bytes use the plan's
`FMT-SURVEYLIK-1/observation` and `/transition` hash domains. They are inputs, not admission capabilities.
The full FMT-SURVEYLIK-1 record awaits Support/SupportAtoms and calendar integration.

`claim::support::check` consumes caller-supplied `SupportAtoms` and optional `AmendmentProof` facts.
It admits matching temporal support, additivity, method, unit and basis identities, then proves
the exact integer-cm² atom union. Sum/Mean require disjoint atoms; Join can merge identical atoms
once. Conflicting areas, unknown coverage, duplicate source atoms, missing target coverage and
atoms outside the target all fail. `CheckedCoverage` retains the union, checked u64 area and
per-input areas; no area fraction redistributes a partial observation. WeightedMean records its
required WeightKind; only Area weights come from coverage. Numeric quantities, non-area weights,
population expansion factors and estimator variances are not invented by this admission API.

`FuzzedPoint` is an immutable checked payload retaining its admitted GridSpec: grid side must be
at least max(2,000 m, radius), and swapped plots require County support. Every operation rechecks
the retained definition and input-to-input resolution, so a broad target cannot authorize a
finer join. Evaluation mixing/missing EVALID uses 257; quantile arithmetic uses 103, and moving
marginal quantiles onto an aggregate target uses 123 with joint-realization recovery guidance.
Nominal FIA coordinates and plot identifiers stay outside this API. Stand-to-cell disaggregation
remains refused under the M0 default. Non-additive mix-rule metadata does not grant registration.

A different target Landbase requires a directional unchanged-support/measurand proof; an explicit
target cannot erase a named source Landbase to bypass later amendment checks. Unknown
or absent proof refuses 119, false returns an explicit ReEstimate outcome with no carried value,
and true permits subsequent coverage checks on the destination Landbase. The returned evidence
is an input ceiling, not a newly admitted Claim, estimator, conservation certificate or authority.

`check_conservation` computes sum(inputs) minus sum(outputs) in bounded exact rational arithmetic,
with no intermediate i128 narrowing or rounding. The absolute residual must be at most the explicit
nonnegative tolerance; equality passes. Every input/output must share the tolerance's complete
admitted unit definition and basis set, so reusing a numeric unit ID with another definition cannot
reinterpret a balance. `ConservationBalance` retains the exact residual, admitted tolerance and
term counts. It is arithmetic evidence, not physical eligibility or permission to post a transaction.
Generic log-scale and nominal lumber inputs remain refused because their richer metadata does not
fit this adapter. Work exhaustion, parameter errors and incompatible units remain typed failures.

An excessive residual returns 101/exit 8 with exact signed residual, original tolerance, bases and
unit definition in a typed canonical context. Decoding revalidates that the mismatch is real and
reconstructs the teaching text; changing the prose or making the residual satisfy tolerance refuses.
An explicitly requested owner-specific conservation code is never replaced by 101; incomplete
owner envelopes yield a configuration error. No owner-specific invariant is inferred from this guard.

`Representation` supports Closed, Ensemble, Quantiles, Interval, Category, Projected and Refused.
Quantile probabilities must be finite, strictly ascending and inside (0,1); values must be finite
and nondecreasing. `check_unit` checks explicit Dirac, interval and projected units against the
containing claim. `CodeClassTable` admits an explicit vocabulary; `CodeClass` has private fields
and requires membership at construction and decoding. There is no context-free category decoder
or numeric/ordinal conversion. The DTOs preserve interval purpose and scope and do not confer
forecast admission or a complete FMT-CLAIM identity.

`ProvenanceNode::from_edges` returns `PreparedProvenance` with metadata and any spill payload
together. Up to 64 sorted unique edges are inline; larger rosters use FMT-CAS-1 over exact records
of raw ClaimId bytes followed by the Value/Selection/Audit tag. Decoding metadata alone does not
authenticate a spilled roster. `resolve` checks the supplied CAS root, record lengths, tags, order,
uniqueness and storage threshold before returning `ResolvedProvenance`. Its complete roster keeps
Audit edges for future label/world joins; `class_inputs` selects Value and Selection edges for
the existing evidence meet. Resolving bytes does not verify the referenced claim bodies or grant
authority to derive a claim.

## Invariants and guards

Evidence never improves by combining a weaker Value or Selection input, or by applying a weaker transform/card.
Attestation is not an input to class composition. The Contract calibration meet retains each source record of
every common flag kind. Any alarm dominates positive flags; otherwise non-calibratable flags dominate. Empty
inputs imply Uncalibrated. This function does not transfer calibration to non-Contract derivations.

State precedence is Redacted > NotApplicable > NotObservable > Stale > Conflicted > Indeterminate > Unknown >
Estimated > Known. A conjunction retains the more restrictive state. Only Known and Estimated permit numeric
rendering. Expiry is inclusive (`expires <= as_of`). A new assessment cannot mutate an earlier one.

Negative evidence follows the A0–A4 distinction: A0/A1 is NotObservable, A2 Estimated, A3 Known, A4 Unknown.
Classification is per caller-split footprint; it cannot extend a partial survey to an unsurveyed remainder.
An A1 model provides no admitted negative likelihood. Zero-likelihood observations are errors, never zero occupancy.
Bayes updates include false positives and use exact rational odds with cross-cancellation before multiplication.
Tagged repeat groups require one explicit joint-law row and identical q/f across their visits. PerfectDependence
counts one visit; Independent multiplies visit likelihoods. No joint law is inferred from repeated rows.

Historical occupancy and present occupancy stay separate. Missing transition evidence yields [0,1] current bounds.
Explicit transitions use p(1−extinction)+(1−p)colonization; interval extrema give the enclosing bounds. Bounded
arithmetic refuses unrepresentable intermediates/results instead of approximating or saturating them.

Clearance accepts only a completed negative survey in the caller-checked extent/season, with q >= q_min,
positive surveyed coverage >= min_coverage and at < expiry. Default q_min is exactly 1/2; required coverage
has no default. Area fractions use integer cm² and exact comparison. The calendar must derive the supplied expiry;
DecayLaw is metadata and does not decay historical likelihood. Correlated-survey clearance remains refused until
admitted joint-law/spatial integration exists. A successful projection is not an independent verification of geometry.

## Refusals

Survey failures expose typed `AbsenceError` with FFOREST-REF-122, including unsupported or missing joint laws,
bad scope, insufficient sensitivity/coverage, impossible observations, expiry and arithmetic overflow. The future
driver builds the full catalogue-backed envelope; no synthetic success is returned for a failed calculation.
Interval construction exposes typed shape errors; decoding errors use canonical refusal 218. A consumer must
request the interval's exact kind: a Confidence interval cannot satisfy a Prediction request.

## No claims

No claim of M0 completion, a closed bead, GATE-CLAIM-01, a measured forest stock, calibration, absence in unsurveyed
space, biological transition validity, legal clearance, or complete provenance/authority enforcement. Describing
a distribution does not make it an admitted forecast law; zero-scale continuous DTOs still require future refusal
239 at forecast registration. Raw calibration flags do not mint verified forecast evidence.

## Stack, lifts and analogues

Own implementation of the evidence design analogue A-01 (registries/lifts.toml) where applicable; no fs-evidence lift.
No transcendental math is needed or invented. Core canonical JSON and domain-separated BLAKE3 provide DTO identities.

## Verbs and gates

Runnable API demonstration: `cargo run -p fforest-claim --example claim_probe`.
Tests: `cargo test -p fforest-claim` and `cargo test -p fforest-core units::evidence`.
Evidence regression tests include all 81 representative meet pairs and all 729 triples, with distinct transferred
AOA identities, plus comparison and empty-fold behavior. The known-answer survey fixture gives 3/38 after a negative
and 5/19 after the stated colonization transition.
Expired clearance preserves the historical posterior. The future claim command cluster and gate records remain pending.

## Split or retirement

No split planned through M4 (§31.4).
