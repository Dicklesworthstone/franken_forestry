# fforest-claim contract

Status: partial implementation (§0.4), not a frozen WP-01 API. Determinism: exact integer/rational arithmetic and canonical DTO bytes in the implemented kernels.

## Purpose, layer, closure and unlock

Owns (§31.4 atlas): claims, evidence-class composition, knowledge states, negative evidence and no-laundering rules.
Layer: K0 epistemic/data (§31.5). Closure: main. Unlocked at M0. The crate depends only on `fforest-core` and std;
the kernels read no ledger, clock, files, network, environment or randomness.

## Ownership and exclusions

Implemented portions of BD-042/043/044/045/046/047/048:

- `claim` (`Claim`, `ClaimDraft`, `TransformCap`, `EpistemicStatus`), `claim::card` (`ClaimCard`),
  `claim::codec` (`FMT-CLAIM-2`, `FMT-CLAIM-1`, `DecodedClaim`, `LegacyClaimV1`, `LegacyRepresentationV1`,
  `DescriptiveInterval`, `encode_v2`, `decode`, `decode_with_table`, `decode_verified`, `encode_v1`,
  `claim_id_v2`, `claim_id_v1`, `cas_edges_root`), and `uu` (`UuTerm`, data-only): immutable content-addressed
  claims with constructor-only NL-2 `evidence` and `enclosure_certified` mark, canonical binary codecs,
  read-only legacy v1 preservation, and crate-private card assembly (BD-044).
- `uu` (`UuTerm`, `RefClassRow`, `UuFloorRow`, `RefClassRegistry`, `FloorTable`, `catch_all_debit`,
  `refclass_list_json`, `refclass_show_json`) and `guards::uu` (`DecisionUse`, `check_uu`, `check_uu_with_verbs`):
  all checks on `UuTerm` (declared data-only by BD-044) and `FlipMargin`/`FlipBound`/`NotStated` (declared in S0
  `fforest-core::units` by BD-042), FMT-REFCLASS-1 `registries/refclass.toml` loaders, exact §10.6 catch-all floor
  debit arithmetic, OPEN-CLAIM-2 fail-closed seedless mode, and the G-UU guard raising FFOREST-REF-490 (BD-048).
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
- `measurand`: explicit family transitions, scoped causal identification, canonical study records and exact matched-pair effect arithmetic.
- `absence`: A0–A4 classification for an already split footprint; exact negative-survey Bayes updates; explicit
  repeat-visit joint laws; occupancy transitions/bounds; separate clearance sensitivity, coverage and expiry checks.

Full `Color` assessment composition (`FMT-ASSESS-1`, capability-backed `ClaimCard::render`), BD-050's complete
NL-1…NL-14 `derive` engine, ledger-backed provenance storage, authority signatures and geometric atom generation
remain pending. `StateAssessment` is explicitly a narrower projection, not a substitute for full `ClaimAssessment`.
The standalone family-transform and causal-identification checks are implemented; their integration into
BD-050's `derive` engine remains pending.

## Public types and formats

### Immutable claims and FMT-CLAIM-1 / FMT-CLAIM-2 codecs (BD-044)

`Claim` carries all 22 §7.4 fields with `evidence` and `enclosure_certified` private (read-only accessors,
no `&mut self` methods, no setters, no `with_*` builders). `Claim::new(draft: ClaimDraft, inputs: &[&Claim],
cap: TransformCap)` is the only constructor: it verifies `cap.transform() == draft.provenance.transform()`,
authenticates the complete edge roster (inline ≤ 64 or CAS-spilled ≥ 65 via `provenance_spill`), sets
`evidence` from NL-2 (`meet(meet_all(Value|Selection inputs), cap.ceiling)` or `cap.ceiling` for leaves;
Audit edges do not affect class), copies `enclosure_certified` from `cap` (B3D-WP-01a-70), validates
representation units and sub-DTOs, and computes `id = claim_id_v2(&body)`. `TransformCap::assertion(transform)`
is the only public mint (`Assertion`, `enclosure_certified = false`). `Claim::verify` and `codec::encode_v2`
re-derive `ClaimId` over the canonical body and refuse 218 on any local field mutation.

`FMT-CLAIM-2` (`b"FFCLM\0\x02\x00"` + 21 non-`id` fields in exact §7.4 DTO order) uses fixed-width LE integers,
16-byte LE two's-complement `i128`, `u8` 0/1 `bool`, `u32le` counts checked against remaining bytes before
allocation, declaration-order `u8` tags for enums and `Option` (`level` always carries an explicit presence
tag), IEEE-754 binary64 LE bits (refusing NaN/±inf, writing `-0.0` as `+0.0`, refusing `-0.0` bits on decode),
`ExactQty` (`i128` + `u8` + `u32le`), FMT-ANCHOR-1 bytes for `Replay` anchors without linking `fforest-ledger`,
and `enclosure_certified` (`u8` 0/1) immediately after `evidence` so `ClaimId` (`BLAKE3 derive_key("FMT-CLAIM-2")`)
covers it. `FMT-CLAIM-1` (`b"FFCLM\0\x01\x00"`) omits `enclosure_certified` and carries untyped
`DescriptiveInterval` (`lo`, `hi` in claim unit) with no conversion to `ClaimInterval`; `decode`/`decode_with_table`
returns `DecodedClaim::V1(LegacyClaimV1)` keeping the `FMT-CLAIM-1` id and byte-identical `encode_v1` output.
`codec::cas_edges_root` calls S0 `fforest_core::cas::root` over canonical sorted unique 33-byte edge records.

`ClaimCard` has private fields and a crate-private assembler `ClaimCard::assemble(&Claim, KnowledgeState)`
(B3D-WP-01a-56); `range` is `Some` exclusively for `Representation::Interval` and preserves target, kind,
scope, one-sided ends and level verbatim. `uu::UuTerm`, `MeasurandFamily`, `AbsenceClass`, `KnowledgeState`,
`CalibrationFlag` and `NotCalibReason` expose their declaration-order FMT-CLAIM-2 tags data-only here
(B3D-WP-01a-40, -47).

### Unknown-unknown terms, FMT-REFCLASS-1 and G-UU (BD-048)

`uu` owns every check on `UuTerm` (declared data-only by BD-044) and on the S0 `NotStated`/`FlipMargin`/`FlipBound`
types (declared in `fforest-core::units` by BD-042; `NotStated` is zero-sized with no numeric conversion and P-8
form `{}`). `RefClassRow` and `UuFloorRow` define the FMT-REFCLASS-1 registry (`registries/refclass.toml`), parsed
through S0 `fforest-core::registry` (§30.6 TOML subset; outside-subset syntax refuses `527`). `RefClassRegistry::load`
and `FloorTable::load` validate the whole file atomically: `RefClassRow.eps` in `(0, 1)` canonical lowest-terms
`Ratio`, `error_q` as three finite single-unit non-decreasing canonical `ExactQty` strings, unique `id`, and
`UuFloorRow.h_min` in `[1/20, 1)` keyed by `MeasurandFamily` tag (`1/20` default when absent); any malformed row
refuses `218` and loads nothing. `catch_all_debit(h0, h_min)` computes `(h0 + h_min)/2` in exact rationals and
refuses `490` if below `h_min`. `guards::uu::check_uu` enforces INV-CLAIM-2 and G-UU over the five §7.4
`DecisionUse` consumers (`DecisionCard`, `PlanCertificate`, `EffectReceipt`, `Gate`, `RenderDecisionGrade`),
raising `FFOREST-REF-490` (exit 3) for missing/multiple terms, unregistered `RefClassId`, narrower `eps`, `h0` below
family floor or `>= 1`, `FlipMargin.decision` mismatch, or non-`FlipMargin` terms in OPEN-CLAIM-2 seedless mode
(`registries/refclass.toml` ships seedless at M0). `refclass_list_json` and `refclass_show_json` serve the future
BD-051 `claim refclass` verbs (`110`, exit 2 on unknown id).

### Computed `ClaimAssessment`, `FMT-ASSESS-1`, colour and calibration (BD-045)

`claim::assess` owns the dated `ClaimAssessment` (`claim`, `as_of`, `anchor`, `policy`, `color`, `state`,
`calibration`, `authority`; INV-CLAIM-3, ADR-CLAIM-07). `assess(claim, at, inputs, ev)` is the sole public
constructor; `ClaimAssessment` exposes getters only, canonical `p8_bytes()` (`FMT-ASSESS-1` P-8 JSON v1),
and `digest()` (`BLAKE3 derive_key("FMT-ASSESS-1")`), with no public decoder or mutable setters.
`CalibrationEvidence` (6 `CalibEvidenceKind` variants) and `VerifiedHumanAct` carry private fields and a
single capability-gated public constructor `::verified(..)` restricted by `xtask check-caps` to
`fforest-ledger`/`fforest-verify` and `fforest-ledger::humanact` (B3D-WP-01a-49). `StateFacts` carries the
caller-supplied non-calibration facts (`RowState`, `applicable`, `expires`, `landbase`, `source_revised`,
`conflicted`, `straddles`) with deliberately no `Default` (B3D-WP-01a-71).

Leaf colour follows B3D-WP-01a-50/70 (`Validated` on a scope-matched unsuspended `WithinToleranceCert`
with certificate digest, else `Verified` on exact/closed-`Enclosure` representations when
`claim.enclosure_certified()` is true, else `Estimated` with the measurand's `MethodEditionId` and `Closed`
dispersion). `claim::color::{compose, compose_all, rank}` enforce NL-1 (`Verified > Validated > Estimated`,
regime box intersection over union of axes, sorted deduplicated `FMT-ASSESS-1/color-dataset` digest, empty
intersection degrading to unbounded `Estimated{"composed", None}`). Nine-state derivation enforces
`Redacted > NotApplicable > NotObservable > Stale > Conflicted > Indeterminate > Unknown > Estimated > Known`
across `RowState`, `LabelTier::Mnpi`, `AbsenceClass`, `FuzzedPoint`, inclusive expiry (`expires <= as_of`),
landbase supersession, source revision, ADR-CLAIM-09 conflict, sign straddle / unbounded `FlipMargin`, and
NL-5 input conjunction. Calibration flags derive solely from `CalibrationEvidence`: `Hindcast` yields only
`HindcastOnly` and never `WithinTolerance` (NL-12); same-scope `DriftAlarm` suspends `WithinTolerance` and
`Validated` colour (INV-FCST-7); unbound/hand-entered scores refuse `FFOREST-REF-232` (exit 3; NL-8);
`Authority` derives solely from `VerifiedHumanAct` without changing evidence class or colour (NL-3).
`ClaimCard::render(&Claim, &ClaimAssessment)` is the sole public card builder (B3D-WP-01a-56), keeping
`range` exclusively for `Representation::Interval`. Frozen goldens live under `tests/golden/assessment/`
with `SHA256SUMS`; `e2e/wp01_assessment.sh` exercises the library probe and capability scenarios.

`claim::color::compose_all` projects supplied `Color` DTOs without minting an assessment. Estimated
absorbs and discards unsupported output dispersion. Validated inputs intersect every regime axis;
a disjoint domain degrades to Estimated, and conflicting units refuse even if an earlier pair is
disjoint. The sorted unique direct-input dataset roster is retained separately and hashed once under
FMT-ASSESS-1/color-dataset. Pairwise folds must not substitute intermediate hashes for source datasets.
An all-Verified composition requires an explicit transform output enclosure; input interval hulls
cannot establish that enclosure. Tests cover exact endpoints, codes, unit conflicts, malformed labels,
source ordering, duplicate datasets and exhaustive small-roster rank/permutation laws.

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

### Change-of-support table (BD-043)

| From → to | Lawful when | Result (code if refused) |
|---|---|---|
| Units → union | Disjoint atoms, same time/basis; extensive sum, intensive weights | class ≤ inputs |
| Stand → cells | Registered conserving `DisaggregationRule` (OPEN-SUP-1) | meet(input, rule); else 102 |
| Plots → stand | Design- or model-based estimator with variance | `Derived`; model ≤ model (NL-13) |
| `FuzzedPoint` < coarse | Never | 120 |
| FIA plot ↔ imagery/lidar/pixel/parcel | Never | P5B 252 (exit 7), never 120 |
| FIA trees across EVALIDs / no EVALID | Never | P5B 257, never 102 |
| Stand quantiles → ownership quantile | Never; joint draws on r only | §21 (FFOREST-REF-123), raised here at K0 |
| Landbase A → B | Amendment map proving unchanged support/measurand, else re-estimate | ≤ inputs; 119 without map |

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

### Measurand families and causal studies (BD-046 partial)

`measurand::change_family` checks the exact NL-9 table. World/Contract inputs can render to a named
Contract rule; cards preserve family; checked causal admission permits World to PopulationEffect;
World/ModelContrast inputs can enter the named Counterfactual or ModelContrast branch. Other changes,
including changes back into World, refuse 113. `check_mix` reuses directional method-edition mappings
and returns their card reference without executing a conversion. It checks kind and basis independently.
No operation treats a renderer, card or branch DTO as proof of its registration or source authority.

`check_construction` checks supplied family, support, world and class facts. Sealed support requires Sim
and the same committed family. A nonsealed individual Counterfactual admits only Elicited, Assumed or
Assertion, with NeverObserved calibration. ModelContrast is at most Derived on sealed support and
ModelledCalibrated otherwise; the latter is a ceiling and grants no calibration. PopulationEffect needs
an admission for that exact causal record and cannot exceed its design ceiling. Contract inheritance
pairs each class with its calibration roster and uses the existing evidence and calibration meets.
The eventual immutable Claim constructor must still bind all inputs, UU terms, geometry and provenance.

`CausalEvidence` is immutable FMT-CAUSAL-1: exact P-8 named-field bytes, domain-separated BLAKE3 identity,
strict enum forms and interval-kind preservation. Its uncertainty must name the study's population and
horizon. Encoding/decoding validates structural data; an unidentified study remains readable without
becoming an admitted effect. `causal::admit` refuses 104 for unidentified designs, observational assignment
claiming randomization, unmodelled interference, within-cluster interference with individual assignment,
missing or mismatched overlap/transport results, and Partial identification carrying a sampling interval.
Randomized designs have a Derived ceiling; other admitted designs have a ModelledUncalibrated ceiling.
Overlap and transport facts are supplied and verified upstream; this kernel compares their identities.
It retains source and requested populations separately and does not manufacture transported intervals.

A causal family transform consumes the private `CausalAdmission` result, not a raw record digest.
Its matched-pair estimator requires randomized matched blocks, Randomization identification and absent
or within-cluster interference. Transported targets and exposure mappings need their own estimator.
The arithmetic consumes `ExactValue` pairs, checks complete admitted unit definitions and bases, and
preserves exact rational intermediates with the shared work budget. It returns `MeasuredQty`, whose
explicit decimal export performs the only rounding. Log-scale and nominal lumber inputs need richer
context and remain refused. No method invents variance estimators, confidence bounds, observation
provenance or an observed individual missing potential outcome.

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
Interval construction exposes typed shape errors (`ClaimShapeError` / `IntervalError`), rendering 218/exit 8
at decode boundaries and 110/exit 2 at verb-argument boundaries. A consumer must request the interval's exact
kind: a Confidence interval cannot satisfy a Prediction request. FMT-CLAIM-1/2 decoding refuses FFOREST-REF-218
(exit 8) for magic/version mismatch, id mismatch, local mutation, truncation, trailing bytes, unknown/ambiguous
tags, count-bombs exceeding remaining input, non-finite floats, `-0.0` bit patterns, unreduced ratios, and
unsorted or duplicate sets/edges. `Claim::new` refuses 110 (exit 2) for mismatched `TransformCap`, inputs not
in provenance edges, missing Value/Selection inputs, mixed/missing spill payloads, and unit/shape mismatches.
G-UU (`guards::uu::check_uu`, `catch_all_debit`) refuses FFOREST-REF-490 (exit 3) for unbudgeted or inadmissible
unknown-unknown terms (`fix_cmd = fforest claim refclass list` for unregistered `RefClassId` when the verb row is
registered, else null with `requires_input` naming `<term_author>`); FMT-REFCLASS-1 loads refuse FFOREST-REF-527
(exit 8) outside the §30.6 TOML subset and FFOREST-REF-218 (exit 8) on malformed rows; `refclass_show_json` refuses
FFOREST-REF-110 (exit 2) on unknown `RefClassId`.

## No claims

No claim of M0 completion, a closed bead, GATE-CLAIM-01, a measured forest stock, calibration, absence in unsurveyed
space, biological transition validity, legal clearance, or complete provenance/authority enforcement. Describing
a distribution does not make it an admitted forecast law; zero-scale continuous DTOs still require future refusal
239 at forecast registration. Raw calibration flags do not mint verified forecast evidence.

## Stack, lifts and analogues

Own implementation of the evidence design analogue A-01 (registries/lifts.toml) where applicable; no fs-evidence lift.
No transcendental math is needed or invented. Core canonical JSON and domain-separated BLAKE3 provide DTO identities.

## Verbs and gates

Runnable API demonstrations: `cargo run -p fforest-claim --example claim_probe` and
`cargo run -p fforest-claim --example claim_codec_probe` (pure stdin/stdout NDJSON probe; E2E driver
`bash e2e/wp01_claim_codec.sh`, goldens in `tests/golden/claim_codec/` with `SHA256SUMS`, mutated corpus in
`crates/fforest-claim/tests/fixtures/claim_codec/mutated/`) and
`cargo run -p fforest-claim --example uu_probe` (E2E driver `bash e2e/claim_uu.sh > target/e2e/claim_uu.ndjson`
over `tests/fixtures/uu/`).
Tests: `cargo test -p fforest-claim` and `cargo test -p fforest-core units::evidence`.
Evidence regression tests include all 81 representative meet pairs and all 729 triples, with distinct transferred
AOA identities, plus comparison and empty-fold behavior. The known-answer survey fixture gives 3/38 after a negative
and 5/19 after the stated colonization transition.
Expired clearance preserves the historical posterior. The future claim command cluster and gate records remain pending.

Validation surface: `cargo test -p fforest-claim measurand` and the crate's compile-fail doctests.
The known-answer matched outcomes (9,7) and (12,8) give exactly 3. Regression cases cover exhaustive
family-transform combinations, noncanonical study bytes, unsupported identification, scope mismatches,
intermediate values beyond i128, fractional means, mixed bases and exhausted arithmetic budgets.
Full FMT-CLAIM codecs, BranchSpec hashing, registered family verbs and BD-046's gate/e2e evidence remain pending.

`cargo run -p fforest-claim --example causal_probe` decodes the frozen matched-pair fixture, admits
its source-population design, computes `(9-7 + 12-8)/2 = 3` exactly, and demonstrates refusal 104
after changing the design to an unidentified observational study. Its stated confidence interval
comes from the fixture; the example does not estimate that interval from the two pairs.

## Split or retirement

No split planned through M4 (§31.4).
