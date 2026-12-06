# fforest-claim contract

Status: partial implementation (§0.4), not a frozen WP-01 API. Determinism: exact integer/rational arithmetic and canonical DTO bytes in the implemented kernels.

## Purpose, layer, closure and unlock

Owns (§31.4 atlas): claims, evidence-class composition, knowledge states, negative evidence and no-laundering rules.
Layer: K0 epistemic/data (§31.5). Closure: main. Unlocked at M0. The crate depends only on `fforest-core` and std;
the kernels read no ledger, clock, files, network, environment or randomness.

## Ownership and exclusions

Implemented portions of BD-042/043/044/045/046/047/048/049/050:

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
- `units_json` (BD-049): the six pure K0 canonical P-8 JSON read functions (`units_show_json`, `units_cards_json`,
  `units_money_show_json`, `units_money_rate_show_json`, `units_time_show_json`, `units_calendar_show_json`)
  backing the M0 `units` read verbs registered in `registries/verbs.toml`.
- `derive` and `claim::map` (BD-050): the single §7.5 NL-1…NL-14 derivation engine (`derive`, `DeriveInput`,
  `DeriveSpec`, `VerbScope`, `DesignKind`, `TransformKind`, `IdentificationFallback`, `Transform`,
  `AssessmentContext`, `Derived`, `check_world_join`, `check_ensemble_join`) and §8.4 Claim-level conversion
  card mapping (`map`, `map_registered`, `map_request`, `map_edition`, `map_with_context`, `units_map_json`,
  `units_map_request_json`, `MapOutcome`, `MapRequest`) routed strictly through `derive` over BD-049's
  `apply_card` / `apply_card_interval`.
- `guards::read`, `claim::guard`, and `read` (BD-051): G-EXEC, G-AOA, G-WORLD, G-DISC, ADR-CLAIM-05 source
  independence (`236`), ADR-CLAIM-09 joint difference (`215`), and the six K0 M0 `claim *` P-8 JSON reads.
- `envelope_summary` (BD-052): §11.4 `EpistemicFold`, sole owner of zero-sized `NoClaimFlags`, `DISCLAIMER`,
  G-ENV-1 (`233`, quarantined), and G-NOCLAIM-1 (`491`) over `registries/noclaim_allowlist.toml`.
- `robust` (BD-654): §7.4 ADR-CLAIM-10 decision-specific contrast proof (`DecisionRobustness`, `FMT-ROBUST-1`),
  provenance-bound affine normalization, exact rational box/cover/finite joint bounding, provenance retention
  through `derive`, and independent verification (`verify_robustness`, `verify_robustness_bytes`).

Ledger-backed provenance storage, authority signatures and geometric atom generation remain pending.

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

### Negative evidence, `AbsenceClass` A0–A4, `FMT-SURVEYLIK-1` and G-ABS (BD-047)

| Class | Enters likelihood as | State | Example |
|---|---|---|---|
| `A0` Not looked | Nothing | `NotObservable` | Outside 2025 IDS extent |
| `A1` Zero/unknown sensitivity | No admitted informative likelihood | `NotObservable` | Unqualified aerial survey |
| `A2` Sensitivity known, none found | `1−q` if present; `1−f` if absent | `Estimated` | Ground beetle survey |
| `A3` Sub-threshold | Positive point, bounded mark | `Known` | Trap count below outbreak bar |
| `A4` Unrecorded effort | Manski bounds (`PartialIdentification` `[0, 1]` in unit `1`) | `Unknown` | Cruised with no plots |

`SurveyLikelihood` (`FMT-SURVEYLIK-1` P-8 JSON v1; `surveylik::{encode, decode, digest}` under
`BLAKE3 derive_key("FMT-SURVEYLIK-1")`) binds `observed: TimeInterval`, canonical `footprint: Support`,
`effort`, `observation_model` (`FMT-SURVEYLIK-1/observation` over `ObservationModel`), optional
`transition_model` (`FMT-SURVEYLIK-1/transition` over `OccupancyTransition`), and `clearance_expires`.
`ClearancePolicy` defaults `q_min = 1/2` (`with_default_q_min`), requires explicit `min_coverage`
(missing `min_coverage` refuses `218`), and stores S0 `DecayLaw` as clearance metadata only.
`default_expiry(&observed, &GrowthCalendar)` computes the first `year_boundary` midnight UTC strictly
after `observed.end()` (B3D-WP-01a-54). `a4_occupancy_interval` and `present_occupancy_interval(_, None, _)`
return `PartialIdentification` `Closed { 0, 1 }` in dimensionless unit `1` (`MeasUnit(21)`) with `level: None`.
`classify_partial_unit` splits partial-unit negatives into surveyed `A2` and unsurveyed `A0` partitions by
exact integer cm² atoms from `SupportAtoms`. `clearance_survey` and `clearance` enforce G-ABS (`FFOREST-REF-122`,
exit 3) independently of historical belief (`posterior_after_negative`, `posterior_repeats`, `propagate`).
Frozen goldens live under `tests/golden/absence/` with `SHA256SUMS`; `e2e/wp01_absence.sh` runs `absence_probe`
across 234 cases including 200 planted A0/A1 cells rendering `not_observable`.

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

### Measurand families, NL-9 transforms, `BranchRef::of` and FMT-CAUSAL-1 (BD-046)

| Family | Admissible evidence ceiling | Calibration |
|---|---|---|
| `World` | `Measured` (observed outcomes) | Own resolved outcomes (NL-4) |
| `Contract { rule }` | Inputs' NL-2 meet (`<= Measured`) | Inputs' §7.4 calibration meet (NL-4 exception) |
| `Counterfactual { branch }` | `Derived` on `SealedWorld`; `<= Elicited` on Real (else `104`) | `[NotCalibratable { NeverObserved }]` |
| `PopulationEffect { evidence }` | `Derived` (Randomized) / `ModelledUncalibrated` (other admitted FMT-CAUSAL-1) | Own resolved outcomes |
| `ModelContrast { branch }` | `Derived` on `SealedWorld`; `<= ModelledCalibrated` on Real | Own resolved outcomes |

| NL-9 transform | From | To | Refusal otherwise |
|---|---|---|---|
| Pinned `Renderer { rule }` | `World` or `Contract` | `Contract { rule }` (exact match) | `113` |
| `ConversionCard` | Any family `F` | Same family `F` | `113` |
| Checked `CausalAdmission` | `World` | `PopulationEffect { evidence }` | `113` |
| `Branch(BranchRef)` | `World` or `ModelContrast` | `Counterfactual { branch }` or `ModelContrast { branch }` | `113` |
| Any other pair / any change to `World` | Any | `World` or mismatched family | `113` |

`measurand::change_family` enforces the exact NL-9 table above (`FFOREST-REF-113`, exit 3). `check_mix`
delegates directional method-edition mappings to S0 `check_edition_mix` (B3D-WP-01a-23) and enforces kind/basis
equality (`105`) and family-mix renderer rules (`113`). `BranchRef::of(&BranchSpec)` (`fforest-core::ids`,
B3D-WP-01a-51) commits a sealed branch under `BLAKE3 derive_key("BranchRef")` over canonical P-8 `BranchSpec`
bytes so `DrawKey` never appears in any claim body or golden (`no_drawkey_in_body`).

`check_construction` enforces INV-CLAIM-4: `SealedWorld` support requires `WorldKind::Sim` with matching truth
family (`FFOREST-REF-114`, exit 3); a Real individual `Counterfactual` above `Elicited` refuses `104` (exit 3)
naming an `Elicited` claim with `FlipMargin` or a `FMT-CAUSAL-1` `PopulationEffect`; `PopulationEffect` requires
matching `CausalAdmission` (`104`); `ModelContrast` is capped at `Derived` (sealed) or `ModelledCalibrated`
(Real). `contract_inherit` applies the NL-2 class meet and §7.4 calibration meet.

`CausalEvidence` is immutable `FMT-CAUSAL-1` P-8 JSON v1 (`BLAKE3 derive_key("FMT-CAUSAL-1")`), enforcing
population/horizon agreement and strict canonical decoding (`218`). `causal::admit` refuses `104` for
unidentified designs, observational assignment claiming randomization, unmodelled interference, within-cluster
interference with individual assignment, missing/mismatched `OverlapResult` or `inside == false`, missing or
mismatched `TransportResult` (naming transport and requested population digests, B3D-WP-01a-72), and `Partial`
identification carrying a sampling interval. `CausalAdmission::paired_mean` computes exact rational matched-pair
effects (`(9,7)` and `(12,8)` -> exactly `3`). Frozen goldens live under `tests/golden/measurand/` with
`SHA256SUMS`; `e2e/wp01_family.sh` exercises `family_probe` across all 37 scenarios.

### Units P-8 JSON read functions (BD-049)

`units_json` exposes six pure K0 read functions returning canonical P-8 JSON bytes (no I/O, clock, or network):
`units_show_json(&Claim)` (measurand, unit, bases, `QtySpec` scale, and log-scale `rule`/`merch`),
`units_cards_json(from, to, support_filter, cards, constants)` (sorted matching registered cards and definitional
constants), `units_money_show_json(&Claim, &FaUnitRef, &MoneyBasis)` (unit, content-addressed `basis_id`, and
basis fields), `units_money_rate_show_json(&RateClaim, Option<&MoneyBasis>)`, `units_time_show_json(&Claim)`
(`TemporalStamp`), and `units_calendar_show_json(CalendarShowRef)` (`SiteCalendar`, `ReportingCalendar`, or
`GrowthCalendar`). The seven M0 `units` leaves (`units show`, `units cards`, `units map`, `units money show`,
`units money rate show`, `units time show`, `units calendar show`) are registered in `registries/verbs.toml`
so `105`/`106`/`109` `fix_cmd` templates resolve to `units cards`; `units map` is backed by BD-050's `map`.

### Derivation engine (`derive`) and §8.4 conversion mapping (`claim::map`) (BD-050)

`derive::derive(spec, inputs, t, verb, attestations, ctx) -> Result<Derived, Refusal>` is the sole public
constructor of derived `Claim` bodies and derived `ClaimAssessment`s, and the sole caller of `Claim::new`
for derived claims (B3D-WP-01a-55). No other public function constructs a derived `Claim` or derived
`ClaimAssessment`:
- `derive::derive` (sole derived-claim path), `DeriveInput`, `DeriveSpec`, `VerbScope`, `DesignKind`,
  `TransformKind`, `IdentificationFallback { ManskiBounds, PartialIdentification }`, `Transform`,
  `AssessmentContext`, `Derived`, `check_world_join`, `check_ensemble_join`.
- `claim::map::{map, map_registered, map_request, map_edition, map_with_context, units_map_json,
  units_map_request_json, MapOutcome, MapRequest}` — every card conversion delegates numeric evaluation
  and 105/106/109/210 checks to S0 `apply_card` / `apply_card_interval` (and exact §8.4 moisture laws)
  and constructs its output `Claim` exclusively through `derive` with `TransformKind::ConversionCard`
  (`provenance.transform = card.card_ref().0`, `card.source()` in `docs`, NL-13 class meet, family preserved
  else `113`, support containment over product/season/input range on `claim.validity` else `210` at
  `domain.<field>`, interior-knot interval hull, unstated-dispersion cards yielding `Estimated` colour,
  `units_map_json` unpersisted at M0 for both dry-run modes).

Enforces INV-CLAIM-1 (NL-1…NL-14) and INV-CLAIM-5: NL-1 colour composition over Value/Selection inputs
(`Verified > Validated > Estimated`, regime intersection, `FMT-ASSESS-1/color-dataset` digest, empty
intersection or absent `certified_enclosure` -> `Estimated`); NL-2 class meet over Value/Selection inputs
met with `TransformCap` ceiling minted per `TransformKind` (Audit excluded; distinct `Transferred{aoa}` ->
`ModelledUncalibrated`); NL-3 `VerifiedHumanAct` matching `verb.scope` appends to `Authority` only; NL-4
only `Contract` inherits calibration meet; NL-5 nine-state non-upgrading conjunction; NL-6 `Refused`
absorbing unless `IdentificationFallback` with `PartialIdentification` interval; NL-7 and NL-14 all-edge
`Label::join` preserving `OcapEntry`, `LicenceSet`, and `StatutoryFlag`; NL-8 no raw `CalibrationFlag`
parameter (unbound zero receipt refuses `232`); NL-9 §7.4 family transform table (else `113`; never into
`World`); NL-10 world/scope join (`check_world_join`, else `114` at `world.kind`/`world.instance`/`world.tenant`);
NL-11 A0/A1 never become A2/A3 (`122`); NL-12 hindcast yields `HindcastOnly`, never `WithinTolerance`;
NL-13 `ConversionCard` ceiling = `card.evidence()` and `transform = CardRef`; INV-CLAIM-5 ensemble joins
require shared `RealizationSpaceId` and aligned `r` (else `FFOREST-REF-244`, exit 3, naming both space IDs
and first misaligned `r`); provenance spills sorted edges to `cas_edges` past 64 inputs.

### Capability-gated leaf mint and canonical representation codec (BD-277, BD-281)

`TransformCap::leaf` is exported strictly for capability-gated S1/ingest leaf claim minting
(`fforest-ingest`, `fforest-ledger`, `fforest-landbase::coverage`; enforced by `xtask check-caps`,
B3D-WP-01a-55). `claim::representation::Representation::{to_canonical_value, from_canonical_value}`
exposes the checked P-8 `Value` codec for K4 `FMT-FCST-2` forecast records without duplicating the
representation serializer.

### Frozen M0 public API (BD-059)

Pinned toolchain rustdoc JSON listing (`xtask api-listing fforest-claim`, B3D-WP-01b-18):

- `api-listing fforest-claim sha256:904f2a4395cfe21a3c9424d2f18e467e561c46dd7a506bfd876395b2b287f98e`

```api-listing
const fforest_claim::DISCLAIMER const: &str
const fforest_claim::FLAG_KEYS const: [&str; 6]
const fforest_claim::FMT_ROBUST_1_DOMAIN const: &str
const fforest_claim::FMT_ROBUST_1_EXPRESSION_DOMAIN const: &str
const fforest_claim::FMT_ROBUST_1_JOINT_DOMAIN const: &str
const fforest_claim::FMT_ROBUST_1_PROOF_DOMAIN const: &str
const fforest_claim::NORMAL_Z_95 const: f64
const fforest_claim::absence::DIMENSIONLESS_UNIT const: fforest_core::units::MeasUnit
const fforest_claim::assess::CLAIM_SCOPE_DOMAIN const: &str
const fforest_claim::assess::FMT_ASSESS_1_DOMAIN const: &str
const fforest_claim::claim::assess::CLAIM_SCOPE_DOMAIN const: &str
const fforest_claim::claim::assess::FMT_ASSESS_1_DOMAIN const: &str
const fforest_claim::claim::codec::MAGIC_V1 const: [u8; 8]
const fforest_claim::claim::codec::MAGIC_V2 const: [u8; 8]
const fforest_claim::claim::provenance::EDGE_BYTES const: usize
const fforest_claim::claim::provenance::INLINE_EDGE_LIMIT const: usize
const fforest_claim::envelope_summary::BANNED_ENTRIES const: [(&str, &str); 11]
const fforest_claim::envelope_summary::CALCERT_SCOPE_DOMAIN const: &str
const fforest_claim::envelope_summary::DISCLAIMER const: &str
const fforest_claim::envelope_summary::FLAG_KEYS const: [&str; 6]
const fforest_claim::envelope_summary::NOCLAIM_TEMPLATE_DIGEST_DOMAIN const: &str
const fforest_claim::envelope_summary::noclaim::BANNED_ENTRIES const: [(&str, &str); 11]
const fforest_claim::envelope_summary::noclaim::NOCLAIM_TEMPLATE_DIGEST_DOMAIN const: &str
const fforest_claim::guards::NORMAL_Z_95 const: f64
const fforest_claim::guards::read::NORMAL_Z_95 const: f64
const fforest_claim::robust::FMT_ROBUST_1_DOMAIN const: &str
const fforest_claim::robust::FMT_ROBUST_1_EXPRESSION_DOMAIN const: &str
const fforest_claim::robust::FMT_ROBUST_1_JOINT_DOMAIN const: &str
const fforest_claim::robust::FMT_ROBUST_1_PROOF_DOMAIN const: &str
const fforest_claim::uu::MEASURAND_FAMILY_TAGS const: [&str; 5]
enum fforest_claim::AoaVerdict enum { Inside, Outside, NoTrain }
enum fforest_claim::BoundingCase enum { UnboundedDependency { dep: fforest_core::ids::Digest32 }, BoxWitness { box_index: usize, argmin: alloc::collections::btree::map::BTreeMap<fforest_core::ids::Digest32, fforest_claim::robust::EndpointChoice>, argmax: alloc::collections::btree::map::BTreeMap<fforest_core::ids::Digest32, fforest_claim::robust::EndpointChoice>, lower: fforest_core::units::ratio::Ratio, upper: fforest_core::units::ratio::Ratio }, FiniteMemberWitness { member_index: usize, value: core::option::Option<fforest_core::units::ratio::Ratio>, a_feasible: bool, b_feasible: bool }, InfeasibleBox { box_index: usize, a_feasible: bool, b_feasible: bool } }
enum fforest_claim::CalendarShowRef enum<'a> { Site(&'a fforest_core::time::calendar::SiteCalendar), Source(&'a fforest_core::time::calendar::ReportingCalendar), Growth(&'a fforest_core::time::calendar::GrowthCalendar) }
enum fforest_claim::CalibEvidenceKind enum { ProspectiveReceipt, QuietMonitor, Crossing, WithinToleranceCert, DriftAlarm, Hindcast }
enum fforest_claim::CalibKind enum { ProspectivelyEvaluated, NoDetectedDrift, WithinTolerance, SkillDemonstrated, Uncalibrated, DriftAlarm, HindcastOnly, NotCalibratable }
enum fforest_claim::CalibrationFlag enum { ProspectivelyEvaluated(fforest_core::ids::CalibRecordId), NoDetectedDrift(fforest_core::ids::CalibRecordId), WithinTolerance(fforest_core::ids::CalibRecordId), SkillDemonstrated { record: fforest_core::ids::CalibRecordId, baseline: fforest_core::ids::ForecastId }, Uncalibrated, DriftAlarm(fforest_core::ids::CalibRecordId), HindcastOnly { split: fforest_core::ids::VintageSplitId }, NotCalibratable { reason: fforest_claim::claim::calibration::NotCalibReason } }
enum fforest_claim::ClaimUse enum { Combined, CitedOnly }
enum fforest_claim::Color reexport fforest_core::units::color::Color
enum fforest_claim::ConflictVerdict enum { Consistent { diff_lo: f64, diff_hi: f64, acceptance_region: core::option::Option<(f64, f64)>, false_conflict_rate: core::option::Option<f64> }, Conflict(fforest_core::refusal::Refusal), Unvalidated { reason: &'static str } }
enum fforest_claim::DecisionUse enum { DecisionCard(fforest_core::ids::Digest32), PlanCertificate(fforest_core::ids::Digest32), EffectReceipt(fforest_core::ids::Digest32), Gate(fforest_core::ids::GateId), RenderDecisionGrade }
enum fforest_claim::DesignKind enum { Randomized, Observational, QuasiExperimental }
enum fforest_claim::DocDigest enum { Cas(fforest_core::ids::Digest32), Sha256(fforest_core::ids::Sha256) }
enum fforest_claim::EndpointChoice enum { Lo, Hi }
enum fforest_claim::EpistemicStatus enum { KnownKnown, KnownUnknown, Unmodelled }
enum fforest_claim::EvidenceClass reexport fforest_core::units::evidence::EvidenceClass
enum fforest_claim::FamilyKind reexport fforest_core::units::evidence::FamilyKind
enum fforest_claim::IdentificationFallback enum { ManskiBounds, PartialIdentification }
enum fforest_claim::JointErrorLaw enum { EnclosureOnly, ExactDeclaredRounding { rounding_tolerance: f64 }, JointGaussian { sigma_a: f64, sigma_b: f64, cov_ab: f64, z_alpha: f64 }, PairedDraws { error_diffs: alloc::vec::Vec<f64>, alpha: f64 }, RegisteredRegion { lo: f64, hi: f64 }, Unquantified }
enum fforest_claim::KnowledgeState enum { Known, Estimated, Unknown, Conflicted, Stale, NotObservable, Redacted, Indeterminate, NotApplicable }
enum fforest_claim::MapRequest enum { Card(fforest_core::ids::CardId), RawFactor(fforest_core::units::exact::ExactQty) }
enum fforest_claim::NonDecisionReason enum { WorldNotReal, EmptyData, StateNotUsable, UuMissing, ClassTooWeak, CalibrationInadmissible, AboveCeiling, Unsealed }
enum fforest_claim::NotCalibReason enum { HorizonBeyondRecord, NeverObserved, UniqueEvent }
enum fforest_claim::Preferred enum { A, B }
enum fforest_claim::RefClassLoadError enum { Subset(fforest_core::registry::SubsetViolation), InvalidData(fforest_core::refusal::Refusal) }
enum fforest_claim::Rendered enum { Value(fforest_claim::claim::card::ClaimCard), State(fforest_claim::claim::state::KnowledgeState), Refused(fforest_core::refusal::Refusal) }
enum fforest_claim::RobustnessOutcome enum { Certified { preferred: fforest_claim::robust::Preferred, exact_cancellation: bool, certificate: fforest_claim::robust::DecisionRobustness, expression: fforest_claim::robust::NormalizedExpression, joint_domain: fforest_claim::robust::JointBoxDomain, checked_proof: fforest_claim::robust::CheckedProof }, Indeterminate { enclosure: core::option::Option<(fforest_core::units::ratio::Ratio, fforest_core::units::ratio::Ratio)>, bounding_cases: alloc::vec::Vec<fforest_claim::robust::BoundingCase>, expression: fforest_claim::robust::NormalizedExpression, joint_domain: core::option::Option<fforest_claim::robust::JointBoxDomain>, checked_proof: core::option::Option<fforest_claim::robust::CheckedProof> } }
enum fforest_claim::SealerState enum { Separated, Absent }
enum fforest_claim::SourceSelection enum { RegisteredRule { rule: fforest_core::units::RuleEditionId }, AssertionSession { session: fforest_core::ids::Digest32 } }
enum fforest_claim::TextSegment enum<'a> { SystemText(&'a str), Identifier(&'a str), UntrustedPayload(&'a str), AssertionPayload(&'a str), FlagKey(&'a str), Disclaimer(&'a str) }
enum fforest_claim::TransformKind enum { ConversionCard(fforest_core::units::cards::ConversionCard), ExactRenderer { rule: fforest_core::units::RuleEditionId }, DesignEstimator, ModelKernel { calibration: core::option::Option<fforest_claim::claim::assess::CalibrationEvidence> }, CausalRecord { record: fforest_core::ids::Digest32, design: fforest_claim::derive::DesignKind }, SealedBranch { branch: fforest_core::ids::BranchRef }, Preserve }
enum fforest_claim::UuKind enum { RefClass, CatchAll, FlipMargin, NotDecisionRelevant }
enum fforest_claim::UuTerm enum { RefClass { class: fforest_core::ids::RefClassId, eps: fforest_core::units::ratio::Ratio }, CatchAll { h0: fforest_core::units::ratio::Ratio }, FlipMargin(fforest_core::units::evidence::FlipMargin), NotDecisionRelevant { why: fforest_core::ids::JustificationId } }
enum fforest_claim::View enum { Card, Full }
enum fforest_claim::absence::AbsenceError enum { Probability { field: &'static str }, UninformativeSensitivity, ImpossibleObservation, ArithmeticOverflow, JointLawMissing { group: fforest_core::ids::Digest32 }, DuplicateJointLaw { group: fforest_core::ids::Digest32 }, InconsistentGroup { group: fforest_core::ids::Digest32 }, UnsupportedExtent, InvalidCoverage, InsufficientCoverage, InsufficientSensitivity, Expired, SurveyNotComplete, InvalidExpiry, PositiveDetection, ModelDigestMismatch, UnknownCoverage }
enum fforest_claim::absence::JointLaw enum { PerfectDependence, Independent }
enum fforest_claim::absence::SurveyObservation enum { NoDetection, SubThresholdDetection }
enum fforest_claim::assess::CalibEvidenceKind enum { ProspectiveReceipt, QuietMonitor, Crossing, WithinToleranceCert, DriftAlarm, Hindcast }
enum fforest_claim::claim::AbsenceClass enum { A0, A1, A2, A3, A4 }
enum fforest_claim::claim::Additivity enum { Extensive { by: fforest_claim::claim::support::ExtBy }, Intensive { weight: fforest_claim::claim::support::WeightKind }, NonAdditive { rule: core::option::Option<fforest_core::ids::MixRuleId> }, Population { evalid: fforest_core::ids::EvalId }, Quantile }
enum fforest_claim::claim::CalibEvidenceKind enum { ProspectiveReceipt, QuietMonitor, Crossing, WithinToleranceCert, DriftAlarm, Hindcast }
enum fforest_claim::claim::CalibrationFlag enum { ProspectivelyEvaluated(fforest_core::ids::CalibRecordId), NoDetectedDrift(fforest_core::ids::CalibRecordId), WithinTolerance(fforest_core::ids::CalibRecordId), SkillDemonstrated { record: fforest_core::ids::CalibRecordId, baseline: fforest_core::ids::ForecastId }, Uncalibrated, DriftAlarm(fforest_core::ids::CalibRecordId), HindcastOnly { split: fforest_core::ids::VintageSplitId }, NotCalibratable { reason: fforest_claim::claim::calibration::NotCalibReason } }
enum fforest_claim::claim::ClaimShapeError enum { Canonical(fforest_core::canonical::Error), Interval(fforest_claim::claim::interval::IntervalError), DuplicateCodeClass(fforest_core::ids::CodeClassId), UnknownCodeClass(fforest_core::ids::CodeClassId), CodeOutsideClass { class: fforest_core::ids::CodeClassId, code: fforest_core::ids::CodeId }, InvalidDistribution(fforest_core::units::evidence::DistSpecError), QuantileProbability { at: usize }, QuantileOrder { at: usize }, NonFiniteQuantile { at: usize }, DecreasingQuantile { at: usize }, WrongUnit { expected: fforest_core::units::MeasUnit, actual: fforest_core::units::MeasUnit } }
enum fforest_claim::claim::Color reexport fforest_core::units::color::Color
enum fforest_claim::claim::EdgeKind enum { Value, Selection, Audit }
enum fforest_claim::claim::EpistemicStatus enum { KnownKnown, KnownUnknown, Unmodelled }
enum fforest_claim::claim::EvidenceClass reexport fforest_core::units::evidence::EvidenceClass
enum fforest_claim::claim::Grade enum { Standard, Disclosure }
enum fforest_claim::claim::IntervalEnds enum { Closed { lo: fforest_core::units::exact::ExactQty, hi: fforest_core::units::exact::ExactQty }, Lower(fforest_core::units::exact::ExactQty), Upper(fforest_core::units::exact::ExactQty) }
enum fforest_claim::claim::IntervalKind enum { Enclosure, PartialIdentification, Confidence, Prediction, Credible, JointRegion }
enum fforest_claim::claim::IntervalScope enum { Marginal, Simultaneous { family: fforest_core::ids::Digest32 } }
enum fforest_claim::claim::KnowledgeState enum { Known, Estimated, Unknown, Conflicted, Stale, NotObservable, Redacted, Indeterminate, NotApplicable }
enum fforest_claim::claim::MapRequest enum { Card(fforest_core::ids::CardId), RawFactor(fforest_core::units::exact::ExactQty) }
enum fforest_claim::claim::NotCalibReason enum { HorizonBeyondRecord, NeverObserved, UniqueEvent }
enum fforest_claim::claim::ProvenanceError enum { Canonical(fforest_core::canonical::Error), Cas(fforest_core::cas::CasError), EdgeLength { bytes: usize }, UnknownEdgeKind { tag: u8 }, DuplicateEdge { at: usize }, OutOfOrder { at: usize }, TooManyInline { count: usize }, MixedStorage, MissingSpill, UnexpectedSpill, SpillTooSmall { count: usize }, SpillDigest { expected: fforest_core::ids::Digest32, actual: fforest_core::ids::Digest32 }, LengthOverflow }
enum fforest_claim::claim::Representation enum { Closed(fforest_core::units::evidence::DistSpec), Ensemble { space: fforest_core::ids::RealizationSpaceId, artifact: fforest_core::ids::Digest32 }, Quantiles(alloc::vec::Vec<(f64, f64)>), Interval(fforest_claim::claim::interval::ClaimInterval), Category(fforest_claim::claim::representation::CodeClass), Projected { value: fforest_core::units::exact::ExactQty, policy: fforest_core::ids::ProjectionPolicyId }, Refused(fforest_core::refusal::Refusal) }
enum fforest_claim::claim::assess::CalibEvidenceKind enum { ProspectiveReceipt, QuietMonitor, Crossing, WithinToleranceCert, DriftAlarm, Hindcast }
enum fforest_claim::claim::calibration::CalibrationFlag enum { ProspectivelyEvaluated(fforest_core::ids::CalibRecordId), NoDetectedDrift(fforest_core::ids::CalibRecordId), WithinTolerance(fforest_core::ids::CalibRecordId), SkillDemonstrated { record: fforest_core::ids::CalibRecordId, baseline: fforest_core::ids::ForecastId }, Uncalibrated, DriftAlarm(fforest_core::ids::CalibRecordId), HindcastOnly { split: fforest_core::ids::VintageSplitId }, NotCalibratable { reason: fforest_claim::claim::calibration::NotCalibReason } }
enum fforest_claim::claim::calibration::NotCalibReason enum { HorizonBeyondRecord, NeverObserved, UniqueEvent }
enum fforest_claim::claim::codec::DecodedClaim enum { V2(fforest_claim::claim::Claim), V1(fforest_claim::claim::codec::LegacyClaimV1) }
enum fforest_claim::claim::codec::LegacyRepresentationV1 enum { Closed(fforest_core::units::evidence::DistSpec), Ensemble { space: fforest_core::ids::RealizationSpaceId, artifact: fforest_core::ids::Digest32 }, Quantiles(alloc::vec::Vec<(f64, f64)>), Interval(fforest_claim::claim::codec::DescriptiveInterval), Category(fforest_claim::claim::representation::CodeClass), Projected { value: fforest_core::units::exact::ExactQty, policy: fforest_core::ids::ProjectionPolicyId }, Refused(fforest_core::refusal::Refusal) }
enum fforest_claim::claim::color::Color reexport fforest_core::units::color::Color
enum fforest_claim::claim::color::ColorError enum { NoInputs, InvalidData(fforest_core::canonical::Error), InvalidRegimes(fforest_core::units::validity::BoxError), MissingTransformEnclosure }
enum fforest_claim::claim::conservation::ConservationError enum { Refused(fforest_core::refusal::Refusal), Arithmetic(fforest_core::money::wide::WideError), Unit(fforest_core::units::UnitsError), NegativeTolerance, UnsupportedQuantityContext(fforest_core::units::QuantityKind), Configuration(fforest_core::refusal::RefusalError) }
enum fforest_claim::claim::conservation::ConservationKind reexport fforest_core::refusal::conservation::ConservationKind
enum fforest_claim::claim::evidence::EdgeKind enum { Value, Selection, Audit }
enum fforest_claim::claim::guard::Grade enum { Standard, Disclosure }
enum fforest_claim::claim::interval::IntervalEnds enum { Closed { lo: fforest_core::units::exact::ExactQty, hi: fforest_core::units::exact::ExactQty }, Lower(fforest_core::units::exact::ExactQty), Upper(fforest_core::units::exact::ExactQty) }
enum fforest_claim::claim::interval::IntervalError enum { WrongUnit, Inverted, MissingOrInvalidLevel, UnexpectedLevel, KindMismatch { expected: fforest_claim::claim::interval::IntervalKind, actual: fforest_claim::claim::interval::IntervalKind } }
enum fforest_claim::claim::interval::IntervalKind enum { Enclosure, PartialIdentification, Confidence, Prediction, Credible, JointRegion }
enum fforest_claim::claim::interval::IntervalScope enum { Marginal, Simultaneous { family: fforest_core::ids::Digest32 } }
enum fforest_claim::claim::map::MapRequest enum { Card(fforest_core::ids::CardId), RawFactor(fforest_core::units::exact::ExactQty) }
enum fforest_claim::claim::provenance::ProvenanceError enum { Canonical(fforest_core::canonical::Error), Cas(fforest_core::cas::CasError), EdgeLength { bytes: usize }, UnknownEdgeKind { tag: u8 }, DuplicateEdge { at: usize }, OutOfOrder { at: usize }, TooManyInline { count: usize }, MixedStorage, MissingSpill, UnexpectedSpill, SpillTooSmall { count: usize }, SpillDigest { expected: fforest_core::ids::Digest32, actual: fforest_core::ids::Digest32 }, LengthOverflow }
enum fforest_claim::claim::representation::ClaimShapeError enum { Canonical(fforest_core::canonical::Error), Interval(fforest_claim::claim::interval::IntervalError), DuplicateCodeClass(fforest_core::ids::CodeClassId), UnknownCodeClass(fforest_core::ids::CodeClassId), CodeOutsideClass { class: fforest_core::ids::CodeClassId, code: fforest_core::ids::CodeId }, InvalidDistribution(fforest_core::units::evidence::DistSpecError), QuantileProbability { at: usize }, QuantileOrder { at: usize }, NonFiniteQuantile { at: usize }, DecreasingQuantile { at: usize }, WrongUnit { expected: fforest_core::units::MeasUnit, actual: fforest_core::units::MeasUnit } }
enum fforest_claim::claim::representation::Representation enum { Closed(fforest_core::units::evidence::DistSpec), Ensemble { space: fforest_core::ids::RealizationSpaceId, artifact: fforest_core::ids::Digest32 }, Quantiles(alloc::vec::Vec<(f64, f64)>), Interval(fforest_claim::claim::interval::ClaimInterval), Category(fforest_claim::claim::representation::CodeClass), Projected { value: fforest_core::units::exact::ExactQty, policy: fforest_core::ids::ProjectionPolicyId }, Refused(fforest_core::refusal::Refusal) }
enum fforest_claim::claim::state::AbsenceClass enum { A0, A1, A2, A3, A4 }
enum fforest_claim::claim::state::KnowledgeState enum { Known, Estimated, Unknown, Conflicted, Stale, NotObservable, Redacted, Indeterminate, NotApplicable }
enum fforest_claim::claim::state::SourceState enum { Emitted, NotObservable, Redacted }
enum fforest_claim::claim::state::ValueState enum { CertifiedEnclosure, Estimated, PartialIdentification, Refused, Unmodelled }
enum fforest_claim::claim::support::Additivity enum { Extensive { by: fforest_claim::claim::support::ExtBy }, Intensive { weight: fforest_claim::claim::support::WeightKind }, NonAdditive { rule: core::option::Option<fforest_core::ids::MixRuleId> }, Population { evalid: fforest_core::ids::EvalId }, Quantile }
enum fforest_claim::claim::support::CheckOk enum { Lawful(fforest_claim::claim::support::LawfulSupport), ReEstimate { from: fforest_core::ids::LandbaseId, to: fforest_core::ids::LandbaseId } }
enum fforest_claim::claim::support::CoarseSupport enum { Grid { grid: fforest_core::ids::GridId, cell: u32 }, County(fforest_core::ids::Fips) }
enum fforest_claim::claim::support::Combination enum { Carry, Sum { by: fforest_claim::claim::support::ExtBy }, WeightedMean { weight: fforest_claim::claim::support::WeightKind }, Population { evalid: fforest_core::ids::EvalId }, Join }
enum fforest_claim::claim::support::ExtBy enum { Area, Mass, Volume, Count, Money }
enum fforest_claim::claim::support::SpatialSupport enum { Cell(fforest_core::ids::CellId), Stand(fforest_core::ids::StandId), Unit(fforest_core::ids::UnitId), Parcel(fforest_core::ids::ParcelId), Smz(fforest_core::ids::SmzId), Ownership(fforest_core::ids::OwnershipId), Basket(fforest_core::ids::BasketId), County(fforest_core::ids::Fips), Region(fforest_core::ids::RegionId), NonSpatial, FuzzedPoint(fforest_claim::claim::support::FuzzedPoint), SealedWorld { family: fforest_core::ids::FamilyDigest, draw: fforest_core::ids::DrawId } }
enum fforest_claim::claim::support::SupportOp enum { Sum, Mean, Join }
enum fforest_claim::claim::support::TemporalSupport enum { Instant(fforest_core::time::ForestTime), Span(fforest_core::units::Interval<fforest_core::time::ForestTime>), Period(fforest_core::time::PeriodId), Atemporal }
enum fforest_claim::claim::support::WeightKind enum { Area, Mass, Volume, Count, Revenue }
enum fforest_claim::derive::DesignKind enum { Randomized, Observational, QuasiExperimental }
enum fforest_claim::derive::IdentificationFallback enum { ManskiBounds, PartialIdentification }
enum fforest_claim::derive::TransformKind enum { ConversionCard(fforest_core::units::cards::ConversionCard), ExactRenderer { rule: fforest_core::units::RuleEditionId }, DesignEstimator, ModelKernel { calibration: core::option::Option<fforest_claim::claim::assess::CalibrationEvidence> }, CausalRecord { record: fforest_core::ids::Digest32, design: fforest_claim::derive::DesignKind }, SealedBranch { branch: fforest_core::ids::BranchRef }, Preserve }
enum fforest_claim::envelope_summary::AllowlistLoadError enum { Subset(fforest_core::registry::SubsetViolation), InvalidData(fforest_core::refusal::Refusal) }
enum fforest_claim::envelope_summary::CalibKind enum { ProspectivelyEvaluated, NoDetectedDrift, WithinTolerance, SkillDemonstrated, Uncalibrated, DriftAlarm, HindcastOnly, NotCalibratable }
enum fforest_claim::envelope_summary::FamilyKind reexport fforest_core::units::evidence::FamilyKind
enum fforest_claim::envelope_summary::NonDecisionReason enum { WorldNotReal, EmptyData, StateNotUsable, UuMissing, ClassTooWeak, CalibrationInadmissible, AboveCeiling, Unsealed }
enum fforest_claim::envelope_summary::SealerState enum { Separated, Absent }
enum fforest_claim::envelope_summary::TextSegment enum<'a> { SystemText(&'a str), Identifier(&'a str), UntrustedPayload(&'a str), AssertionPayload(&'a str), FlagKey(&'a str), Disclaimer(&'a str) }
enum fforest_claim::envelope_summary::UuKind enum { RefClass, CatchAll, FlipMargin, NotDecisionRelevant }
enum fforest_claim::envelope_summary::noclaim::AllowlistLoadError enum { Subset(fforest_core::registry::SubsetViolation), InvalidData(fforest_core::refusal::Refusal) }
enum fforest_claim::envelope_summary::noclaim::TextSegment enum<'a> { SystemText(&'a str), Identifier(&'a str), UntrustedPayload(&'a str), AssertionPayload(&'a str), FlagKey(&'a str), Disclaimer(&'a str) }
enum fforest_claim::guards::AoaVerdict enum { Inside, Outside, NoTrain }
enum fforest_claim::guards::ClaimUse enum { Combined, CitedOnly }
enum fforest_claim::guards::ConflictVerdict enum { Consistent { diff_lo: f64, diff_hi: f64, acceptance_region: core::option::Option<(f64, f64)>, false_conflict_rate: core::option::Option<f64> }, Conflict(fforest_core::refusal::Refusal), Unvalidated { reason: &'static str } }
enum fforest_claim::guards::DecisionUse enum { DecisionCard(fforest_core::ids::Digest32), PlanCertificate(fforest_core::ids::Digest32), EffectReceipt(fforest_core::ids::Digest32), Gate(fforest_core::ids::GateId), RenderDecisionGrade }
enum fforest_claim::guards::DocDigest enum { Cas(fforest_core::ids::Digest32), Sha256(fforest_core::ids::Sha256) }
enum fforest_claim::guards::JointErrorLaw enum { EnclosureOnly, ExactDeclaredRounding { rounding_tolerance: f64 }, JointGaussian { sigma_a: f64, sigma_b: f64, cov_ab: f64, z_alpha: f64 }, PairedDraws { error_diffs: alloc::vec::Vec<f64>, alpha: f64 }, RegisteredRegion { lo: f64, hi: f64 }, Unquantified }
enum fforest_claim::guards::Rendered enum { Value(fforest_claim::claim::card::ClaimCard), State(fforest_claim::claim::state::KnowledgeState), Refused(fforest_core::refusal::Refusal) }
enum fforest_claim::guards::SourceSelection enum { RegisteredRule { rule: fforest_core::units::RuleEditionId }, AssertionSession { session: fforest_core::ids::Digest32 } }
enum fforest_claim::guards::read::AoaVerdict enum { Inside, Outside, NoTrain }
enum fforest_claim::guards::read::ClaimUse enum { Combined, CitedOnly }
enum fforest_claim::guards::read::ConflictVerdict enum { Consistent { diff_lo: f64, diff_hi: f64, acceptance_region: core::option::Option<(f64, f64)>, false_conflict_rate: core::option::Option<f64> }, Conflict(fforest_core::refusal::Refusal), Unvalidated { reason: &'static str } }
enum fforest_claim::guards::read::DocDigest enum { Cas(fforest_core::ids::Digest32), Sha256(fforest_core::ids::Sha256) }
enum fforest_claim::guards::read::JointErrorLaw enum { EnclosureOnly, ExactDeclaredRounding { rounding_tolerance: f64 }, JointGaussian { sigma_a: f64, sigma_b: f64, cov_ab: f64, z_alpha: f64 }, PairedDraws { error_diffs: alloc::vec::Vec<f64>, alpha: f64 }, RegisteredRegion { lo: f64, hi: f64 }, Unquantified }
enum fforest_claim::guards::read::Rendered enum { Value(fforest_claim::claim::card::ClaimCard), State(fforest_claim::claim::state::KnowledgeState), Refused(fforest_core::refusal::Refusal) }
enum fforest_claim::guards::read::SourceSelection enum { RegisteredRule { rule: fforest_core::units::RuleEditionId }, AssertionSession { session: fforest_core::ids::Digest32 } }
enum fforest_claim::guards::uu::DecisionUse enum { DecisionCard(fforest_core::ids::Digest32), PlanCertificate(fforest_core::ids::Digest32), EffectReceipt(fforest_core::ids::Digest32), Gate(fforest_core::ids::GateId), RenderDecisionGrade }
enum fforest_claim::map::MapRequest enum { Card(fforest_core::ids::CardId), RawFactor(fforest_core::units::exact::ExactQty) }
enum fforest_claim::measurand::FamilyTransform enum<'a> { Renderer { rule: &'a fforest_core::units::RuleEditionId }, Card(&'a fforest_core::units::cards::ConversionCard), Causal(&'a fforest_claim::measurand::causal::CausalAdmission), Branch(fforest_core::ids::BranchRef) }
enum fforest_claim::measurand::MeasurandFamily enum { World, Contract { rule: fforest_core::units::RuleEditionId }, Counterfactual { branch: fforest_core::ids::BranchRef }, PopulationEffect { evidence: fforest_core::ids::Digest32 }, ModelContrast { branch: fforest_core::ids::BranchRef } }
enum fforest_claim::measurand::causal::AssignUnit enum { Individual, Cluster { clusters: fforest_core::ids::Digest32 } }
enum fforest_claim::measurand::causal::Assignment enum { Randomized { unit: fforest_claim::measurand::causal::AssignUnit, blocks: core::option::Option<fforest_core::ids::Digest32>, protocol: fforest_core::ids::Digest32 }, Observational { unit: fforest_claim::measurand::causal::AssignUnit } }
enum fforest_claim::measurand::causal::EstimateError enum { Refused(fforest_core::refusal::Refusal), Arithmetic(fforest_core::money::wide::WideError), Quantity(fforest_core::units::application::CardApplyError), Unit(fforest_core::units::UnitsError), UnsupportedQuantityContext(fforest_core::units::QuantityKind) }
enum fforest_claim::measurand::causal::Identification enum { Randomization, Adjustment { covariates: fforest_core::ids::Digest32, overlap: fforest_core::ids::Digest32 }, Partial { bounds: fforest_core::ids::Digest32 }, Unidentified }
enum fforest_claim::measurand::causal::Interference enum { Absent { why: fforest_core::ids::JustificationId }, WithinCluster, Exposure { mapping: fforest_core::ids::Digest32 }, Unmodelled }
enum fforest_claim::read::View enum { Card, Full }
enum fforest_claim::robust::BoundingCase enum { UnboundedDependency { dep: fforest_core::ids::Digest32 }, BoxWitness { box_index: usize, argmin: alloc::collections::btree::map::BTreeMap<fforest_core::ids::Digest32, fforest_claim::robust::EndpointChoice>, argmax: alloc::collections::btree::map::BTreeMap<fforest_core::ids::Digest32, fforest_claim::robust::EndpointChoice>, lower: fforest_core::units::ratio::Ratio, upper: fforest_core::units::ratio::Ratio }, FiniteMemberWitness { member_index: usize, value: core::option::Option<fforest_core::units::ratio::Ratio>, a_feasible: bool, b_feasible: bool }, InfeasibleBox { box_index: usize, a_feasible: bool, b_feasible: bool } }
enum fforest_claim::robust::EndpointChoice enum { Lo, Hi }
enum fforest_claim::robust::Preferred enum { A, B }
enum fforest_claim::robust::RobustnessOutcome enum { Certified { preferred: fforest_claim::robust::Preferred, exact_cancellation: bool, certificate: fforest_claim::robust::DecisionRobustness, expression: fforest_claim::robust::NormalizedExpression, joint_domain: fforest_claim::robust::JointBoxDomain, checked_proof: fforest_claim::robust::CheckedProof }, Indeterminate { enclosure: core::option::Option<(fforest_core::units::ratio::Ratio, fforest_core::units::ratio::Ratio)>, bounding_cases: alloc::vec::Vec<fforest_claim::robust::BoundingCase>, expression: fforest_claim::robust::NormalizedExpression, joint_domain: core::option::Option<fforest_claim::robust::JointBoxDomain>, checked_proof: core::option::Option<fforest_claim::robust::CheckedProof> } }
enum fforest_claim::units_json::CalendarShowRef enum<'a> { Site(&'a fforest_core::time::calendar::SiteCalendar), Source(&'a fforest_core::time::calendar::ReportingCalendar), Growth(&'a fforest_core::time::calendar::GrowthCalendar) }
enum fforest_claim::uu::RefClassLoadError enum { Subset(fforest_core::registry::SubsetViolation), InvalidData(fforest_core::refusal::Refusal) }
enum fforest_claim::uu::UuTerm enum { RefClass { class: fforest_core::ids::RefClassId, eps: fforest_core::units::ratio::Ratio }, CatchAll { h0: fforest_core::units::ratio::Ratio }, FlipMargin(fforest_core::units::evidence::FlipMargin), NotDecisionRelevant { why: fforest_core::ids::JustificationId } }
fn fforest_claim::AffineTerm::from_claim fn(claim: &fforest_claim::claim::Claim, realization: fforest_core::ids::Digest32, expression_id: fforest_core::ids::Digest32, coef: fforest_core::units::ratio::Ratio) -> Self
fn fforest_claim::AffineTerm::identical_dependency fn(&self, other: &Self) -> bool
fn fforest_claim::AffineTotal::new fn(constant: fforest_core::units::exact::ExactQty, terms: alloc::vec::Vec<fforest_claim::robust::AffineTerm>) -> Self
fn fforest_claim::AncestorRoots::extend_from fn(&mut self, other: &Self)
fn fforest_claim::AoaSource::verdict fn(&self, aoa: fforest_core::ids::AoaId) -> fforest_claim::guards::read::AoaVerdict
fn fforest_claim::CalCertScope::compute fn(horizon: fforest_core::units::Interval<fforest_core::time::ForestTime>, metrics: &[fforest_core::ids::Digest32], population: fforest_core::ids::Digest32, segment: fforest_core::ids::Digest32) -> Self
fn fforest_claim::CalCertScope::compute_interval fn(horizon: fforest_core::time::TimeInterval, metrics: &[fforest_core::ids::Digest32], population: fforest_core::ids::Digest32, segment: fforest_core::ids::Digest32) -> Self
fn fforest_claim::CalCertScope::digest const fn(self) -> fforest_core::ids::Digest32
fn fforest_claim::CalibKind::as_str const fn(self) -> &'static str
fn fforest_claim::CalibKind::of_flag fn(flag: &fforest_claim::claim::calibration::CalibrationFlag) -> Self
fn fforest_claim::CalibrationEvidence::baseline const fn(&self) -> core::option::Option<fforest_core::ids::ForecastId>
fn fforest_claim::CalibrationEvidence::certificate const fn(&self) -> core::option::Option<fforest_core::ids::Digest32>
fn fforest_claim::CalibrationEvidence::kind const fn(&self) -> fforest_claim::claim::assess::CalibEvidenceKind
fn fforest_claim::CalibrationEvidence::record const fn(&self) -> fforest_core::ids::CalibRecordId
fn fforest_claim::CalibrationEvidence::scope const fn(&self) -> fforest_core::ids::Digest32
fn fforest_claim::CalibrationEvidence::segment const fn(&self) -> fforest_core::ids::Digest32
fn fforest_claim::CalibrationEvidence::split const fn(&self) -> core::option::Option<fforest_core::ids::VintageSplitId>
fn fforest_claim::CalibrationEvidence::verified fn(record: fforest_core::ids::CalibRecordId, kind: fforest_claim::claim::assess::CalibEvidenceKind, scope: fforest_core::ids::Digest32, segment: fforest_core::ids::Digest32, baseline: core::option::Option<fforest_core::ids::ForecastId>, split: core::option::Option<fforest_core::ids::VintageSplitId>, certificate: core::option::Option<fforest_core::ids::Digest32>) -> Self
fn fforest_claim::CheckedProof::digest fn(&self) -> core::result::Result<fforest_core::ids::Digest32, fforest_core::refusal::Refusal>
fn fforest_claim::CheckedProof::from_p8_bytes fn(bytes: &[u8]) -> core::result::Result<Self, fforest_core::refusal::Refusal>
fn fforest_claim::CheckedProof::p8_bytes fn(&self) -> core::result::Result<alloc::vec::Vec<u8>, fforest_core::refusal::Refusal>
fn fforest_claim::Claim::enclosure_certified const fn(&self) -> bool
fn fforest_claim::Claim::evidence fn(&self) -> &fforest_core::units::evidence::EvidenceClass
fn fforest_claim::Claim::new fn(draft: fforest_claim::claim::ClaimDraft, inputs: &[&fforest_claim::claim::Claim], cap: fforest_claim::claim::TransformCap) -> core::result::Result<Self, fforest_core::refusal::Refusal>
fn fforest_claim::Claim::verify fn(&self) -> core::result::Result<(), fforest_core::refusal::Refusal>
fn fforest_claim::ClaimAssessment::anchor fn(&self) -> &fforest_core::ids::Anchor
fn fforest_claim::ClaimAssessment::as_of const fn(&self) -> fforest_core::time::ForestTime
fn fforest_claim::ClaimAssessment::authority fn(&self) -> &fforest_claim::claim::assess::Authority
fn fforest_claim::ClaimAssessment::calibration fn(&self) -> &[fforest_claim::claim::calibration::CalibrationFlag]
fn fforest_claim::ClaimAssessment::claim const fn(&self) -> fforest_core::ids::ClaimId
fn fforest_claim::ClaimAssessment::color fn(&self) -> &fforest_core::units::color::Color
fn fforest_claim::ClaimAssessment::digest fn(&self) -> fforest_core::ids::Digest32
fn fforest_claim::ClaimAssessment::p8_bytes fn(&self) -> alloc::vec::Vec<u8>
fn fforest_claim::ClaimAssessment::policy const fn(&self) -> fforest_core::ids::PolicyDigest
fn fforest_claim::ClaimAssessment::state const fn(&self) -> fforest_claim::claim::state::KnowledgeState
fn fforest_claim::ClaimCard::class fn(&self) -> &fforest_core::units::evidence::EvidenceClass
fn fforest_claim::ClaimCard::id const fn(&self) -> fforest_core::ids::ClaimId
fn fforest_claim::ClaimCard::p8_bytes fn(&self) -> alloc::vec::Vec<u8>
fn fforest_claim::ClaimCard::range fn(&self) -> core::option::Option<&fforest_claim::claim::interval::ClaimInterval>
fn fforest_claim::ClaimCard::render fn(claim: &fforest_claim::claim::Claim, assessment: &fforest_claim::claim::assess::ClaimAssessment) -> Self
fn fforest_claim::ClaimCard::state const fn(&self) -> fforest_claim::claim::state::KnowledgeState
fn fforest_claim::ClaimCard::unit const fn(&self) -> fforest_core::units::MeasUnit
fn fforest_claim::ClaimCard::uu fn(&self) -> core::option::Option<&fforest_claim::uu::UuTerm>
fn fforest_claim::DecisionRobustness::a const fn(&self) -> fforest_core::ids::ClaimRef
fn fforest_claim::DecisionRobustness::b const fn(&self) -> fforest_core::ids::ClaimRef
fn fforest_claim::DecisionRobustness::checked_proof const fn(&self) -> fforest_core::ids::Digest32
fn fforest_claim::DecisionRobustness::contrast fn(&self) -> &fforest_claim::claim::interval::ClaimInterval
fn fforest_claim::DecisionRobustness::decision const fn(&self) -> fforest_core::ids::Digest32
fn fforest_claim::DecisionRobustness::digest fn(&self) -> core::result::Result<fforest_core::ids::Digest32, fforest_core::refusal::Refusal>
fn fforest_claim::DecisionRobustness::expression const fn(&self) -> fforest_core::ids::Digest32
fn fforest_claim::DecisionRobustness::from_p8_bytes fn(bytes: &[u8]) -> core::result::Result<Self, fforest_core::refusal::Refusal>
fn fforest_claim::DecisionRobustness::joint_domain const fn(&self) -> fforest_core::ids::Digest32
fn fforest_claim::DecisionRobustness::p8_bytes fn(&self) -> core::result::Result<alloc::vec::Vec<u8>, fforest_core::refusal::Refusal>
fn fforest_claim::DeriveInput::new impl<'a> fforest_claim::derive::DeriveInput<'a> :: const fn(claim: &'a fforest_claim::claim::Claim, assessment: &'a fforest_claim::claim::assess::ClaimAssessment, edge: fforest_claim::claim::evidence::EdgeKind) -> Self
fn fforest_claim::DeriveInput::with_indices impl<'a> fforest_claim::derive::DeriveInput<'a> :: const fn(self, indices: &'a [u64]) -> Self
fn fforest_claim::DesignKind::from_assignment const fn(assignment: &fforest_claim::measurand::causal::Assignment) -> Self
fn fforest_claim::EndpointChoice::as_str const fn(self) -> &'static str
fn fforest_claim::EpistemicFold::to_env_json fn(&self) -> alloc::vec::Vec<u8>
fn fforest_claim::ExactBoxInterval::new fn(lo: fforest_core::units::exact::ExactQty, hi: fforest_core::units::exact::ExactQty) -> core::result::Result<Self, fforest_core::refusal::Refusal>
fn fforest_claim::FloorTable::h_min fn(&self, family_tag: &str) -> fforest_core::units::ratio::Ratio
fn fforest_claim::FloorTable::load fn(bytes: &[u8]) -> core::result::Result<Self, fforest_claim::uu::RefClassLoadError>
fn fforest_claim::FloorTable::rows fn(&self) -> alloc::vec::Vec<fforest_claim::uu::UuFloorRow>
fn fforest_claim::JointBoxDomain::digest fn(&self) -> core::result::Result<fforest_core::ids::Digest32, fforest_core::refusal::Refusal>
fn fforest_claim::JointBoxDomain::from_claims fn(normalized: &fforest_claim::robust::NormalizedContrast, claims_by_id: &alloc::collections::btree::map::BTreeMap<fforest_core::ids::ClaimId, &fforest_claim::claim::Claim>) -> core::option::Option<Self>
fn fforest_claim::JointBoxDomain::from_p8_bytes fn(bytes: &[u8]) -> core::result::Result<Self, fforest_core::refusal::Refusal>
fn fforest_claim::JointBoxDomain::new fn(bounds: alloc::collections::btree::map::BTreeMap<fforest_core::ids::Digest32, fforest_claim::robust::ExactBoxInterval>) -> core::result::Result<Self, fforest_core::refusal::Refusal>
fn fforest_claim::JointBoxDomain::p8_bytes fn(&self) -> core::result::Result<alloc::vec::Vec<u8>, fforest_core::refusal::Refusal>
fn fforest_claim::KnowledgeState::as_str const fn(self) -> &'static str
fn fforest_claim::KnowledgeState::join fn(self, other: Self) -> Self
fn fforest_claim::KnowledgeState::permits_number const fn(self) -> bool
fn fforest_claim::NoClaimAllowlist::load fn(bytes: &[u8]) -> core::result::Result<Self, fforest_claim::envelope_summary::noclaim::AllowlistLoadError>
fn fforest_claim::NoClaimFlags::encode_json fn(&self) -> alloc::vec::Vec<u8>
fn fforest_claim::NoClaimTemplate::compute_digest fn(verb: &fforest_core::ids::VerbId, template: &str) -> fforest_core::ids::Digest32
fn fforest_claim::NoClaimTemplate::new fn(verb: fforest_core::ids::VerbId, template: impl core::convert::Into<alloc::string::String>) -> Self
fn fforest_claim::NonDecisionReason::as_str const fn(self) -> &'static str
fn fforest_claim::NormalizedExpression::digest fn(&self) -> core::result::Result<fforest_core::ids::Digest32, fforest_core::refusal::Refusal>
fn fforest_claim::NormalizedExpression::eval_point_exact fn(&self, point: &alloc::collections::btree::map::BTreeMap<fforest_core::ids::Digest32, fforest_core::units::exact::ExactQty>) -> core::result::Result<fforest_core::units::ratio::Ratio, fforest_core::refusal::Refusal>
fn fforest_claim::NormalizedExpression::from_p8_bytes fn(bytes: &[u8]) -> core::result::Result<Self, fforest_core::refusal::Refusal>
fn fforest_claim::NormalizedExpression::p8_bytes fn(&self) -> core::result::Result<alloc::vec::Vec<u8>, fforest_core::refusal::Refusal>
fn fforest_claim::NormalizedExpression::validate fn(&self) -> core::result::Result<(), fforest_core::refusal::Refusal>
fn fforest_claim::RefClassLoadError::code fn(&self) -> fforest_core::refusal::RefusalCode
fn fforest_claim::RefClassLoadError::exit fn(&self) -> fforest_core::refusal::ExitCode
fn fforest_claim::RefClassRegistry::get fn(&self, id: &fforest_core::ids::RefClassId) -> core::option::Option<&fforest_claim::uu::RefClassRow>
fn fforest_claim::RefClassRegistry::is_empty fn(&self) -> bool
fn fforest_claim::RefClassRegistry::list fn(&self) -> &[fforest_claim::uu::RefClassRow]
fn fforest_claim::RefClassRegistry::load fn(bytes: &[u8]) -> core::result::Result<Self, fforest_claim::uu::RefClassLoadError>
fn fforest_claim::RefClassRow::validate fn(&self) -> core::result::Result<(), fforest_core::canonical::Error>
fn fforest_claim::Rendered::is_value const fn(&self) -> bool
fn fforest_claim::Rendered::to_value fn(&self) -> fforest_core::canonical::Value
fn fforest_claim::SystemText::from_segments impl<'a> fforest_claim::envelope_summary::noclaim::SystemText<'a> :: fn(segments: alloc::vec::Vec<fforest_claim::envelope_summary::noclaim::TextSegment<'a>>) -> Self
fn fforest_claim::SystemText::plain impl<'a> fforest_claim::envelope_summary::noclaim::SystemText<'a> :: fn(text: &'a str) -> Self
fn fforest_claim::TransformCap::assertion fn(transform: fforest_core::ids::Digest32) -> Self
fn fforest_claim::TransformCap::ceiling fn(&self) -> &fforest_core::units::evidence::EvidenceClass
fn fforest_claim::TransformCap::enclosure_certified const fn(&self) -> bool
fn fforest_claim::TransformCap::leaf fn(transform: fforest_core::ids::Digest32, ceiling: fforest_core::units::evidence::EvidenceClass, enclosure_certified: bool) -> Self
fn fforest_claim::TransformCap::transform const fn(&self) -> fforest_core::ids::Digest32
fn fforest_claim::UuFloorRow::validate fn(&self) -> core::result::Result<(), fforest_core::canonical::Error>
fn fforest_claim::UuKind::as_str const fn(self) -> &'static str
fn fforest_claim::UuKind::of_term fn(term: &fforest_claim::uu::UuTerm) -> Self
fn fforest_claim::VerifiedHumanAct::act const fn(&self) -> fforest_core::ids::HumanActId
fn fforest_claim::VerifiedHumanAct::scope const fn(&self) -> fforest_core::ids::Digest32
fn fforest_claim::VerifiedHumanAct::signer fn(&self) -> &fforest_core::ids::Principal
fn fforest_claim::VerifiedHumanAct::verified fn(act: fforest_core::ids::HumanActId, signer: fforest_core::ids::Principal, scope: fforest_core::ids::Digest32) -> Self
fn fforest_claim::absence::AbsenceError::code const fn(&self) -> fforest_core::refusal::RefusalCode
fn fforest_claim::absence::AbsenceError::locator fn(&self) -> alloc::string::String
fn fforest_claim::absence::AbsenceError::to_refusal fn(&self) -> fforest_core::refusal::Refusal
fn fforest_claim::absence::ClearanceOk::at fn(&self) -> fforest_core::time::ForestTime
fn fforest_claim::absence::ClearanceOk::coverage fn(&self) -> fforest_core::units::ratio::Ratio
fn fforest_claim::absence::ClearanceOk::expires fn(&self) -> fforest_core::time::ForestTime
fn fforest_claim::absence::ClearanceOk::sensitivity fn(&self) -> fforest_core::units::ratio::Ratio
fn fforest_claim::absence::ClearancePolicy::check fn(&self) -> core::result::Result<(), fforest_claim::absence::AbsenceError>
fn fforest_claim::absence::ClearancePolicy::new fn(q_min: fforest_core::units::ratio::Ratio, min_coverage: fforest_core::units::ratio::Ratio, decay: fforest_core::units::evidence::DecayLaw) -> core::result::Result<Self, fforest_claim::absence::AbsenceError>
fn fforest_claim::absence::ClearancePolicy::with_default_q_min fn(min_coverage: fforest_core::units::ratio::Ratio, decay: fforest_core::units::evidence::DecayLaw) -> core::result::Result<Self, fforest_claim::absence::AbsenceError>
fn fforest_claim::absence::Coverage::fraction fn(self) -> core::result::Result<fforest_core::units::ratio::Ratio, fforest_claim::absence::AbsenceError>
fn fforest_claim::absence::Coverage::new fn(surveyed_cm2: u64, unit_cm2: u64) -> core::result::Result<Self, fforest_claim::absence::AbsenceError>
fn fforest_claim::absence::ObservationModel::check fn(&self) -> core::result::Result<(), fforest_claim::absence::AbsenceError>
fn fforest_claim::absence::ObservationModel::digest fn(&self) -> core::result::Result<fforest_core::ids::Digest32, fforest_core::canonical::Error>
fn fforest_claim::absence::ObservationModel::new fn(q: fforest_core::units::ratio::Ratio, f: fforest_core::units::ratio::Ratio, correlated_group: core::option::Option<fforest_core::ids::Digest32>) -> core::result::Result<Self, fforest_claim::absence::AbsenceError>
fn fforest_claim::absence::OccupancyTransition::check fn(&self) -> core::result::Result<(), fforest_claim::absence::AbsenceError>
fn fforest_claim::absence::OccupancyTransition::digest fn(&self) -> core::result::Result<fforest_core::ids::Digest32, fforest_core::canonical::Error>
fn fforest_claim::absence::SurveyLikelihood::clearance_expires const fn(&self) -> fforest_core::time::ForestTime
fn fforest_claim::absence::SurveyLikelihood::effort const fn(&self) -> fforest_core::ids::Digest32
fn fforest_claim::absence::SurveyLikelihood::footprint fn(&self) -> &fforest_claim::claim::support::Support
fn fforest_claim::absence::SurveyLikelihood::new fn(observed: fforest_core::time::TimeInterval, footprint: fforest_claim::claim::support::Support, effort: fforest_core::ids::Digest32, observation_model: fforest_core::ids::Digest32, transition_model: core::option::Option<fforest_core::ids::Digest32>, clearance_expires: fforest_core::time::ForestTime) -> core::result::Result<Self, fforest_core::refusal::Refusal>
fn fforest_claim::absence::SurveyLikelihood::observation_model const fn(&self) -> fforest_core::ids::Digest32
fn fforest_claim::absence::SurveyLikelihood::observed const fn(&self) -> fforest_core::time::TimeInterval
fn fforest_claim::absence::SurveyLikelihood::transition_model const fn(&self) -> core::option::Option<fforest_core::ids::Digest32>
fn fforest_claim::absence::a4_occupancy_interval fn(meta: fforest_claim::claim::interval::IntervalMetadata) -> core::result::Result<fforest_claim::claim::interval::ClaimInterval, fforest_core::refusal::Refusal>
fn fforest_claim::absence::a4_occupancy_representation fn(meta: fforest_claim::claim::interval::IntervalMetadata) -> core::result::Result<fforest_claim::claim::representation::Representation, fforest_core::refusal::Refusal>
fn fforest_claim::absence::classify fn(f: &fforest_claim::absence::EffortFacts) -> core::result::Result<fforest_claim::claim::state::AbsenceClass, fforest_claim::absence::AbsenceError>
fn fforest_claim::absence::classify_partial_unit fn(facts: &fforest_claim::absence::EffortFacts, surveyed: &fforest_claim::claim::support::Support, unit: &fforest_claim::claim::support::Support, remainder: &fforest_claim::claim::support::Support, atoms: &dyn fforest_claim::claim::support::SupportAtoms) -> core::result::Result<alloc::vec::Vec<(fforest_claim::claim::support::Support, fforest_claim::claim::state::AbsenceClass, u64)>, fforest_core::refusal::Refusal>
fn fforest_claim::absence::clearance fn(facts: &fforest_claim::absence::ClearanceFacts, m: &fforest_claim::absence::ObservationModel, c: &fforest_claim::absence::ClearancePolicy, at: fforest_core::time::ForestTime) -> core::result::Result<fforest_claim::absence::ClearanceOk, fforest_claim::absence::AbsenceError>
fn fforest_claim::absence::clearance_survey fn(s: &fforest_claim::absence::SurveyLikelihood, m: &fforest_claim::absence::ObservationModel, c: &fforest_claim::absence::ClearancePolicy, unit: &fforest_claim::claim::support::Support, at: fforest_core::time::ForestTime, in_season: bool, observation: fforest_claim::absence::SurveyObservation, atoms: &dyn fforest_claim::claim::support::SupportAtoms) -> core::result::Result<fforest_claim::absence::ClearanceOk, fforest_core::refusal::Refusal>
fn fforest_claim::absence::decode_clearance_policy fn(bytes: &[u8]) -> core::result::Result<fforest_claim::absence::ClearancePolicy, fforest_core::refusal::Refusal>
fn fforest_claim::absence::default_expiry fn(observed: &fforest_core::time::TimeInterval, cal: &fforest_core::time::calendar::GrowthCalendar) -> core::result::Result<fforest_core::time::ForestTime, fforest_core::refusal::Refusal>
fn fforest_claim::absence::posterior_after_negative fn(prior: fforest_core::units::ratio::Ratio, m: &fforest_claim::absence::ObservationModel) -> core::result::Result<fforest_core::units::ratio::Ratio, fforest_claim::absence::AbsenceError>
fn fforest_claim::absence::posterior_repeats fn(prior: fforest_core::units::ratio::Ratio, visits: &[fforest_claim::absence::ObservationModel], joint: &[fforest_claim::absence::JointLawRow]) -> core::result::Result<fforest_core::units::ratio::Ratio, fforest_claim::absence::AbsenceError>
fn fforest_claim::absence::present_occupancy fn(p: fforest_core::units::ratio::Ratio, transition: core::option::Option<&fforest_claim::absence::OccupancyTransition>) -> core::result::Result<fforest_core::units::Interval<fforest_core::units::ratio::Ratio>, fforest_claim::absence::AbsenceError>
fn fforest_claim::absence::present_occupancy_interval fn(p: fforest_core::units::ratio::Ratio, transition: core::option::Option<&fforest_claim::absence::OccupancyTransition>, meta: fforest_claim::claim::interval::IntervalMetadata) -> core::result::Result<fforest_claim::claim::interval::ClaimInterval, fforest_core::refusal::Refusal>
fn fforest_claim::absence::propagate fn(p: fforest_core::units::ratio::Ratio, extinction: fforest_core::units::ratio::Ratio, colonization: fforest_core::units::ratio::Ratio) -> core::result::Result<fforest_core::units::ratio::Ratio, fforest_claim::absence::AbsenceError>
fn fforest_claim::absence::surveylik::decode fn(bytes: &[u8]) -> core::result::Result<fforest_claim::absence::SurveyLikelihood, fforest_core::refusal::Refusal>
fn fforest_claim::absence::surveylik::digest fn(s: &fforest_claim::absence::SurveyLikelihood) -> fforest_core::ids::Digest32
fn fforest_claim::absence::surveylik::encode fn(s: &fforest_claim::absence::SurveyLikelihood) -> alloc::vec::Vec<u8>
fn fforest_claim::assess fn(claim: &fforest_claim::claim::Claim, at: fforest_claim::claim::state::AssessAt, inputs: &[&fforest_claim::claim::assess::ClaimAssessment], ev: &fforest_claim::claim::assess::AssessEvidence<'_>) -> core::result::Result<fforest_claim::claim::assess::ClaimAssessment, fforest_core::refusal::Refusal>
fn fforest_claim::assess::CalibrationEvidence::baseline const fn(&self) -> core::option::Option<fforest_core::ids::ForecastId>
fn fforest_claim::assess::CalibrationEvidence::certificate const fn(&self) -> core::option::Option<fforest_core::ids::Digest32>
fn fforest_claim::assess::CalibrationEvidence::kind const fn(&self) -> fforest_claim::claim::assess::CalibEvidenceKind
fn fforest_claim::assess::CalibrationEvidence::record const fn(&self) -> fforest_core::ids::CalibRecordId
fn fforest_claim::assess::CalibrationEvidence::scope const fn(&self) -> fforest_core::ids::Digest32
fn fforest_claim::assess::CalibrationEvidence::segment const fn(&self) -> fforest_core::ids::Digest32
fn fforest_claim::assess::CalibrationEvidence::split const fn(&self) -> core::option::Option<fforest_core::ids::VintageSplitId>
fn fforest_claim::assess::CalibrationEvidence::verified fn(record: fforest_core::ids::CalibRecordId, kind: fforest_claim::claim::assess::CalibEvidenceKind, scope: fforest_core::ids::Digest32, segment: fforest_core::ids::Digest32, baseline: core::option::Option<fforest_core::ids::ForecastId>, split: core::option::Option<fforest_core::ids::VintageSplitId>, certificate: core::option::Option<fforest_core::ids::Digest32>) -> Self
fn fforest_claim::assess::ClaimAssessment::anchor fn(&self) -> &fforest_core::ids::Anchor
fn fforest_claim::assess::ClaimAssessment::as_of const fn(&self) -> fforest_core::time::ForestTime
fn fforest_claim::assess::ClaimAssessment::authority fn(&self) -> &fforest_claim::claim::assess::Authority
fn fforest_claim::assess::ClaimAssessment::calibration fn(&self) -> &[fforest_claim::claim::calibration::CalibrationFlag]
fn fforest_claim::assess::ClaimAssessment::claim const fn(&self) -> fforest_core::ids::ClaimId
fn fforest_claim::assess::ClaimAssessment::color fn(&self) -> &fforest_core::units::color::Color
fn fforest_claim::assess::ClaimAssessment::digest fn(&self) -> fforest_core::ids::Digest32
fn fforest_claim::assess::ClaimAssessment::p8_bytes fn(&self) -> alloc::vec::Vec<u8>
fn fforest_claim::assess::ClaimAssessment::policy const fn(&self) -> fforest_core::ids::PolicyDigest
fn fforest_claim::assess::ClaimAssessment::state const fn(&self) -> fforest_claim::claim::state::KnowledgeState
fn fforest_claim::assess::VerifiedHumanAct::act const fn(&self) -> fforest_core::ids::HumanActId
fn fforest_claim::assess::VerifiedHumanAct::scope const fn(&self) -> fforest_core::ids::Digest32
fn fforest_claim::assess::VerifiedHumanAct::signer fn(&self) -> &fforest_core::ids::Principal
fn fforest_claim::assess::VerifiedHumanAct::verified fn(act: fforest_core::ids::HumanActId, signer: fforest_core::ids::Principal, scope: fforest_core::ids::Digest32) -> Self
fn fforest_claim::assess::assess fn(claim: &fforest_claim::claim::Claim, at: fforest_claim::claim::state::AssessAt, inputs: &[&fforest_claim::claim::assess::ClaimAssessment], ev: &fforest_claim::claim::assess::AssessEvidence<'_>) -> core::result::Result<fforest_claim::claim::assess::ClaimAssessment, fforest_core::refusal::Refusal>
fn fforest_claim::assess::claim_scope fn(claim: &fforest_claim::claim::Claim) -> fforest_core::ids::Digest32
fn fforest_claim::bound_contrast fn(req: &fforest_claim::robust::ContrastRequest, expr: &fforest_claim::robust::NormalizedExpression, domain: &fforest_claim::robust::JointBoxDomain, a_feasible: bool, b_feasible: bool) -> core::result::Result<fforest_claim::robust::RobustnessOutcome, fforest_core::refusal::Refusal>
fn fforest_claim::bound_contrast_finite fn(req: &fforest_claim::robust::ContrastRequest, expr: &fforest_claim::robust::NormalizedExpression, members: &[fforest_claim::robust::FiniteMember]) -> core::result::Result<fforest_claim::robust::RobustnessOutcome, fforest_core::refusal::Refusal>
fn fforest_claim::bound_contrast_over_boxes fn(req: &fforest_claim::robust::ContrastRequest, expr: &fforest_claim::robust::NormalizedExpression, cover: &[fforest_claim::robust::CoverBox]) -> core::result::Result<fforest_claim::robust::RobustnessOutcome, fforest_core::refusal::Refusal>
fn fforest_claim::catch_all_debit fn(h0: &fforest_core::units::ratio::Ratio, h_min: &fforest_core::units::ratio::Ratio) -> core::result::Result<fforest_core::units::ratio::Ratio, fforest_core::refusal::Refusal>
fn fforest_claim::check_aoa fn(claim: &fforest_claim::claim::Claim, source: core::option::Option<&dyn fforest_claim::guards::read::AoaSource>) -> core::result::Result<(), fforest_core::refusal::Refusal>
fn fforest_claim::check_ensemble_join fn(inputs: &[fforest_claim::derive::DeriveInput<'_>]) -> core::result::Result<(), fforest_core::refusal::Refusal>
fn fforest_claim::check_independence fn(assertion: &fforest_claim::claim::Claim, source: &fforest_claim::claim::Claim, graph: &alloc::collections::btree::map::BTreeMap<fforest_core::ids::ClaimId, &fforest_claim::claim::Claim>, selection: &fforest_claim::guards::read::SourceSelection, extra_assertion_roots: core::option::Option<&fforest_claim::guards::read::AncestorRoots>, extra_source_roots: core::option::Option<&fforest_claim::guards::read::AncestorRoots>) -> core::result::Result<(), fforest_core::refusal::Refusal>
fn fforest_claim::check_received_flags fn(bytes: &[u8]) -> core::result::Result<fforest_claim::envelope_summary::NoClaimFlags, fforest_core::refusal::Refusal>
fn fforest_claim::check_received_flags_quarantined fn(bytes: &[u8]) -> core::result::Result<fforest_claim::envelope_summary::NoClaimFlags, fforest_claim::envelope_summary::QuarantinedFlagViolation>
fn fforest_claim::check_uu fn(claim: &fforest_claim::claim::Claim, presented: &[&fforest_claim::uu::UuTerm], use_: &fforest_claim::guards::uu::DecisionUse, refclass: &fforest_claim::uu::RefClassRegistry, floors: &fforest_claim::uu::FloorTable) -> core::result::Result<(), fforest_core::refusal::Refusal>
fn fforest_claim::check_uu_with_verbs fn(claim: &fforest_claim::claim::Claim, presented: &[&fforest_claim::uu::UuTerm], use_: &fforest_claim::guards::uu::DecisionUse, refclass: &fforest_claim::uu::RefClassRegistry, floors: &fforest_claim::uu::FloorTable, verbs: &fforest_core::refusal::commands::VerbTable) -> core::result::Result<(), fforest_core::refusal::Refusal>
fn fforest_claim::check_world fn(claim: &fforest_claim::claim::Claim, verb_world: &fforest_core::ids::context::WorldKind, use_: fforest_claim::guards::read::ClaimUse) -> core::result::Result<(), fforest_core::refusal::Refusal>
fn fforest_claim::check_world_join fn(a: &fforest_core::ids::context::WorldKind, b: &fforest_core::ids::context::WorldKind) -> core::result::Result<fforest_core::ids::context::WorldKind, fforest_core::refusal::Refusal>
fn fforest_claim::claim::AbsenceClass::state fn(self) -> fforest_claim::claim::state::KnowledgeState
fn fforest_claim::claim::CalibrationEvidence::baseline const fn(&self) -> core::option::Option<fforest_core::ids::ForecastId>
fn fforest_claim::claim::CalibrationEvidence::certificate const fn(&self) -> core::option::Option<fforest_core::ids::Digest32>
fn fforest_claim::claim::CalibrationEvidence::kind const fn(&self) -> fforest_claim::claim::assess::CalibEvidenceKind
fn fforest_claim::claim::CalibrationEvidence::record const fn(&self) -> fforest_core::ids::CalibRecordId
fn fforest_claim::claim::CalibrationEvidence::scope const fn(&self) -> fforest_core::ids::Digest32
fn fforest_claim::claim::CalibrationEvidence::segment const fn(&self) -> fforest_core::ids::Digest32
fn fforest_claim::claim::CalibrationEvidence::split const fn(&self) -> core::option::Option<fforest_core::ids::VintageSplitId>
fn fforest_claim::claim::CalibrationEvidence::verified fn(record: fforest_core::ids::CalibRecordId, kind: fforest_claim::claim::assess::CalibEvidenceKind, scope: fforest_core::ids::Digest32, segment: fforest_core::ids::Digest32, baseline: core::option::Option<fforest_core::ids::ForecastId>, split: core::option::Option<fforest_core::ids::VintageSplitId>, certificate: core::option::Option<fforest_core::ids::Digest32>) -> Self
fn fforest_claim::claim::Claim::enclosure_certified const fn(&self) -> bool
fn fforest_claim::claim::Claim::evidence fn(&self) -> &fforest_core::units::evidence::EvidenceClass
fn fforest_claim::claim::Claim::new fn(draft: fforest_claim::claim::ClaimDraft, inputs: &[&fforest_claim::claim::Claim], cap: fforest_claim::claim::TransformCap) -> core::result::Result<Self, fforest_core::refusal::Refusal>
fn fforest_claim::claim::Claim::verify fn(&self) -> core::result::Result<(), fforest_core::refusal::Refusal>
fn fforest_claim::claim::ClaimAssessment::anchor fn(&self) -> &fforest_core::ids::Anchor
fn fforest_claim::claim::ClaimAssessment::as_of const fn(&self) -> fforest_core::time::ForestTime
fn fforest_claim::claim::ClaimAssessment::authority fn(&self) -> &fforest_claim::claim::assess::Authority
fn fforest_claim::claim::ClaimAssessment::calibration fn(&self) -> &[fforest_claim::claim::calibration::CalibrationFlag]
fn fforest_claim::claim::ClaimAssessment::claim const fn(&self) -> fforest_core::ids::ClaimId
fn fforest_claim::claim::ClaimAssessment::color fn(&self) -> &fforest_core::units::color::Color
fn fforest_claim::claim::ClaimAssessment::digest fn(&self) -> fforest_core::ids::Digest32
fn fforest_claim::claim::ClaimAssessment::p8_bytes fn(&self) -> alloc::vec::Vec<u8>
fn fforest_claim::claim::ClaimAssessment::policy const fn(&self) -> fforest_core::ids::PolicyDigest
fn fforest_claim::claim::ClaimAssessment::state const fn(&self) -> fforest_claim::claim::state::KnowledgeState
fn fforest_claim::claim::ClaimCard::class fn(&self) -> &fforest_core::units::evidence::EvidenceClass
fn fforest_claim::claim::ClaimCard::id const fn(&self) -> fforest_core::ids::ClaimId
fn fforest_claim::claim::ClaimCard::p8_bytes fn(&self) -> alloc::vec::Vec<u8>
fn fforest_claim::claim::ClaimCard::range fn(&self) -> core::option::Option<&fforest_claim::claim::interval::ClaimInterval>
fn fforest_claim::claim::ClaimCard::render fn(claim: &fforest_claim::claim::Claim, assessment: &fforest_claim::claim::assess::ClaimAssessment) -> Self
fn fforest_claim::claim::ClaimCard::state const fn(&self) -> fforest_claim::claim::state::KnowledgeState
fn fforest_claim::claim::ClaimCard::unit const fn(&self) -> fforest_core::units::MeasUnit
fn fforest_claim::claim::ClaimCard::uu fn(&self) -> core::option::Option<&fforest_claim::uu::UuTerm>
fn fforest_claim::claim::ClaimInterval::conditioning fn(&self) -> fforest_core::ids::Digest32
fn fforest_claim::claim::ClaimInterval::contains fn(&self, value: fforest_core::units::exact::ExactQty) -> core::result::Result<bool, fforest_claim::claim::interval::IntervalError>
fn fforest_claim::claim::ClaimInterval::ends fn(&self) -> fforest_claim::claim::interval::IntervalEnds
fn fforest_claim::claim::ClaimInterval::horizon fn(&self) -> fforest_core::time::TimeInterval
fn fforest_claim::claim::ClaimInterval::kind fn(&self) -> fforest_claim::claim::interval::IntervalKind
fn fforest_claim::claim::ClaimInterval::level fn(&self) -> core::option::Option<fforest_core::units::ratio::Ratio>
fn fforest_claim::claim::ClaimInterval::metadata fn(&self) -> &fforest_claim::claim::interval::IntervalMetadata
fn fforest_claim::claim::ClaimInterval::method fn(&self) -> fforest_core::ids::Digest32
fn fforest_claim::claim::ClaimInterval::new fn(ends: fforest_claim::claim::interval::IntervalEnds, kind: fforest_claim::claim::interval::IntervalKind, level: core::option::Option<fforest_core::units::ratio::Ratio>, metadata: fforest_claim::claim::interval::IntervalMetadata, unit: fforest_core::units::MeasUnit) -> core::result::Result<Self, fforest_claim::claim::interval::IntervalError>
fn fforest_claim::claim::ClaimInterval::population fn(&self) -> fforest_core::ids::Digest32
fn fforest_claim::claim::ClaimInterval::require fn(&self, expected: fforest_claim::claim::interval::IntervalKind) -> core::result::Result<&Self, fforest_claim::claim::interval::IntervalError>
fn fforest_claim::claim::ClaimInterval::require_refusal fn(&self, expected: fforest_claim::claim::interval::IntervalKind) -> core::result::Result<&Self, fforest_core::refusal::Refusal>
fn fforest_claim::claim::ClaimInterval::scope fn(&self) -> fforest_claim::claim::interval::IntervalScope
fn fforest_claim::claim::ClaimInterval::target fn(&self) -> fforest_core::ids::Digest32
fn fforest_claim::claim::ClaimInterval::unit fn(&self) -> fforest_core::units::MeasUnit
fn fforest_claim::claim::ClaimShapeError::data_refusal fn(&self) -> fforest_core::refusal::Refusal
fn fforest_claim::claim::ClaimShapeError::usage_refusal fn(&self) -> fforest_core::refusal::Refusal
fn fforest_claim::claim::CodeClass::class fn(&self) -> &fforest_core::ids::CodeClassId
fn fforest_claim::claim::CodeClass::code fn(&self) -> &fforest_core::ids::CodeId
fn fforest_claim::claim::CodeClass::from_p8 fn(bytes: &[u8], table: &fforest_claim::claim::representation::CodeClassTable) -> core::result::Result<Self, fforest_core::refusal::Refusal>
fn fforest_claim::claim::CodeClass::new fn(class: fforest_core::ids::CodeClassId, code: fforest_core::ids::CodeId, table: &fforest_claim::claim::representation::CodeClassTable) -> core::result::Result<Self, fforest_claim::claim::representation::ClaimShapeError>
fn fforest_claim::claim::CodeClass::p8_bytes fn(&self) -> alloc::vec::Vec<u8>
fn fforest_claim::claim::CodeClassTable::codes fn(&self, class: &fforest_core::ids::CodeClassId) -> core::option::Option<&alloc::collections::btree::set::BTreeSet<fforest_core::ids::CodeId>>
fn fforest_claim::claim::CodeClassTable::contains fn(&self, class: &fforest_core::ids::CodeClassId, code: &fforest_core::ids::CodeId) -> bool
fn fforest_claim::claim::CodeClassTable::new fn(rows: alloc::vec::Vec<(fforest_core::ids::CodeClassId, alloc::collections::btree::set::BTreeSet<fforest_core::ids::CodeId>)>) -> core::result::Result<Self, fforest_claim::claim::representation::ClaimShapeError>
fn fforest_claim::claim::IntervalKind::as_str const fn(self) -> &'static str
fn fforest_claim::claim::KnowledgeState::as_str const fn(self) -> &'static str
fn fforest_claim::claim::KnowledgeState::join fn(self, other: Self) -> Self
fn fforest_claim::claim::KnowledgeState::permits_number const fn(self) -> bool
fn fforest_claim::claim::PreparedProvenance::into_parts fn(self) -> (fforest_claim::claim::provenance::ProvenanceNode, core::option::Option<alloc::vec::Vec<u8>>)
fn fforest_claim::claim::PreparedProvenance::node fn(&self) -> &fforest_claim::claim::provenance::ProvenanceNode
fn fforest_claim::claim::PreparedProvenance::resolve fn(&self) -> core::result::Result<fforest_claim::claim::provenance::ResolvedProvenance<'_>, fforest_claim::claim::provenance::ProvenanceError>
fn fforest_claim::claim::PreparedProvenance::spill_payload fn(&self) -> core::option::Option<&[u8]>
fn fforest_claim::claim::ProvenanceEdge::decode fn(bytes: &[u8]) -> core::result::Result<Self, fforest_claim::claim::provenance::ProvenanceError>
fn fforest_claim::claim::ProvenanceEdge::encode fn(self) -> [u8; 33]
fn fforest_claim::claim::ProvenanceError::code const fn(&self) -> u16
fn fforest_claim::claim::ProvenanceError::to_refusal fn(&self) -> fforest_core::refusal::Refusal
fn fforest_claim::claim::ProvenanceError::usage_refusal fn(&self) -> fforest_core::refusal::Refusal
fn fforest_claim::claim::ProvenanceNode::cas_edges fn(&self) -> core::option::Option<fforest_core::ids::Digest32>
fn fforest_claim::claim::ProvenanceNode::docs fn(&self) -> &[fforest_core::snapshot::DocRef]
fn fforest_claim::claim::ProvenanceNode::from_edges fn(edges: alloc::vec::Vec<fforest_claim::claim::provenance::ProvenanceEdge>, transform: fforest_core::ids::Digest32, human_acts: alloc::vec::Vec<fforest_core::ids::HumanActId>, docs: alloc::vec::Vec<fforest_core::snapshot::DocRef>) -> core::result::Result<fforest_claim::claim::provenance::PreparedProvenance, fforest_claim::claim::provenance::ProvenanceError>
fn fforest_claim::claim::ProvenanceNode::from_p8 fn(bytes: &[u8]) -> core::result::Result<Self, fforest_claim::claim::provenance::ProvenanceError>
fn fforest_claim::claim::ProvenanceNode::human_acts fn(&self) -> &[fforest_core::ids::HumanActId]
fn fforest_claim::claim::ProvenanceNode::inline_edges fn(&self) -> &[fforest_claim::claim::provenance::ProvenanceEdge]
fn fforest_claim::claim::ProvenanceNode::p8_bytes fn(&self) -> alloc::vec::Vec<u8>
fn fforest_claim::claim::ProvenanceNode::resolve fn<'a>(&'a self, spill_payload: core::option::Option<&[u8]>) -> core::result::Result<fforest_claim::claim::provenance::ResolvedProvenance<'a>, fforest_claim::claim::provenance::ProvenanceError>
fn fforest_claim::claim::ProvenanceNode::transform fn(&self) -> fforest_core::ids::Digest32
fn fforest_claim::claim::Representation::check fn(&self) -> core::result::Result<(), fforest_claim::claim::representation::ClaimShapeError>
fn fforest_claim::claim::Representation::check_unit fn(&self, expected: fforest_core::units::MeasUnit) -> core::result::Result<(), fforest_claim::claim::representation::ClaimShapeError>
fn fforest_claim::claim::Representation::from_canonical_value fn(value: &fforest_core::canonical::Value, table: &fforest_claim::claim::representation::CodeClassTable) -> core::result::Result<Self, fforest_claim::claim::representation::ClaimShapeError>
fn fforest_claim::claim::Representation::from_p8 fn(bytes: &[u8], table: &fforest_claim::claim::representation::CodeClassTable) -> core::result::Result<Self, fforest_core::refusal::Refusal>
fn fforest_claim::claim::Representation::p8_bytes fn(&self) -> core::result::Result<alloc::vec::Vec<u8>, fforest_claim::claim::representation::ClaimShapeError>
fn fforest_claim::claim::Representation::to_canonical_value fn(&self) -> core::result::Result<fforest_core::canonical::Value, fforest_claim::claim::representation::ClaimShapeError>
fn fforest_claim::claim::ResolvedProvenance::class_inputs impl fforest_claim::claim::provenance::ResolvedProvenance<'_> :: fn(&self) -> impl core::iter::traits::iterator::Iterator<Item = &fforest_claim::claim::provenance::ProvenanceEdge>
fn fforest_claim::claim::ResolvedProvenance::edges impl fforest_claim::claim::provenance::ResolvedProvenance<'_> :: fn(&self) -> &[fforest_claim::claim::provenance::ProvenanceEdge]
fn fforest_claim::claim::ResolvedProvenance::node impl fforest_claim::claim::provenance::ResolvedProvenance<'_> :: fn(&self) -> &fforest_claim::claim::provenance::ProvenanceNode
fn fforest_claim::claim::Support::new fn(landbase: core::option::Option<fforest_core::ids::LandbaseId>, space: fforest_claim::claim::support::SpatialSupport, time: fforest_claim::claim::support::TemporalSupport, cluster: core::option::Option<fforest_core::ids::ClusterId>) -> core::result::Result<Self, fforest_core::refusal::Refusal>
fn fforest_claim::claim::Support::validate fn(&self) -> core::result::Result<(), fforest_core::refusal::Refusal>
fn fforest_claim::claim::TransformCap::assertion fn(transform: fforest_core::ids::Digest32) -> Self
fn fforest_claim::claim::TransformCap::ceiling fn(&self) -> &fforest_core::units::evidence::EvidenceClass
fn fforest_claim::claim::TransformCap::enclosure_certified const fn(&self) -> bool
fn fforest_claim::claim::TransformCap::leaf fn(transform: fforest_core::ids::Digest32, ceiling: fforest_core::units::evidence::EvidenceClass, enclosure_certified: bool) -> Self
fn fforest_claim::claim::TransformCap::transform const fn(&self) -> fforest_core::ids::Digest32
fn fforest_claim::claim::VerifiedHumanAct::act const fn(&self) -> fforest_core::ids::HumanActId
fn fforest_claim::claim::VerifiedHumanAct::scope const fn(&self) -> fforest_core::ids::Digest32
fn fforest_claim::claim::VerifiedHumanAct::signer fn(&self) -> &fforest_core::ids::Principal
fn fforest_claim::claim::VerifiedHumanAct::verified fn(act: fforest_core::ids::HumanActId, signer: fforest_core::ids::Principal, scope: fforest_core::ids::Digest32) -> Self
fn fforest_claim::claim::assess fn(claim: &fforest_claim::claim::Claim, at: fforest_claim::claim::state::AssessAt, inputs: &[&fforest_claim::claim::assess::ClaimAssessment], ev: &fforest_claim::claim::assess::AssessEvidence<'_>) -> core::result::Result<fforest_claim::claim::assess::ClaimAssessment, fforest_core::refusal::Refusal>
fn fforest_claim::claim::assess::CalibrationEvidence::baseline const fn(&self) -> core::option::Option<fforest_core::ids::ForecastId>
fn fforest_claim::claim::assess::CalibrationEvidence::certificate const fn(&self) -> core::option::Option<fforest_core::ids::Digest32>
fn fforest_claim::claim::assess::CalibrationEvidence::kind const fn(&self) -> fforest_claim::claim::assess::CalibEvidenceKind
fn fforest_claim::claim::assess::CalibrationEvidence::record const fn(&self) -> fforest_core::ids::CalibRecordId
fn fforest_claim::claim::assess::CalibrationEvidence::scope const fn(&self) -> fforest_core::ids::Digest32
fn fforest_claim::claim::assess::CalibrationEvidence::segment const fn(&self) -> fforest_core::ids::Digest32
fn fforest_claim::claim::assess::CalibrationEvidence::split const fn(&self) -> core::option::Option<fforest_core::ids::VintageSplitId>
fn fforest_claim::claim::assess::CalibrationEvidence::verified fn(record: fforest_core::ids::CalibRecordId, kind: fforest_claim::claim::assess::CalibEvidenceKind, scope: fforest_core::ids::Digest32, segment: fforest_core::ids::Digest32, baseline: core::option::Option<fforest_core::ids::ForecastId>, split: core::option::Option<fforest_core::ids::VintageSplitId>, certificate: core::option::Option<fforest_core::ids::Digest32>) -> Self
fn fforest_claim::claim::assess::ClaimAssessment::anchor fn(&self) -> &fforest_core::ids::Anchor
fn fforest_claim::claim::assess::ClaimAssessment::as_of const fn(&self) -> fforest_core::time::ForestTime
fn fforest_claim::claim::assess::ClaimAssessment::authority fn(&self) -> &fforest_claim::claim::assess::Authority
fn fforest_claim::claim::assess::ClaimAssessment::calibration fn(&self) -> &[fforest_claim::claim::calibration::CalibrationFlag]
fn fforest_claim::claim::assess::ClaimAssessment::claim const fn(&self) -> fforest_core::ids::ClaimId
fn fforest_claim::claim::assess::ClaimAssessment::color fn(&self) -> &fforest_core::units::color::Color
fn fforest_claim::claim::assess::ClaimAssessment::digest fn(&self) -> fforest_core::ids::Digest32
fn fforest_claim::claim::assess::ClaimAssessment::p8_bytes fn(&self) -> alloc::vec::Vec<u8>
fn fforest_claim::claim::assess::ClaimAssessment::policy const fn(&self) -> fforest_core::ids::PolicyDigest
fn fforest_claim::claim::assess::ClaimAssessment::state const fn(&self) -> fforest_claim::claim::state::KnowledgeState
fn fforest_claim::claim::assess::VerifiedHumanAct::act const fn(&self) -> fforest_core::ids::HumanActId
fn fforest_claim::claim::assess::VerifiedHumanAct::scope const fn(&self) -> fforest_core::ids::Digest32
fn fforest_claim::claim::assess::VerifiedHumanAct::signer fn(&self) -> &fforest_core::ids::Principal
fn fforest_claim::claim::assess::VerifiedHumanAct::verified fn(act: fforest_core::ids::HumanActId, signer: fforest_core::ids::Principal, scope: fforest_core::ids::Digest32) -> Self
fn fforest_claim::claim::assess::assess fn(claim: &fforest_claim::claim::Claim, at: fforest_claim::claim::state::AssessAt, inputs: &[&fforest_claim::claim::assess::ClaimAssessment], ev: &fforest_claim::claim::assess::AssessEvidence<'_>) -> core::result::Result<fforest_claim::claim::assess::ClaimAssessment, fforest_core::refusal::Refusal>
fn fforest_claim::claim::assess::claim_scope fn(claim: &fforest_claim::claim::Claim) -> fforest_core::ids::Digest32
fn fforest_claim::claim::calibration::flag_from_unverified_score fn(locator: &str) -> core::result::Result<fforest_claim::claim::calibration::CalibrationFlag, fforest_core::refusal::Refusal>
fn fforest_claim::claim::calibration::hand_entered_score_refusal fn(locator: &str) -> fforest_core::refusal::Refusal
fn fforest_claim::claim::calibration::meet fn(inputs: &[&[fforest_claim::claim::calibration::CalibrationFlag]]) -> alloc::vec::Vec<fforest_claim::claim::calibration::CalibrationFlag>
fn fforest_claim::claim::card::ClaimCard::class fn(&self) -> &fforest_core::units::evidence::EvidenceClass
fn fforest_claim::claim::card::ClaimCard::id const fn(&self) -> fforest_core::ids::ClaimId
fn fforest_claim::claim::card::ClaimCard::p8_bytes fn(&self) -> alloc::vec::Vec<u8>
fn fforest_claim::claim::card::ClaimCard::range fn(&self) -> core::option::Option<&fforest_claim::claim::interval::ClaimInterval>
fn fforest_claim::claim::card::ClaimCard::render fn(claim: &fforest_claim::claim::Claim, assessment: &fforest_claim::claim::assess::ClaimAssessment) -> Self
fn fforest_claim::claim::card::ClaimCard::state const fn(&self) -> fforest_claim::claim::state::KnowledgeState
fn fforest_claim::claim::card::ClaimCard::unit const fn(&self) -> fforest_core::units::MeasUnit
fn fforest_claim::claim::card::ClaimCard::uu fn(&self) -> core::option::Option<&fforest_claim::uu::UuTerm>
fn fforest_claim::claim::claim_scope fn(claim: &fforest_claim::claim::Claim) -> fforest_core::ids::Digest32
fn fforest_claim::claim::codec::DecodedClaim::id fn(&self) -> fforest_core::ids::ClaimId
fn fforest_claim::claim::codec::DescriptiveInterval::hi const fn(&self) -> fforest_core::units::exact::ExactQty
fn fforest_claim::claim::codec::DescriptiveInterval::lo const fn(&self) -> fforest_core::units::exact::ExactQty
fn fforest_claim::claim::codec::DescriptiveInterval::new fn(lo: fforest_core::units::exact::ExactQty, hi: fforest_core::units::exact::ExactQty, unit: fforest_core::units::MeasUnit) -> core::result::Result<Self, fforest_claim::claim::representation::ClaimShapeError>
fn fforest_claim::claim::codec::DescriptiveInterval::unit const fn(&self) -> fforest_core::units::MeasUnit
fn fforest_claim::claim::codec::LegacyClaimV1::absence const fn(&self) -> core::option::Option<fforest_claim::claim::state::AbsenceClass>
fn fforest_claim::claim::codec::LegacyClaimV1::additivity fn(&self) -> &fforest_claim::claim::support::Additivity
fn fforest_claim::claim::codec::LegacyClaimV1::confidentiality fn(&self) -> &fforest_core::authz::Label
fn fforest_claim::claim::codec::LegacyClaimV1::determinism const fn(&self) -> fforest_core::kernelctl::DeterminismClass
fn fforest_claim::claim::codec::LegacyClaimV1::epistemic const fn(&self) -> fforest_claim::claim::EpistemicStatus
fn fforest_claim::claim::codec::LegacyClaimV1::evidence fn(&self) -> &fforest_core::units::evidence::EvidenceClass
fn fforest_claim::claim::codec::LegacyClaimV1::family fn(&self) -> &fforest_claim::measurand::MeasurandFamily
fn fforest_claim::claim::codec::LegacyClaimV1::forecast const fn(&self) -> core::option::Option<fforest_core::ids::ForecastRef>
fn fforest_claim::claim::codec::LegacyClaimV1::id const fn(&self) -> fforest_core::ids::ClaimId
fn fforest_claim::claim::codec::LegacyClaimV1::measurand fn(&self) -> &fforest_core::units::measurand::MeasurandId
fn fforest_claim::claim::codec::LegacyClaimV1::origin fn(&self) -> &fforest_core::ids::Principal
fn fforest_claim::claim::codec::LegacyClaimV1::provenance fn(&self) -> &fforest_claim::claim::provenance::ProvenanceNode
fn fforest_claim::claim::codec::LegacyClaimV1::qty fn(&self) -> &fforest_core::units::qty::QtySpec
fn fforest_claim::claim::codec::LegacyClaimV1::repr fn(&self) -> &fforest_claim::claim::codec::LegacyRepresentationV1
fn fforest_claim::claim::codec::LegacyClaimV1::subject const fn(&self) -> fforest_core::ids::SubjectRef
fn fforest_claim::claim::codec::LegacyClaimV1::supersedes const fn(&self) -> core::option::Option<fforest_core::ids::ClaimId>
fn fforest_claim::claim::codec::LegacyClaimV1::support fn(&self) -> &fforest_claim::claim::support::Support
fn fforest_claim::claim::codec::LegacyClaimV1::time fn(&self) -> &fforest_core::time::temporal::TemporalStamp
fn fforest_claim::claim::codec::LegacyClaimV1::uu fn(&self) -> core::option::Option<&fforest_claim::uu::UuTerm>
fn fforest_claim::claim::codec::LegacyClaimV1::validity fn(&self) -> &fforest_core::units::validity::ValidityBox
fn fforest_claim::claim::codec::LegacyClaimV1::world fn(&self) -> &fforest_core::ids::context::WorldKind
fn fforest_claim::claim::codec::cas_edges_root fn(sorted_edges: &[fforest_claim::claim::provenance::ProvenanceEdge]) -> core::result::Result<fforest_core::ids::Digest32, fforest_core::refusal::Refusal>
fn fforest_claim::claim::codec::claim_id_v1 fn(body_without_id: &[u8]) -> fforest_core::ids::ClaimId
fn fforest_claim::claim::codec::claim_id_v2 fn(body_without_id: &[u8]) -> fforest_core::ids::ClaimId
fn fforest_claim::claim::codec::decode fn(bytes: &[u8]) -> core::result::Result<fforest_claim::claim::codec::DecodedClaim, fforest_core::refusal::Refusal>
fn fforest_claim::claim::codec::decode_absence_class fn(bytes: &[u8]) -> core::result::Result<fforest_claim::claim::state::AbsenceClass, fforest_core::refusal::Refusal>
fn fforest_claim::claim::codec::decode_calibration_flag fn(bytes: &[u8]) -> core::result::Result<fforest_claim::claim::calibration::CalibrationFlag, fforest_core::refusal::Refusal>
fn fforest_claim::claim::codec::decode_claim_interval fn(bytes: &[u8], unit: fforest_core::units::MeasUnit) -> core::result::Result<fforest_claim::claim::interval::ClaimInterval, fforest_core::refusal::Refusal>
fn fforest_claim::claim::codec::decode_dist_spec fn(bytes: &[u8]) -> core::result::Result<fforest_core::units::evidence::DistSpec, fforest_core::refusal::Refusal>
fn fforest_claim::claim::codec::decode_knowledge_state fn(bytes: &[u8]) -> core::result::Result<fforest_claim::claim::state::KnowledgeState, fforest_core::refusal::Refusal>
fn fforest_claim::claim::codec::decode_measurand_family fn(bytes: &[u8]) -> core::result::Result<fforest_claim::measurand::MeasurandFamily, fforest_core::refusal::Refusal>
fn fforest_claim::claim::codec::decode_not_calib_reason fn(bytes: &[u8]) -> core::result::Result<fforest_claim::claim::calibration::NotCalibReason, fforest_core::refusal::Refusal>
fn fforest_claim::claim::codec::decode_principal fn(bytes: &[u8]) -> core::result::Result<fforest_core::ids::Principal, fforest_core::refusal::Refusal>
fn fforest_claim::claim::codec::decode_provenance_node fn(bytes: &[u8]) -> core::result::Result<fforest_claim::claim::provenance::ProvenanceNode, fforest_core::refusal::Refusal>
fn fforest_claim::claim::codec::decode_qty_spec fn(bytes: &[u8]) -> core::result::Result<fforest_core::units::qty::QtySpec, fforest_core::refusal::Refusal>
fn fforest_claim::claim::codec::decode_uu_term fn(bytes: &[u8]) -> core::result::Result<fforest_claim::uu::UuTerm, fforest_core::refusal::Refusal>
fn fforest_claim::claim::codec::decode_validity_box fn(bytes: &[u8]) -> core::result::Result<fforest_core::units::validity::ValidityBox, fforest_core::refusal::Refusal>
fn fforest_claim::claim::codec::decode_verified fn(expected: fforest_core::ids::ClaimId, bytes: &[u8], table: &fforest_claim::claim::representation::CodeClassTable) -> core::result::Result<fforest_claim::claim::codec::DecodedClaim, fforest_core::refusal::Refusal>
fn fforest_claim::claim::codec::decode_with_table fn(bytes: &[u8], table: &fforest_claim::claim::representation::CodeClassTable) -> core::result::Result<fforest_claim::claim::codec::DecodedClaim, fforest_core::refusal::Refusal>
fn fforest_claim::claim::codec::decode_world_kind fn(bytes: &[u8]) -> core::result::Result<fforest_core::ids::context::WorldKind, fforest_core::refusal::Refusal>
fn fforest_claim::claim::codec::encode_absence_class fn(v: fforest_claim::claim::state::AbsenceClass) -> [u8; 1]
fn fforest_claim::claim::codec::encode_calibration_flag fn(v: &fforest_claim::claim::calibration::CalibrationFlag) -> alloc::vec::Vec<u8>
fn fforest_claim::claim::codec::encode_claim_interval fn(v: &fforest_claim::claim::interval::ClaimInterval) -> core::result::Result<alloc::vec::Vec<u8>, fforest_core::refusal::Refusal>
fn fforest_claim::claim::codec::encode_dist_spec fn(v: &fforest_core::units::evidence::DistSpec) -> core::result::Result<alloc::vec::Vec<u8>, fforest_core::refusal::Refusal>
fn fforest_claim::claim::codec::encode_knowledge_state fn(v: fforest_claim::claim::state::KnowledgeState) -> [u8; 1]
fn fforest_claim::claim::codec::encode_measurand_family fn(v: &fforest_claim::measurand::MeasurandFamily) -> core::result::Result<alloc::vec::Vec<u8>, fforest_core::refusal::Refusal>
fn fforest_claim::claim::codec::encode_not_calib_reason fn(v: fforest_claim::claim::calibration::NotCalibReason) -> [u8; 1]
fn fforest_claim::claim::codec::encode_principal fn(v: &fforest_core::ids::Principal) -> core::result::Result<alloc::vec::Vec<u8>, fforest_core::refusal::Refusal>
fn fforest_claim::claim::codec::encode_provenance_node fn(v: &fforest_claim::claim::provenance::ProvenanceNode) -> core::result::Result<alloc::vec::Vec<u8>, fforest_core::refusal::Refusal>
fn fforest_claim::claim::codec::encode_qty_spec fn(spec: &fforest_core::units::qty::QtySpec) -> core::result::Result<alloc::vec::Vec<u8>, fforest_core::refusal::Refusal>
fn fforest_claim::claim::codec::encode_uu_term fn(v: &fforest_claim::uu::UuTerm) -> core::result::Result<alloc::vec::Vec<u8>, fforest_core::refusal::Refusal>
fn fforest_claim::claim::codec::encode_v1 fn(c: &fforest_claim::claim::codec::LegacyClaimV1) -> alloc::vec::Vec<u8>
fn fforest_claim::claim::codec::encode_v2 fn(c: &fforest_claim::claim::Claim) -> core::result::Result<alloc::vec::Vec<u8>, fforest_core::refusal::Refusal>
fn fforest_claim::claim::codec::encode_validity_box fn(v: &fforest_core::units::validity::ValidityBox) -> core::result::Result<alloc::vec::Vec<u8>, fforest_core::refusal::Refusal>
fn fforest_claim::claim::codec::encode_world_kind fn(v: &fforest_core::ids::context::WorldKind) -> core::result::Result<alloc::vec::Vec<u8>, fforest_core::refusal::Refusal>
fn fforest_claim::claim::color::ColorComposition::color fn(&self) -> &fforest_core::units::color::Color
fn fforest_claim::claim::color::ColorComposition::datasets fn(&self) -> &[fforest_core::ids::Digest32]
fn fforest_claim::claim::color::ColorComposition::into_color fn(self) -> fforest_core::units::color::Color
fn fforest_claim::claim::color::compose fn(a: &fforest_core::units::color::Color, b: &fforest_core::units::color::Color, t: &fforest_claim::claim::color::TransformColor) -> fforest_core::units::color::Color
fn fforest_claim::claim::color::compose_all fn(inputs: &[&fforest_core::units::color::Color], transform: &fforest_claim::claim::color::TransformColor) -> core::result::Result<fforest_claim::claim::color::ColorComposition, fforest_claim::claim::color::ColorError>
fn fforest_claim::claim::color::rank const fn(c: &fforest_core::units::color::Color) -> u8
fn fforest_claim::claim::conservation::ConservationBalance::bases fn(&self) -> &fforest_core::units::BasisSet
fn fforest_claim::claim::conservation::ConservationBalance::input_count fn(&self) -> usize
fn fforest_claim::claim::conservation::ConservationBalance::kind fn(&self) -> fforest_core::refusal::conservation::ConservationKind
fn fforest_claim::claim::conservation::ConservationBalance::output_count fn(&self) -> usize
fn fforest_claim::claim::conservation::ConservationBalance::residual fn(&self) -> &fforest_core::money::wide::WideFrac
fn fforest_claim::claim::conservation::ConservationBalance::tolerance fn(&self) -> &fforest_core::units::bound::ExactValue
fn fforest_claim::claim::conservation::ConservationBalance::unit_definition fn(&self) -> &fforest_core::units::unit_registry::UnitRow
fn fforest_claim::claim::conservation::ConservationError::refusal fn(&self) -> core::option::Option<&fforest_core::refusal::Refusal>
fn fforest_claim::claim::conservation::check_conservation fn(kind: fforest_core::refusal::conservation::ConservationKind, inputs: &[fforest_core::units::bound::ExactValue], outputs: &[fforest_core::units::bound::ExactValue], tolerance: &fforest_core::units::bound::ExactValue, owner_code: core::option::Option<fforest_core::refusal::RefusalCode>, work: &mut fforest_core::money::wide::WorkBudget) -> core::result::Result<fforest_claim::claim::conservation::ConservationBalance, fforest_claim::claim::conservation::ConservationError>
fn fforest_claim::claim::conservation::check_conservation_residual fn(kind: fforest_core::refusal::conservation::ConservationKind, residual: &fforest_core::units::bound::ExactValue, tolerance: &fforest_core::units::bound::ExactValue, owner_code: core::option::Option<fforest_core::refusal::RefusalCode>, work: &mut fforest_core::money::wide::WorkBudget) -> core::result::Result<fforest_claim::claim::conservation::ConservationBalance, fforest_claim::claim::conservation::ConservationError>
fn fforest_claim::claim::disclosure fn(claim: &fforest_claim::claim::Claim) -> core::result::Result<(), fforest_core::refusal::Refusal>
fn fforest_claim::claim::disclosure_assessed fn(claim: &fforest_claim::claim::Claim, assessment: &fforest_claim::claim::assess::ClaimAssessment, ancestors: &alloc::collections::btree::map::BTreeMap<fforest_core::ids::ClaimId, &fforest_claim::claim::Claim>) -> core::result::Result<(), fforest_core::refusal::Refusal>
fn fforest_claim::claim::evidence::above_assumed fn(c: &fforest_core::units::evidence::EvidenceClass) -> bool
fn fforest_claim::claim::evidence::compare fn(a: &fforest_core::units::evidence::EvidenceClass, b: &fforest_core::units::evidence::EvidenceClass) -> core::option::Option<core::cmp::Ordering>
fn fforest_claim::claim::evidence::compose fn<'a>(inputs: impl core::iter::traits::collect::IntoIterator<Item = (fforest_claim::claim::evidence::EdgeKind, &'a fforest_core::units::evidence::EvidenceClass)>, ceiling: &fforest_core::units::evidence::EvidenceClass) -> fforest_core::units::evidence::EvidenceClass
fn fforest_claim::claim::evidence::meet fn(a: &fforest_core::units::evidence::EvidenceClass, b: &fforest_core::units::evidence::EvidenceClass) -> fforest_core::units::evidence::EvidenceClass
fn fforest_claim::claim::evidence::meet_all fn<'a>(it: impl core::iter::traits::collect::IntoIterator<Item = &'a fforest_core::units::evidence::EvidenceClass>) -> core::option::Option<fforest_core::units::evidence::EvidenceClass>
fn fforest_claim::claim::guard::disclosure fn(claim: &fforest_claim::claim::Claim) -> core::result::Result<(), fforest_core::refusal::Refusal>
fn fforest_claim::claim::guard::disclosure_assessed fn(claim: &fforest_claim::claim::Claim, assessment: &fforest_claim::claim::assess::ClaimAssessment, ancestors: &alloc::collections::btree::map::BTreeMap<fforest_core::ids::ClaimId, &fforest_claim::claim::Claim>) -> core::result::Result<(), fforest_core::refusal::Refusal>
fn fforest_claim::claim::guard::render_with_grade fn(claim: &fforest_claim::claim::Claim, assessment: &fforest_claim::claim::assess::ClaimAssessment, grade: fforest_claim::claim::guard::Grade, ancestors: &alloc::collections::btree::map::BTreeMap<fforest_core::ids::ClaimId, &fforest_claim::claim::Claim>) -> core::result::Result<fforest_claim::guards::read::Rendered, fforest_core::refusal::Refusal>
fn fforest_claim::claim::interval::ClaimInterval::conditioning fn(&self) -> fforest_core::ids::Digest32
fn fforest_claim::claim::interval::ClaimInterval::contains fn(&self, value: fforest_core::units::exact::ExactQty) -> core::result::Result<bool, fforest_claim::claim::interval::IntervalError>
fn fforest_claim::claim::interval::ClaimInterval::ends fn(&self) -> fforest_claim::claim::interval::IntervalEnds
fn fforest_claim::claim::interval::ClaimInterval::horizon fn(&self) -> fforest_core::time::TimeInterval
fn fforest_claim::claim::interval::ClaimInterval::kind fn(&self) -> fforest_claim::claim::interval::IntervalKind
fn fforest_claim::claim::interval::ClaimInterval::level fn(&self) -> core::option::Option<fforest_core::units::ratio::Ratio>
fn fforest_claim::claim::interval::ClaimInterval::metadata fn(&self) -> &fforest_claim::claim::interval::IntervalMetadata
fn fforest_claim::claim::interval::ClaimInterval::method fn(&self) -> fforest_core::ids::Digest32
fn fforest_claim::claim::interval::ClaimInterval::new fn(ends: fforest_claim::claim::interval::IntervalEnds, kind: fforest_claim::claim::interval::IntervalKind, level: core::option::Option<fforest_core::units::ratio::Ratio>, metadata: fforest_claim::claim::interval::IntervalMetadata, unit: fforest_core::units::MeasUnit) -> core::result::Result<Self, fforest_claim::claim::interval::IntervalError>
fn fforest_claim::claim::interval::ClaimInterval::population fn(&self) -> fforest_core::ids::Digest32
fn fforest_claim::claim::interval::ClaimInterval::require fn(&self, expected: fforest_claim::claim::interval::IntervalKind) -> core::result::Result<&Self, fforest_claim::claim::interval::IntervalError>
fn fforest_claim::claim::interval::ClaimInterval::require_refusal fn(&self, expected: fforest_claim::claim::interval::IntervalKind) -> core::result::Result<&Self, fforest_core::refusal::Refusal>
fn fforest_claim::claim::interval::ClaimInterval::scope fn(&self) -> fforest_claim::claim::interval::IntervalScope
fn fforest_claim::claim::interval::ClaimInterval::target fn(&self) -> fforest_core::ids::Digest32
fn fforest_claim::claim::interval::ClaimInterval::unit fn(&self) -> fforest_core::units::MeasUnit
fn fforest_claim::claim::interval::IntervalError::data_refusal fn(&self) -> fforest_core::refusal::Refusal
fn fforest_claim::claim::interval::IntervalError::usage_refusal fn(&self) -> fforest_core::refusal::Refusal
fn fforest_claim::claim::interval::IntervalKind::as_str const fn(self) -> &'static str
fn fforest_claim::claim::map fn(claim: &fforest_claim::claim::Claim, card: &fforest_core::units::cards::ConversionCard) -> core::result::Result<fforest_claim::claim::Claim, fforest_core::refusal::Refusal>
fn fforest_claim::claim::map::map fn(claim: &fforest_claim::claim::Claim, card: &fforest_core::units::cards::ConversionCard) -> core::result::Result<fforest_claim::claim::Claim, fforest_core::refusal::Refusal>
fn fforest_claim::claim::map::map_edition fn(claim: &fforest_claim::claim::Claim, card: &fforest_core::units::cards::ConversionCard, book: &dyn fforest_core::units::application::CardBook) -> core::result::Result<fforest_claim::claim::Claim, fforest_core::refusal::Refusal>
fn fforest_claim::claim::map::map_registered fn(claim: &fforest_claim::claim::Claim, card_id: &fforest_core::ids::CardId, book: &dyn fforest_core::units::application::CardBook) -> core::result::Result<fforest_claim::claim::Claim, fforest_core::refusal::Refusal>
fn fforest_claim::claim::map::map_request fn(claim: &fforest_claim::claim::Claim, request: &fforest_claim::claim::map::MapRequest, book: &dyn fforest_core::units::application::CardBook) -> core::result::Result<fforest_claim::claim::Claim, fforest_core::refusal::Refusal>
fn fforest_claim::claim::map::map_with_context fn(claim: &fforest_claim::claim::Claim, card: &fforest_core::units::cards::ConversionCard, book: &dyn fforest_core::units::application::CardBook, registry: &fforest_core::units::unit_registry::UnitRegistry, input_assessment: core::option::Option<&fforest_claim::claim::assess::ClaimAssessment>, at: core::option::Option<fforest_claim::claim::state::AssessAt>, facts: core::option::Option<&fforest_claim::claim::assess::StateFacts>, verb_scope: core::option::Option<&fforest_claim::derive::VerbScope>, target_family: core::option::Option<&fforest_claim::measurand::MeasurandFamily>) -> core::result::Result<fforest_claim::claim::map::MapOutcome, fforest_core::refusal::Refusal>
fn fforest_claim::claim::map::units_map_json fn(claim: &fforest_claim::claim::Claim, card_id: &fforest_core::ids::CardId, book: &dyn fforest_core::units::application::CardBook, dry_run: bool) -> core::result::Result<alloc::vec::Vec<u8>, fforest_core::refusal::Refusal>
fn fforest_claim::claim::map::units_map_request_json fn(claim: &fforest_claim::claim::Claim, request: &fforest_claim::claim::map::MapRequest, book: &dyn fforest_core::units::application::CardBook, dry_run: bool) -> core::result::Result<alloc::vec::Vec<u8>, fforest_core::refusal::Refusal>
fn fforest_claim::claim::map_edition fn(claim: &fforest_claim::claim::Claim, card: &fforest_core::units::cards::ConversionCard, book: &dyn fforest_core::units::application::CardBook) -> core::result::Result<fforest_claim::claim::Claim, fforest_core::refusal::Refusal>
fn fforest_claim::claim::map_registered fn(claim: &fforest_claim::claim::Claim, card_id: &fforest_core::ids::CardId, book: &dyn fforest_core::units::application::CardBook) -> core::result::Result<fforest_claim::claim::Claim, fforest_core::refusal::Refusal>
fn fforest_claim::claim::map_request fn(claim: &fforest_claim::claim::Claim, request: &fforest_claim::claim::map::MapRequest, book: &dyn fforest_core::units::application::CardBook) -> core::result::Result<fforest_claim::claim::Claim, fforest_core::refusal::Refusal>
fn fforest_claim::claim::map_with_context fn(claim: &fforest_claim::claim::Claim, card: &fforest_core::units::cards::ConversionCard, book: &dyn fforest_core::units::application::CardBook, registry: &fforest_core::units::unit_registry::UnitRegistry, input_assessment: core::option::Option<&fforest_claim::claim::assess::ClaimAssessment>, at: core::option::Option<fforest_claim::claim::state::AssessAt>, facts: core::option::Option<&fforest_claim::claim::assess::StateFacts>, verb_scope: core::option::Option<&fforest_claim::derive::VerbScope>, target_family: core::option::Option<&fforest_claim::measurand::MeasurandFamily>) -> core::result::Result<fforest_claim::claim::map::MapOutcome, fforest_core::refusal::Refusal>
fn fforest_claim::claim::provenance::PreparedProvenance::into_parts fn(self) -> (fforest_claim::claim::provenance::ProvenanceNode, core::option::Option<alloc::vec::Vec<u8>>)
fn fforest_claim::claim::provenance::PreparedProvenance::node fn(&self) -> &fforest_claim::claim::provenance::ProvenanceNode
fn fforest_claim::claim::provenance::PreparedProvenance::resolve fn(&self) -> core::result::Result<fforest_claim::claim::provenance::ResolvedProvenance<'_>, fforest_claim::claim::provenance::ProvenanceError>
fn fforest_claim::claim::provenance::PreparedProvenance::spill_payload fn(&self) -> core::option::Option<&[u8]>
fn fforest_claim::claim::provenance::ProvenanceEdge::decode fn(bytes: &[u8]) -> core::result::Result<Self, fforest_claim::claim::provenance::ProvenanceError>
fn fforest_claim::claim::provenance::ProvenanceEdge::encode fn(self) -> [u8; 33]
fn fforest_claim::claim::provenance::ProvenanceError::code const fn(&self) -> u16
fn fforest_claim::claim::provenance::ProvenanceError::to_refusal fn(&self) -> fforest_core::refusal::Refusal
fn fforest_claim::claim::provenance::ProvenanceError::usage_refusal fn(&self) -> fforest_core::refusal::Refusal
fn fforest_claim::claim::provenance::ProvenanceNode::cas_edges fn(&self) -> core::option::Option<fforest_core::ids::Digest32>
fn fforest_claim::claim::provenance::ProvenanceNode::docs fn(&self) -> &[fforest_core::snapshot::DocRef]
fn fforest_claim::claim::provenance::ProvenanceNode::from_edges fn(edges: alloc::vec::Vec<fforest_claim::claim::provenance::ProvenanceEdge>, transform: fforest_core::ids::Digest32, human_acts: alloc::vec::Vec<fforest_core::ids::HumanActId>, docs: alloc::vec::Vec<fforest_core::snapshot::DocRef>) -> core::result::Result<fforest_claim::claim::provenance::PreparedProvenance, fforest_claim::claim::provenance::ProvenanceError>
fn fforest_claim::claim::provenance::ProvenanceNode::from_p8 fn(bytes: &[u8]) -> core::result::Result<Self, fforest_claim::claim::provenance::ProvenanceError>
fn fforest_claim::claim::provenance::ProvenanceNode::human_acts fn(&self) -> &[fforest_core::ids::HumanActId]
fn fforest_claim::claim::provenance::ProvenanceNode::inline_edges fn(&self) -> &[fforest_claim::claim::provenance::ProvenanceEdge]
fn fforest_claim::claim::provenance::ProvenanceNode::p8_bytes fn(&self) -> alloc::vec::Vec<u8>
fn fforest_claim::claim::provenance::ProvenanceNode::resolve fn<'a>(&'a self, spill_payload: core::option::Option<&[u8]>) -> core::result::Result<fforest_claim::claim::provenance::ResolvedProvenance<'a>, fforest_claim::claim::provenance::ProvenanceError>
fn fforest_claim::claim::provenance::ProvenanceNode::transform fn(&self) -> fforest_core::ids::Digest32
fn fforest_claim::claim::provenance::ResolvedProvenance::class_inputs impl fforest_claim::claim::provenance::ResolvedProvenance<'_> :: fn(&self) -> impl core::iter::traits::iterator::Iterator<Item = &fforest_claim::claim::provenance::ProvenanceEdge>
fn fforest_claim::claim::provenance::ResolvedProvenance::edges impl fforest_claim::claim::provenance::ResolvedProvenance<'_> :: fn(&self) -> &[fforest_claim::claim::provenance::ProvenanceEdge]
fn fforest_claim::claim::provenance::ResolvedProvenance::node impl fforest_claim::claim::provenance::ResolvedProvenance<'_> :: fn(&self) -> &fforest_claim::claim::provenance::ProvenanceNode
fn fforest_claim::claim::provenance::cas_edges_root fn(edges: &[fforest_claim::claim::provenance::ProvenanceEdge]) -> core::result::Result<fforest_core::ids::Digest32, fforest_claim::claim::provenance::ProvenanceError>
fn fforest_claim::claim::provenance::decode_edges fn(payload: &[u8]) -> core::result::Result<alloc::vec::Vec<fforest_claim::claim::provenance::ProvenanceEdge>, fforest_claim::claim::provenance::ProvenanceError>
fn fforest_claim::claim::provenance::encode_edges fn(edges: &[fforest_claim::claim::provenance::ProvenanceEdge]) -> core::result::Result<alloc::vec::Vec<u8>, fforest_claim::claim::provenance::ProvenanceError>
fn fforest_claim::claim::render_with_grade fn(claim: &fforest_claim::claim::Claim, assessment: &fforest_claim::claim::assess::ClaimAssessment, grade: fforest_claim::claim::guard::Grade, ancestors: &alloc::collections::btree::map::BTreeMap<fforest_core::ids::ClaimId, &fforest_claim::claim::Claim>) -> core::result::Result<fforest_claim::guards::read::Rendered, fforest_core::refusal::Refusal>
fn fforest_claim::claim::representation::ClaimShapeError::data_refusal fn(&self) -> fforest_core::refusal::Refusal
fn fforest_claim::claim::representation::ClaimShapeError::usage_refusal fn(&self) -> fforest_core::refusal::Refusal
fn fforest_claim::claim::representation::CodeClass::class fn(&self) -> &fforest_core::ids::CodeClassId
fn fforest_claim::claim::representation::CodeClass::code fn(&self) -> &fforest_core::ids::CodeId
fn fforest_claim::claim::representation::CodeClass::from_p8 fn(bytes: &[u8], table: &fforest_claim::claim::representation::CodeClassTable) -> core::result::Result<Self, fforest_core::refusal::Refusal>
fn fforest_claim::claim::representation::CodeClass::new fn(class: fforest_core::ids::CodeClassId, code: fforest_core::ids::CodeId, table: &fforest_claim::claim::representation::CodeClassTable) -> core::result::Result<Self, fforest_claim::claim::representation::ClaimShapeError>
fn fforest_claim::claim::representation::CodeClass::p8_bytes fn(&self) -> alloc::vec::Vec<u8>
fn fforest_claim::claim::representation::CodeClassTable::codes fn(&self, class: &fforest_core::ids::CodeClassId) -> core::option::Option<&alloc::collections::btree::set::BTreeSet<fforest_core::ids::CodeId>>
fn fforest_claim::claim::representation::CodeClassTable::contains fn(&self, class: &fforest_core::ids::CodeClassId, code: &fforest_core::ids::CodeId) -> bool
fn fforest_claim::claim::representation::CodeClassTable::new fn(rows: alloc::vec::Vec<(fforest_core::ids::CodeClassId, alloc::collections::btree::set::BTreeSet<fforest_core::ids::CodeId>)>) -> core::result::Result<Self, fforest_claim::claim::representation::ClaimShapeError>
fn fforest_claim::claim::representation::Representation::check fn(&self) -> core::result::Result<(), fforest_claim::claim::representation::ClaimShapeError>
fn fforest_claim::claim::representation::Representation::check_unit fn(&self, expected: fforest_core::units::MeasUnit) -> core::result::Result<(), fforest_claim::claim::representation::ClaimShapeError>
fn fforest_claim::claim::representation::Representation::from_canonical_value fn(value: &fforest_core::canonical::Value, table: &fforest_claim::claim::representation::CodeClassTable) -> core::result::Result<Self, fforest_claim::claim::representation::ClaimShapeError>
fn fforest_claim::claim::representation::Representation::from_p8 fn(bytes: &[u8], table: &fforest_claim::claim::representation::CodeClassTable) -> core::result::Result<Self, fforest_core::refusal::Refusal>
fn fforest_claim::claim::representation::Representation::p8_bytes fn(&self) -> core::result::Result<alloc::vec::Vec<u8>, fforest_claim::claim::representation::ClaimShapeError>
fn fforest_claim::claim::representation::Representation::to_canonical_value fn(&self) -> core::result::Result<fforest_core::canonical::Value, fforest_claim::claim::representation::ClaimShapeError>
fn fforest_claim::claim::state::AbsenceClass::state fn(self) -> fforest_claim::claim::state::KnowledgeState
fn fforest_claim::claim::state::KnowledgeState::as_str const fn(self) -> &'static str
fn fforest_claim::claim::state::KnowledgeState::join fn(self, other: Self) -> Self
fn fforest_claim::claim::state::KnowledgeState::permits_number const fn(self) -> bool
fn fforest_claim::claim::state::StateAssessment::at fn(&self) -> &fforest_claim::claim::state::AssessAt
fn fforest_claim::claim::state::StateAssessment::claim fn(&self) -> fforest_core::ids::ClaimId
fn fforest_claim::claim::state::StateAssessment::state fn(&self) -> fforest_claim::claim::state::KnowledgeState
fn fforest_claim::claim::state::assess_state fn(claim: fforest_core::ids::ClaimId, at: fforest_claim::claim::state::AssessAt, facts: &fforest_claim::claim::state::StateFacts, inputs: &[&fforest_claim::claim::state::StateAssessment]) -> core::result::Result<fforest_claim::claim::state::StateAssessment, fforest_claim::claim::state::AssessmentContextMismatch>
fn fforest_claim::claim::support::AmendmentProof::unchanged fn(&self, from: fforest_core::ids::LandbaseId, to: fforest_core::ids::LandbaseId, unit: &fforest_claim::claim::support::SpatialSupport) -> fforest_core::units::known::Known<bool>
fn fforest_claim::claim::support::CheckedCoverage::area_cm2 fn(&self) -> u64
fn fforest_claim::claim::support::CheckedCoverage::atoms fn(&self) -> &alloc::collections::btree::map::BTreeMap<fforest_claim::claim::support::AtomKey, u32>
fn fforest_claim::claim::support::CheckedCoverage::input_areas_cm2 fn(&self) -> &[u64]
fn fforest_claim::claim::support::CheckedCoverage::landbase fn(&self) -> fforest_core::ids::LandbaseId
fn fforest_claim::claim::support::CoarseSupport::grid fn(spec: &fforest_claim::claim::support::GridSpec, cell: u32) -> Self
fn fforest_claim::claim::support::FuzzedPoint::coarse fn(&self) -> &fforest_claim::claim::support::CoarseSupport
fn fforest_claim::claim::support::FuzzedPoint::grid fn(&self) -> core::option::Option<&fforest_claim::claim::support::GridSpec>
fn fforest_claim::claim::support::FuzzedPoint::new fn(coarse: fforest_claim::claim::support::CoarseSupport, grid: core::option::Option<&fforest_claim::claim::support::GridSpec>, radius_m: u32, swap_probability_ppm: u32) -> core::result::Result<Self, fforest_core::refusal::Refusal>
fn fforest_claim::claim::support::FuzzedPoint::radius_m fn(&self) -> u32
fn fforest_claim::claim::support::FuzzedPoint::swap_probability_ppm fn(&self) -> u32
fn fforest_claim::claim::support::LawfulSupport::combination fn(&self) -> &fforest_claim::claim::support::Combination
fn fforest_claim::claim::support::LawfulSupport::coverage fn(&self) -> core::option::Option<&fforest_claim::claim::support::CheckedCoverage>
fn fforest_claim::claim::support::LawfulSupport::evidence fn(&self) -> &fforest_core::units::evidence::EvidenceClass
fn fforest_claim::claim::support::LawfulSupport::target fn(&self) -> core::option::Option<&fforest_claim::claim::support::Support>
fn fforest_claim::claim::support::SpatialSupport::fuzzed_point fn(coarse: fforest_claim::claim::support::CoarseSupport, grid: core::option::Option<&fforest_claim::claim::support::GridSpec>, radius_m: u32, swap_probability_ppm: u32) -> core::result::Result<Self, fforest_core::refusal::Refusal>
fn fforest_claim::claim::support::Support::new fn(landbase: core::option::Option<fforest_core::ids::LandbaseId>, space: fforest_claim::claim::support::SpatialSupport, time: fforest_claim::claim::support::TemporalSupport, cluster: core::option::Option<fforest_core::ids::ClusterId>) -> core::result::Result<Self, fforest_core::refusal::Refusal>
fn fforest_claim::claim::support::Support::validate fn(&self) -> core::result::Result<(), fforest_core::refusal::Refusal>
fn fforest_claim::claim::support::SupportAtoms::atoms fn(&self, landbase: fforest_core::ids::LandbaseId, unit: &fforest_claim::claim::support::SpatialSupport, at: &fforest_claim::claim::support::TemporalSupport) -> fforest_core::units::known::Known<alloc::vec::Vec<(fforest_core::ids::CellId, u16, u32)>>
fn fforest_claim::claim::support::check fn(ops: &[fforest_claim::claim::support::Operand<'_>], op: fforest_claim::claim::support::SupportOp, to: core::option::Option<&fforest_claim::claim::support::Support>, atoms: &dyn fforest_claim::claim::support::SupportAtoms, amend: core::option::Option<&dyn fforest_claim::claim::support::AmendmentProof>) -> core::result::Result<fforest_claim::claim::support::CheckOk, (fforest_core::refusal::Refusal, fforest_claim::claim::support::LawfulPath)>
fn fforest_claim::claim::units_map_json fn(claim: &fforest_claim::claim::Claim, card_id: &fforest_core::ids::CardId, book: &dyn fforest_core::units::application::CardBook, dry_run: bool) -> core::result::Result<alloc::vec::Vec<u8>, fforest_core::refusal::Refusal>
fn fforest_claim::claim::units_map_request_json fn(claim: &fforest_claim::claim::Claim, request: &fforest_claim::claim::map::MapRequest, book: &dyn fforest_core::units::application::CardBook, dry_run: bool) -> core::result::Result<alloc::vec::Vec<u8>, fforest_core::refusal::Refusal>
fn fforest_claim::claim_absence_json fn(claim: &fforest_claim::claim::Claim, assessment: &fforest_claim::claim::assess::ClaimAssessment, verb_world: &fforest_core::ids::context::WorldKind, agent: &fforest_core::ids::AgentId, survey: core::option::Option<&fforest_claim::absence::SurveyLikelihood>, obs_model: core::option::Option<&fforest_claim::absence::ObservationModel>) -> core::result::Result<alloc::vec::Vec<u8>, fforest_core::refusal::Refusal>
fn fforest_claim::claim_finite_enclosure fn(claim: &fforest_claim::claim::Claim) -> core::option::Option<fforest_claim::robust::ExactBoxInterval>
fn fforest_claim::claim_refclass_list_json fn(registry: &fforest_claim::uu::RefClassRegistry) -> core::result::Result<alloc::vec::Vec<u8>, fforest_core::refusal::Refusal>
fn fforest_claim::claim_refclass_show_json fn(registry: &fforest_claim::uu::RefClassRegistry, id: &fforest_core::ids::RefClassId) -> core::result::Result<alloc::vec::Vec<u8>, fforest_core::refusal::Refusal>
fn fforest_claim::claim_required_cal_scope fn(claim: &fforest_claim::claim::Claim) -> fforest_claim::envelope_summary::CalCertScope
fn fforest_claim::claim_scope fn(claim: &fforest_claim::claim::Claim) -> fforest_core::ids::Digest32
fn fforest_claim::claim_show_json fn(claim: &fforest_claim::claim::Claim, assessment: &fforest_claim::claim::assess::ClaimAssessment, verb_world: &fforest_core::ids::context::WorldKind, as_of: core::option::Option<fforest_core::time::ForestTime>, view: fforest_claim::read::View, aoa: core::option::Option<&dyn fforest_claim::guards::read::AoaSource>) -> core::result::Result<alloc::vec::Vec<u8>, fforest_core::refusal::Refusal>
fn fforest_claim::claim_support_check_json fn(a: &fforest_claim::claim::Claim, b: &fforest_claim::claim::Claim, verb_world: &fforest_core::ids::context::WorldKind, op: fforest_claim::claim::support::SupportOp, to: core::option::Option<&fforest_claim::claim::support::Support>, atoms: &dyn fforest_claim::claim::support::SupportAtoms, amend: core::option::Option<&dyn fforest_claim::claim::support::AmendmentProof>) -> core::result::Result<alloc::vec::Vec<u8>, fforest_core::refusal::Refusal>
fn fforest_claim::claim_support_show_json fn(claim: &fforest_claim::claim::Claim, verb_world: &fforest_core::ids::context::WorldKind) -> core::result::Result<alloc::vec::Vec<u8>, fforest_core::refusal::Refusal>
fn fforest_claim::collect_value_selection_roots fn(claim: &fforest_claim::claim::Claim, graph: &alloc::collections::btree::map::BTreeMap<fforest_core::ids::ClaimId, &fforest_claim::claim::Claim>) -> fforest_claim::guards::read::AncestorRoots
fn fforest_claim::compute_box_proof fn(expr: &fforest_claim::robust::NormalizedExpression, domain: &fforest_claim::robust::JointBoxDomain) -> core::result::Result<core::result::Result<fforest_claim::robust::CheckedProof, alloc::vec::Vec<fforest_core::ids::Digest32>>, fforest_core::refusal::Refusal>
fn fforest_claim::derive fn(spec: fforest_claim::derive::DeriveSpec, inputs: &[fforest_claim::derive::DeriveInput<'_>], t: &fforest_claim::derive::Transform, verb: &fforest_claim::derive::VerbScope, attestations: &[fforest_claim::claim::assess::VerifiedHumanAct], ctx: &fforest_claim::derive::AssessmentContext<'_>) -> core::result::Result<fforest_claim::derive::Derived, fforest_core::refusal::Refusal>
fn fforest_claim::derive::DeriveInput::new impl<'a> fforest_claim::derive::DeriveInput<'a> :: const fn(claim: &'a fforest_claim::claim::Claim, assessment: &'a fforest_claim::claim::assess::ClaimAssessment, edge: fforest_claim::claim::evidence::EdgeKind) -> Self
fn fforest_claim::derive::DeriveInput::with_indices impl<'a> fforest_claim::derive::DeriveInput<'a> :: const fn(self, indices: &'a [u64]) -> Self
fn fforest_claim::derive::DesignKind::from_assignment const fn(assignment: &fforest_claim::measurand::causal::Assignment) -> Self
fn fforest_claim::derive::check_ensemble_join fn(inputs: &[fforest_claim::derive::DeriveInput<'_>]) -> core::result::Result<(), fforest_core::refusal::Refusal>
fn fforest_claim::derive::check_world_join fn(a: &fforest_core::ids::context::WorldKind, b: &fforest_core::ids::context::WorldKind) -> core::result::Result<fforest_core::ids::context::WorldKind, fforest_core::refusal::Refusal>
fn fforest_claim::derive::derive fn(spec: fforest_claim::derive::DeriveSpec, inputs: &[fforest_claim::derive::DeriveInput<'_>], t: &fforest_claim::derive::Transform, verb: &fforest_claim::derive::VerbScope, attestations: &[fforest_claim::claim::assess::VerifiedHumanAct], ctx: &fforest_claim::derive::AssessmentContext<'_>) -> core::result::Result<fforest_claim::derive::Derived, fforest_core::refusal::Refusal>
fn fforest_claim::derive_contrast_claim fn(normalized: &fforest_claim::robust::NormalizedContrast, outcome: &fforest_claim::robust::RobustnessOutcome, prov: &fforest_claim::robust::ContrastProvenanceInputs<'_>) -> core::result::Result<fforest_claim::derive::Derived, fforest_core::refusal::Refusal>
fn fforest_claim::envelope_summary::AllowlistLoadError::code fn(&self) -> fforest_core::refusal::RefusalCode
fn fforest_claim::envelope_summary::AllowlistLoadError::exit fn(&self) -> fforest_core::refusal::ExitCode
fn fforest_claim::envelope_summary::CalCertScope::compute fn(horizon: fforest_core::units::Interval<fforest_core::time::ForestTime>, metrics: &[fforest_core::ids::Digest32], population: fforest_core::ids::Digest32, segment: fforest_core::ids::Digest32) -> Self
fn fforest_claim::envelope_summary::CalCertScope::compute_interval fn(horizon: fforest_core::time::TimeInterval, metrics: &[fforest_core::ids::Digest32], population: fforest_core::ids::Digest32, segment: fforest_core::ids::Digest32) -> Self
fn fforest_claim::envelope_summary::CalCertScope::digest const fn(self) -> fforest_core::ids::Digest32
fn fforest_claim::envelope_summary::CalibKind::as_str const fn(self) -> &'static str
fn fforest_claim::envelope_summary::CalibKind::of_flag fn(flag: &fforest_claim::claim::calibration::CalibrationFlag) -> Self
fn fforest_claim::envelope_summary::EpistemicFold::to_env_json fn(&self) -> alloc::vec::Vec<u8>
fn fforest_claim::envelope_summary::NoClaimAllowlist::load fn(bytes: &[u8]) -> core::result::Result<Self, fforest_claim::envelope_summary::noclaim::AllowlistLoadError>
fn fforest_claim::envelope_summary::NoClaimFlags::encode_json fn(&self) -> alloc::vec::Vec<u8>
fn fforest_claim::envelope_summary::NoClaimTemplate::compute_digest fn(verb: &fforest_core::ids::VerbId, template: &str) -> fforest_core::ids::Digest32
fn fforest_claim::envelope_summary::NoClaimTemplate::new fn(verb: fforest_core::ids::VerbId, template: impl core::convert::Into<alloc::string::String>) -> Self
fn fforest_claim::envelope_summary::NonDecisionReason::as_str const fn(self) -> &'static str
fn fforest_claim::envelope_summary::SystemText::from_segments impl<'a> fforest_claim::envelope_summary::noclaim::SystemText<'a> :: fn(segments: alloc::vec::Vec<fforest_claim::envelope_summary::noclaim::TextSegment<'a>>) -> Self
fn fforest_claim::envelope_summary::SystemText::plain impl<'a> fforest_claim::envelope_summary::noclaim::SystemText<'a> :: fn(text: &'a str) -> Self
fn fforest_claim::envelope_summary::UuKind::as_str const fn(self) -> &'static str
fn fforest_claim::envelope_summary::UuKind::of_term fn(term: &fforest_claim::uu::UuTerm) -> Self
fn fforest_claim::envelope_summary::check_received_flags fn(bytes: &[u8]) -> core::result::Result<fforest_claim::envelope_summary::NoClaimFlags, fforest_core::refusal::Refusal>
fn fforest_claim::envelope_summary::check_received_flags_quarantined fn(bytes: &[u8]) -> core::result::Result<fforest_claim::envelope_summary::NoClaimFlags, fforest_claim::envelope_summary::QuarantinedFlagViolation>
fn fforest_claim::envelope_summary::claim_required_cal_scope fn(claim: &fforest_claim::claim::Claim) -> fforest_claim::envelope_summary::CalCertScope
fn fforest_claim::envelope_summary::lint_template fn(template: &fforest_claim::envelope_summary::noclaim::NoClaimTemplate, allowlist: &fforest_claim::envelope_summary::noclaim::NoClaimAllowlist) -> core::result::Result<(), fforest_core::refusal::Refusal>
fn fforest_claim::envelope_summary::lint_text fn(text: &fforest_claim::envelope_summary::noclaim::SystemText<'_>, allowlist: &fforest_claim::envelope_summary::noclaim::NoClaimAllowlist) -> core::result::Result<(), fforest_core::refusal::Refusal>
fn fforest_claim::envelope_summary::nfc_case_fold fn(s: &str) -> alloc::vec::Vec<char>
fn fforest_claim::envelope_summary::noclaim::AllowlistLoadError::code fn(&self) -> fforest_core::refusal::RefusalCode
fn fforest_claim::envelope_summary::noclaim::AllowlistLoadError::exit fn(&self) -> fforest_core::refusal::ExitCode
fn fforest_claim::envelope_summary::noclaim::NoClaimAllowlist::load fn(bytes: &[u8]) -> core::result::Result<Self, fforest_claim::envelope_summary::noclaim::AllowlistLoadError>
fn fforest_claim::envelope_summary::noclaim::NoClaimTemplate::compute_digest fn(verb: &fforest_core::ids::VerbId, template: &str) -> fforest_core::ids::Digest32
fn fforest_claim::envelope_summary::noclaim::NoClaimTemplate::new fn(verb: fforest_core::ids::VerbId, template: impl core::convert::Into<alloc::string::String>) -> Self
fn fforest_claim::envelope_summary::noclaim::SystemText::from_segments impl<'a> fforest_claim::envelope_summary::noclaim::SystemText<'a> :: fn(segments: alloc::vec::Vec<fforest_claim::envelope_summary::noclaim::TextSegment<'a>>) -> Self
fn fforest_claim::envelope_summary::noclaim::SystemText::plain impl<'a> fforest_claim::envelope_summary::noclaim::SystemText<'a> :: fn(text: &'a str) -> Self
fn fforest_claim::envelope_summary::noclaim::lint_template fn(template: &fforest_claim::envelope_summary::noclaim::NoClaimTemplate, allowlist: &fforest_claim::envelope_summary::noclaim::NoClaimAllowlist) -> core::result::Result<(), fforest_core::refusal::Refusal>
fn fforest_claim::envelope_summary::noclaim::lint_text fn(text: &fforest_claim::envelope_summary::noclaim::SystemText<'_>, allowlist: &fforest_claim::envelope_summary::noclaim::NoClaimAllowlist) -> core::result::Result<(), fforest_core::refusal::Refusal>
fn fforest_claim::envelope_summary::noclaim::nfc_case_fold fn(s: &str) -> alloc::vec::Vec<char>
fn fforest_claim::envelope_summary::noclaim::normalize_nfc fn(s: &str) -> alloc::string::String
fn fforest_claim::envelope_summary::normalize_nfc fn(s: &str) -> alloc::string::String
fn fforest_claim::envelope_summary::summarize fn(data: &[(&fforest_claim::claim::Claim, &fforest_claim::claim::assess::ClaimAssessment)], world: &fforest_core::ids::context::WorldKind, inputs: &fforest_claim::envelope_summary::FoldInputs) -> fforest_claim::envelope_summary::EpistemicFold
fn fforest_claim::envelope_summary::summarize_checked fn(data: &[(&fforest_claim::claim::Claim, &fforest_claim::claim::assess::ClaimAssessment)], world: &fforest_core::ids::context::WorldKind, inputs: &fforest_claim::envelope_summary::FoldInputs, required_scope: core::option::Option<fforest_claim::envelope_summary::CalCertScope>, uu_check: (&fforest_claim::uu::RefClassRegistry, &fforest_claim::uu::FloorTable, &fforest_claim::guards::uu::DecisionUse)) -> fforest_claim::envelope_summary::EpistemicFold
fn fforest_claim::envelope_summary::summarize_for_scope fn(data: &[(&fforest_claim::claim::Claim, &fforest_claim::claim::assess::ClaimAssessment)], world: &fforest_core::ids::context::WorldKind, inputs: &fforest_claim::envelope_summary::FoldInputs, required_scope: fforest_claim::envelope_summary::CalCertScope) -> fforest_claim::envelope_summary::EpistemicFold
fn fforest_claim::gaussian_false_conflict_rate fn(diff_threshold: fforest_core::units::exact::ExactQty, law: &fforest_claim::guards::read::JointErrorLaw) -> core::option::Option<f64>
fn fforest_claim::guards::AncestorRoots::extend_from fn(&mut self, other: &Self)
fn fforest_claim::guards::AoaSource::verdict fn(&self, aoa: fforest_core::ids::AoaId) -> fforest_claim::guards::read::AoaVerdict
fn fforest_claim::guards::Rendered::is_value const fn(&self) -> bool
fn fforest_claim::guards::Rendered::to_value fn(&self) -> fforest_core::canonical::Value
fn fforest_claim::guards::check_aoa fn(claim: &fforest_claim::claim::Claim, source: core::option::Option<&dyn fforest_claim::guards::read::AoaSource>) -> core::result::Result<(), fforest_core::refusal::Refusal>
fn fforest_claim::guards::check_independence fn(assertion: &fforest_claim::claim::Claim, source: &fforest_claim::claim::Claim, graph: &alloc::collections::btree::map::BTreeMap<fforest_core::ids::ClaimId, &fforest_claim::claim::Claim>, selection: &fforest_claim::guards::read::SourceSelection, extra_assertion_roots: core::option::Option<&fforest_claim::guards::read::AncestorRoots>, extra_source_roots: core::option::Option<&fforest_claim::guards::read::AncestorRoots>) -> core::result::Result<(), fforest_core::refusal::Refusal>
fn fforest_claim::guards::check_uu fn(claim: &fforest_claim::claim::Claim, presented: &[&fforest_claim::uu::UuTerm], use_: &fforest_claim::guards::uu::DecisionUse, refclass: &fforest_claim::uu::RefClassRegistry, floors: &fforest_claim::uu::FloorTable) -> core::result::Result<(), fforest_core::refusal::Refusal>
fn fforest_claim::guards::check_uu_with_verbs fn(claim: &fforest_claim::claim::Claim, presented: &[&fforest_claim::uu::UuTerm], use_: &fforest_claim::guards::uu::DecisionUse, refclass: &fforest_claim::uu::RefClassRegistry, floors: &fforest_claim::uu::FloorTable, verbs: &fforest_core::refusal::commands::VerbTable) -> core::result::Result<(), fforest_core::refusal::Refusal>
fn fforest_claim::guards::check_world fn(claim: &fforest_claim::claim::Claim, verb_world: &fforest_core::ids::context::WorldKind, use_: fforest_claim::guards::read::ClaimUse) -> core::result::Result<(), fforest_core::refusal::Refusal>
fn fforest_claim::guards::collect_value_selection_roots fn(claim: &fforest_claim::claim::Claim, graph: &alloc::collections::btree::map::BTreeMap<fforest_core::ids::ClaimId, &fforest_claim::claim::Claim>) -> fforest_claim::guards::read::AncestorRoots
fn fforest_claim::guards::gaussian_false_conflict_rate fn(diff_threshold: fforest_core::units::exact::ExactQty, law: &fforest_claim::guards::read::JointErrorLaw) -> core::option::Option<f64>
fn fforest_claim::guards::is_absolute_probability fn(claim: &fforest_claim::claim::Claim) -> bool
fn fforest_claim::guards::joint_difference fn(a: &fforest_claim::claim::Claim, b: &fforest_claim::claim::Claim, law: &fforest_claim::guards::read::JointErrorLaw) -> core::result::Result<fforest_claim::guards::read::ConflictVerdict, fforest_core::refusal::Refusal>
fn fforest_claim::guards::normal_two_sided_p fn(z_abs: fforest_core::units::ratio::Ratio) -> f64
fn fforest_claim::guards::parse_world_id fn(raw: &str, id_rows: &[fforest_core::ids::IdRow], roster: &fforest_claim::guards::read::WorldRoster) -> core::result::Result<fforest_core::ids::context::WorldKind, fforest_core::refusal::Refusal>
fn fforest_claim::guards::read::AncestorRoots::extend_from fn(&mut self, other: &Self)
fn fforest_claim::guards::read::AoaSource::verdict fn(&self, aoa: fforest_core::ids::AoaId) -> fforest_claim::guards::read::AoaVerdict
fn fforest_claim::guards::read::Rendered::is_value const fn(&self) -> bool
fn fforest_claim::guards::read::Rendered::to_value fn(&self) -> fforest_core::canonical::Value
fn fforest_claim::guards::read::check_aoa fn(claim: &fforest_claim::claim::Claim, source: core::option::Option<&dyn fforest_claim::guards::read::AoaSource>) -> core::result::Result<(), fforest_core::refusal::Refusal>
fn fforest_claim::guards::read::check_independence fn(assertion: &fforest_claim::claim::Claim, source: &fforest_claim::claim::Claim, graph: &alloc::collections::btree::map::BTreeMap<fforest_core::ids::ClaimId, &fforest_claim::claim::Claim>, selection: &fforest_claim::guards::read::SourceSelection, extra_assertion_roots: core::option::Option<&fforest_claim::guards::read::AncestorRoots>, extra_source_roots: core::option::Option<&fforest_claim::guards::read::AncestorRoots>) -> core::result::Result<(), fforest_core::refusal::Refusal>
fn fforest_claim::guards::read::check_world fn(claim: &fforest_claim::claim::Claim, verb_world: &fforest_core::ids::context::WorldKind, use_: fforest_claim::guards::read::ClaimUse) -> core::result::Result<(), fforest_core::refusal::Refusal>
fn fforest_claim::guards::read::collect_value_selection_roots fn(claim: &fforest_claim::claim::Claim, graph: &alloc::collections::btree::map::BTreeMap<fforest_core::ids::ClaimId, &fforest_claim::claim::Claim>) -> fforest_claim::guards::read::AncestorRoots
fn fforest_claim::guards::read::gaussian_false_conflict_rate fn(diff_threshold: fforest_core::units::exact::ExactQty, law: &fforest_claim::guards::read::JointErrorLaw) -> core::option::Option<f64>
fn fforest_claim::guards::read::is_absolute_probability fn(claim: &fforest_claim::claim::Claim) -> bool
fn fforest_claim::guards::read::joint_difference fn(a: &fforest_claim::claim::Claim, b: &fforest_claim::claim::Claim, law: &fforest_claim::guards::read::JointErrorLaw) -> core::result::Result<fforest_claim::guards::read::ConflictVerdict, fforest_core::refusal::Refusal>
fn fforest_claim::guards::read::normal_two_sided_p fn(z_abs: fforest_core::units::ratio::Ratio) -> f64
fn fforest_claim::guards::read::parse_world_id fn(raw: &str, id_rows: &[fforest_core::ids::IdRow], roster: &fforest_claim::guards::read::WorldRoster) -> core::result::Result<fforest_core::ids::context::WorldKind, fforest_core::refusal::Refusal>
fn fforest_claim::guards::read::render_value fn(claim: &fforest_claim::claim::Claim, assessment: &fforest_claim::claim::assess::ClaimAssessment) -> fforest_claim::guards::read::Rendered
fn fforest_claim::guards::read::require_number fn(claim: &fforest_claim::claim::Claim, assessment: &fforest_claim::claim::assess::ClaimAssessment, observing_effort: &str, coarser_aggregate: &str, separating_measurement: &str) -> core::result::Result<fforest_claim::claim::card::ClaimCard, fforest_core::refusal::Refusal>
fn fforest_claim::guards::render_value fn(claim: &fforest_claim::claim::Claim, assessment: &fforest_claim::claim::assess::ClaimAssessment) -> fforest_claim::guards::read::Rendered
fn fforest_claim::guards::require_number fn(claim: &fforest_claim::claim::Claim, assessment: &fforest_claim::claim::assess::ClaimAssessment, observing_effort: &str, coarser_aggregate: &str, separating_measurement: &str) -> core::result::Result<fforest_claim::claim::card::ClaimCard, fforest_core::refusal::Refusal>
fn fforest_claim::guards::uu::check_uu fn(claim: &fforest_claim::claim::Claim, presented: &[&fforest_claim::uu::UuTerm], use_: &fforest_claim::guards::uu::DecisionUse, refclass: &fforest_claim::uu::RefClassRegistry, floors: &fforest_claim::uu::FloorTable) -> core::result::Result<(), fforest_core::refusal::Refusal>
fn fforest_claim::guards::uu::check_uu_with_verbs fn(claim: &fforest_claim::claim::Claim, presented: &[&fforest_claim::uu::UuTerm], use_: &fforest_claim::guards::uu::DecisionUse, refclass: &fforest_claim::uu::RefClassRegistry, floors: &fforest_claim::uu::FloorTable, verbs: &fforest_core::refusal::commands::VerbTable) -> core::result::Result<(), fforest_core::refusal::Refusal>
fn fforest_claim::is_absolute_probability fn(claim: &fforest_claim::claim::Claim) -> bool
fn fforest_claim::joint_difference fn(a: &fforest_claim::claim::Claim, b: &fforest_claim::claim::Claim, law: &fforest_claim::guards::read::JointErrorLaw) -> core::result::Result<fforest_claim::guards::read::ConflictVerdict, fforest_core::refusal::Refusal>
fn fforest_claim::lint_template fn(template: &fforest_claim::envelope_summary::noclaim::NoClaimTemplate, allowlist: &fforest_claim::envelope_summary::noclaim::NoClaimAllowlist) -> core::result::Result<(), fforest_core::refusal::Refusal>
fn fforest_claim::lint_text fn(text: &fforest_claim::envelope_summary::noclaim::SystemText<'_>, allowlist: &fforest_claim::envelope_summary::noclaim::NoClaimAllowlist) -> core::result::Result<(), fforest_core::refusal::Refusal>
fn fforest_claim::map fn(claim: &fforest_claim::claim::Claim, card: &fforest_core::units::cards::ConversionCard) -> core::result::Result<fforest_claim::claim::Claim, fforest_core::refusal::Refusal>
fn fforest_claim::map::map fn(claim: &fforest_claim::claim::Claim, card: &fforest_core::units::cards::ConversionCard) -> core::result::Result<fforest_claim::claim::Claim, fforest_core::refusal::Refusal>
fn fforest_claim::map::map_edition fn(claim: &fforest_claim::claim::Claim, card: &fforest_core::units::cards::ConversionCard, book: &dyn fforest_core::units::application::CardBook) -> core::result::Result<fforest_claim::claim::Claim, fforest_core::refusal::Refusal>
fn fforest_claim::map::map_registered fn(claim: &fforest_claim::claim::Claim, card_id: &fforest_core::ids::CardId, book: &dyn fforest_core::units::application::CardBook) -> core::result::Result<fforest_claim::claim::Claim, fforest_core::refusal::Refusal>
fn fforest_claim::map::map_request fn(claim: &fforest_claim::claim::Claim, request: &fforest_claim::claim::map::MapRequest, book: &dyn fforest_core::units::application::CardBook) -> core::result::Result<fforest_claim::claim::Claim, fforest_core::refusal::Refusal>
fn fforest_claim::map::map_with_context fn(claim: &fforest_claim::claim::Claim, card: &fforest_core::units::cards::ConversionCard, book: &dyn fforest_core::units::application::CardBook, registry: &fforest_core::units::unit_registry::UnitRegistry, input_assessment: core::option::Option<&fforest_claim::claim::assess::ClaimAssessment>, at: core::option::Option<fforest_claim::claim::state::AssessAt>, facts: core::option::Option<&fforest_claim::claim::assess::StateFacts>, verb_scope: core::option::Option<&fforest_claim::derive::VerbScope>, target_family: core::option::Option<&fforest_claim::measurand::MeasurandFamily>) -> core::result::Result<fforest_claim::claim::map::MapOutcome, fforest_core::refusal::Refusal>
fn fforest_claim::map::units_map_json fn(claim: &fforest_claim::claim::Claim, card_id: &fforest_core::ids::CardId, book: &dyn fforest_core::units::application::CardBook, dry_run: bool) -> core::result::Result<alloc::vec::Vec<u8>, fforest_core::refusal::Refusal>
fn fforest_claim::map::units_map_request_json fn(claim: &fforest_claim::claim::Claim, request: &fforest_claim::claim::map::MapRequest, book: &dyn fforest_core::units::application::CardBook, dry_run: bool) -> core::result::Result<alloc::vec::Vec<u8>, fforest_core::refusal::Refusal>
fn fforest_claim::map_edition fn(claim: &fforest_claim::claim::Claim, card: &fforest_core::units::cards::ConversionCard, book: &dyn fforest_core::units::application::CardBook) -> core::result::Result<fforest_claim::claim::Claim, fforest_core::refusal::Refusal>
fn fforest_claim::map_registered fn(claim: &fforest_claim::claim::Claim, card_id: &fforest_core::ids::CardId, book: &dyn fforest_core::units::application::CardBook) -> core::result::Result<fforest_claim::claim::Claim, fforest_core::refusal::Refusal>
fn fforest_claim::map_request fn(claim: &fforest_claim::claim::Claim, request: &fforest_claim::claim::map::MapRequest, book: &dyn fforest_core::units::application::CardBook) -> core::result::Result<fforest_claim::claim::Claim, fforest_core::refusal::Refusal>
fn fforest_claim::map_with_context fn(claim: &fforest_claim::claim::Claim, card: &fforest_core::units::cards::ConversionCard, book: &dyn fforest_core::units::application::CardBook, registry: &fforest_core::units::unit_registry::UnitRegistry, input_assessment: core::option::Option<&fforest_claim::claim::assess::ClaimAssessment>, at: core::option::Option<fforest_claim::claim::state::AssessAt>, facts: core::option::Option<&fforest_claim::claim::assess::StateFacts>, verb_scope: core::option::Option<&fforest_claim::derive::VerbScope>, target_family: core::option::Option<&fforest_claim::measurand::MeasurandFamily>) -> core::result::Result<fforest_claim::claim::map::MapOutcome, fforest_core::refusal::Refusal>
fn fforest_claim::measurand::causal::Assignment::unit fn(&self) -> &fforest_claim::measurand::causal::AssignUnit
fn fforest_claim::measurand::causal::CausalAdmission::ceiling fn(&self) -> &fforest_core::units::evidence::EvidenceClass
fn fforest_claim::measurand::causal::CausalAdmission::evidence_id fn(&self) -> fforest_core::ids::Digest32
fn fforest_claim::measurand::causal::CausalAdmission::paired_mean fn(&self, pairs: &[(fforest_core::units::bound::ExactValue, fforest_core::units::bound::ExactValue)], registry: &fforest_core::units::unit_registry::UnitRegistry, work: &mut fforest_core::money::wide::WorkBudget) -> core::result::Result<fforest_claim::measurand::causal::estimate::PairedEffect, fforest_claim::measurand::causal::estimate::EstimateError>
fn fforest_claim::measurand::causal::CausalAdmission::population fn(&self) -> fforest_core::ids::Digest32
fn fforest_claim::measurand::causal::CausalAdmission::record fn(&self) -> &fforest_claim::measurand::causal::CausalEvidence
fn fforest_claim::measurand::causal::CausalAdmission::source_population fn(&self) -> fforest_core::ids::Digest32
fn fforest_claim::measurand::causal::CausalEvidence::assignment fn(&self) -> &fforest_claim::measurand::causal::Assignment
fn fforest_claim::measurand::causal::CausalEvidence::comparator fn(&self) -> fforest_core::ids::Digest32
fn fforest_claim::measurand::causal::CausalEvidence::digest fn(&self) -> fforest_core::ids::Digest32
fn fforest_claim::measurand::causal::CausalEvidence::draft fn(&self) -> &fforest_claim::measurand::causal::CausalDraft
fn fforest_claim::measurand::causal::CausalEvidence::estimator fn(&self) -> fforest_core::ids::Digest32
fn fforest_claim::measurand::causal::CausalEvidence::horizon fn(&self) -> fforest_core::time::TimeInterval
fn fforest_claim::measurand::causal::CausalEvidence::identification fn(&self) -> &fforest_claim::measurand::causal::Identification
fn fforest_claim::measurand::causal::CausalEvidence::interference fn(&self) -> &fforest_claim::measurand::causal::Interference
fn fforest_claim::measurand::causal::CausalEvidence::new fn(draft: fforest_claim::measurand::causal::CausalDraft) -> core::result::Result<Self, fforest_core::canonical::Error>
fn fforest_claim::measurand::causal::CausalEvidence::outcome fn(&self) -> &fforest_core::units::measurand::MeasurandId
fn fforest_claim::measurand::causal::CausalEvidence::p8_bytes fn(&self) -> alloc::vec::Vec<u8>
fn fforest_claim::measurand::causal::CausalEvidence::population fn(&self) -> fforest_core::ids::Digest32
fn fforest_claim::measurand::causal::CausalEvidence::transport fn(&self) -> core::option::Option<fforest_core::ids::Digest32>
fn fforest_claim::measurand::causal::CausalEvidence::treatment fn(&self) -> fforest_core::ids::Digest32
fn fforest_claim::measurand::causal::CausalEvidence::uncertainty fn(&self) -> &fforest_claim::claim::interval::ClaimInterval
fn fforest_claim::measurand::causal::EstimateError::refusal fn(&self) -> core::option::Option<&fforest_core::refusal::Refusal>
fn fforest_claim::measurand::causal::PairedEffect::admission fn(&self) -> &fforest_claim::measurand::causal::CausalAdmission
fn fforest_claim::measurand::causal::PairedEffect::pair_count fn(&self) -> usize
fn fforest_claim::measurand::causal::PairedEffect::quantity fn(&self) -> &fforest_core::units::application::MeasuredQty
fn fforest_claim::measurand::causal::admit fn(record: &fforest_claim::measurand::causal::CausalEvidence, requested_population: fforest_core::ids::Digest32, overlap: core::option::Option<&fforest_claim::measurand::causal::OverlapResult>, transport: core::option::Option<&fforest_claim::measurand::causal::TransportResult>) -> core::result::Result<fforest_claim::measurand::causal::CausalAdmission, fforest_core::refusal::Refusal>
fn fforest_claim::measurand::causal::decode fn(bytes: &[u8]) -> core::result::Result<fforest_claim::measurand::causal::CausalEvidence, fforest_core::refusal::Refusal>
fn fforest_claim::measurand::causal::digest fn(record: &fforest_claim::measurand::causal::CausalEvidence) -> fforest_core::ids::Digest32
fn fforest_claim::measurand::causal::encode fn(record: &fforest_claim::measurand::causal::CausalEvidence) -> alloc::vec::Vec<u8>
fn fforest_claim::measurand::causal::paired_mean fn(outcome: &fforest_core::units::measurand::MeasurandId, pairs: &[(fforest_core::units::bound::ExactValue, fforest_core::units::bound::ExactValue)], registry: &fforest_core::units::unit_registry::UnitRegistry, work: &mut fforest_core::money::wide::WorkBudget) -> core::result::Result<fforest_core::units::application::MeasuredQty, fforest_claim::measurand::causal::estimate::EstimateError>
fn fforest_claim::measurand::change_family fn(from: &fforest_claim::measurand::MeasurandFamily, to: &fforest_claim::measurand::MeasurandFamily, via: core::option::Option<fforest_claim::measurand::FamilyTransform<'_>>) -> core::result::Result<(), fforest_core::refusal::Refusal>
fn fforest_claim::measurand::check_construction fn(family: &fforest_claim::measurand::MeasurandFamily, support: &fforest_claim::claim::support::Support, world: &fforest_core::ids::context::WorldKind, class: &fforest_core::units::evidence::EvidenceClass, causal: core::option::Option<&fforest_claim::measurand::causal::CausalAdmission>) -> core::result::Result<(), fforest_core::refusal::Refusal>
fn fforest_claim::measurand::check_mix fn(a: (&fforest_claim::measurand::MeasurandFamily, &fforest_core::units::measurand::MeasurandId), b: (&fforest_claim::measurand::MeasurandFamily, &fforest_core::units::measurand::MeasurandId), renderer: core::option::Option<&fforest_core::units::RuleEditionId>, mappings: &fforest_core::units::measurand::MappingIndex) -> core::result::Result<fforest_core::units::measurand::EditionMix, fforest_core::refusal::Refusal>
fn fforest_claim::measurand::contract_inherit fn(inputs: &[fforest_claim::measurand::ContractInput<'_>]) -> (fforest_core::units::evidence::EvidenceClass, alloc::vec::Vec<fforest_claim::claim::calibration::CalibrationFlag>)
fn fforest_claim::measurand::counterfactual_calibration fn() -> [fforest_claim::claim::calibration::CalibrationFlag; 1]
fn fforest_claim::measurand::family_cap fn(family: &fforest_claim::measurand::MeasurandFamily, support: &fforest_claim::claim::support::Support) -> fforest_core::units::evidence::EvidenceClass
fn fforest_claim::normal_two_sided_p fn(z_abs: fforest_core::units::ratio::Ratio) -> f64
fn fforest_claim::normalize_contrast fn(a: &fforest_claim::robust::AffineTotal, b: &fforest_claim::robust::AffineTotal) -> core::result::Result<fforest_claim::robust::NormalizedContrast, fforest_core::refusal::Refusal>
fn fforest_claim::parse_view_flag fn(flag: core::option::Option<&str>, card_alias: bool) -> core::result::Result<fforest_claim::read::View, fforest_core::refusal::Refusal>
fn fforest_claim::parse_world_id fn(raw: &str, id_rows: &[fforest_core::ids::IdRow], roster: &fforest_claim::guards::read::WorldRoster) -> core::result::Result<fforest_core::ids::context::WorldKind, fforest_core::refusal::Refusal>
fn fforest_claim::read::claim_absence_json fn(claim: &fforest_claim::claim::Claim, assessment: &fforest_claim::claim::assess::ClaimAssessment, verb_world: &fforest_core::ids::context::WorldKind, agent: &fforest_core::ids::AgentId, survey: core::option::Option<&fforest_claim::absence::SurveyLikelihood>, obs_model: core::option::Option<&fforest_claim::absence::ObservationModel>) -> core::result::Result<alloc::vec::Vec<u8>, fforest_core::refusal::Refusal>
fn fforest_claim::read::claim_refclass_list_json fn(registry: &fforest_claim::uu::RefClassRegistry) -> core::result::Result<alloc::vec::Vec<u8>, fforest_core::refusal::Refusal>
fn fforest_claim::read::claim_refclass_show_json fn(registry: &fforest_claim::uu::RefClassRegistry, id: &fforest_core::ids::RefClassId) -> core::result::Result<alloc::vec::Vec<u8>, fforest_core::refusal::Refusal>
fn fforest_claim::read::claim_show_json fn(claim: &fforest_claim::claim::Claim, assessment: &fforest_claim::claim::assess::ClaimAssessment, verb_world: &fforest_core::ids::context::WorldKind, as_of: core::option::Option<fforest_core::time::ForestTime>, view: fforest_claim::read::View, aoa: core::option::Option<&dyn fforest_claim::guards::read::AoaSource>) -> core::result::Result<alloc::vec::Vec<u8>, fforest_core::refusal::Refusal>
fn fforest_claim::read::claim_support_check_json fn(a: &fforest_claim::claim::Claim, b: &fforest_claim::claim::Claim, verb_world: &fforest_core::ids::context::WorldKind, op: fforest_claim::claim::support::SupportOp, to: core::option::Option<&fforest_claim::claim::support::Support>, atoms: &dyn fforest_claim::claim::support::SupportAtoms, amend: core::option::Option<&dyn fforest_claim::claim::support::AmendmentProof>) -> core::result::Result<alloc::vec::Vec<u8>, fforest_core::refusal::Refusal>
fn fforest_claim::read::claim_support_show_json fn(claim: &fforest_claim::claim::Claim, verb_world: &fforest_core::ids::context::WorldKind) -> core::result::Result<alloc::vec::Vec<u8>, fforest_core::refusal::Refusal>
fn fforest_claim::read::parse_view_flag fn(flag: core::option::Option<&str>, card_alias: bool) -> core::result::Result<fforest_claim::read::View, fforest_core::refusal::Refusal>
fn fforest_claim::refclass_list_json fn(reg: &fforest_claim::uu::RefClassRegistry) -> alloc::vec::Vec<u8>
fn fforest_claim::refclass_show_json fn(reg: &fforest_claim::uu::RefClassRegistry, id: &fforest_core::ids::RefClassId) -> core::result::Result<alloc::vec::Vec<u8>, fforest_core::refusal::Refusal>
fn fforest_claim::render_value fn(claim: &fforest_claim::claim::Claim, assessment: &fforest_claim::claim::assess::ClaimAssessment) -> fforest_claim::guards::read::Rendered
fn fforest_claim::require_number fn(claim: &fforest_claim::claim::Claim, assessment: &fforest_claim::claim::assess::ClaimAssessment, observing_effort: &str, coarser_aggregate: &str, separating_measurement: &str) -> core::result::Result<fforest_claim::claim::card::ClaimCard, fforest_core::refusal::Refusal>
fn fforest_claim::robust::AffineTerm::from_claim fn(claim: &fforest_claim::claim::Claim, realization: fforest_core::ids::Digest32, expression_id: fforest_core::ids::Digest32, coef: fforest_core::units::ratio::Ratio) -> Self
fn fforest_claim::robust::AffineTerm::identical_dependency fn(&self, other: &Self) -> bool
fn fforest_claim::robust::AffineTotal::new fn(constant: fforest_core::units::exact::ExactQty, terms: alloc::vec::Vec<fforest_claim::robust::AffineTerm>) -> Self
fn fforest_claim::robust::CheckedProof::digest fn(&self) -> core::result::Result<fforest_core::ids::Digest32, fforest_core::refusal::Refusal>
fn fforest_claim::robust::CheckedProof::from_p8_bytes fn(bytes: &[u8]) -> core::result::Result<Self, fforest_core::refusal::Refusal>
fn fforest_claim::robust::CheckedProof::p8_bytes fn(&self) -> core::result::Result<alloc::vec::Vec<u8>, fforest_core::refusal::Refusal>
fn fforest_claim::robust::DecisionRobustness::a const fn(&self) -> fforest_core::ids::ClaimRef
fn fforest_claim::robust::DecisionRobustness::b const fn(&self) -> fforest_core::ids::ClaimRef
fn fforest_claim::robust::DecisionRobustness::checked_proof const fn(&self) -> fforest_core::ids::Digest32
fn fforest_claim::robust::DecisionRobustness::contrast fn(&self) -> &fforest_claim::claim::interval::ClaimInterval
fn fforest_claim::robust::DecisionRobustness::decision const fn(&self) -> fforest_core::ids::Digest32
fn fforest_claim::robust::DecisionRobustness::digest fn(&self) -> core::result::Result<fforest_core::ids::Digest32, fforest_core::refusal::Refusal>
fn fforest_claim::robust::DecisionRobustness::expression const fn(&self) -> fforest_core::ids::Digest32
fn fforest_claim::robust::DecisionRobustness::from_p8_bytes fn(bytes: &[u8]) -> core::result::Result<Self, fforest_core::refusal::Refusal>
fn fforest_claim::robust::DecisionRobustness::joint_domain const fn(&self) -> fforest_core::ids::Digest32
fn fforest_claim::robust::DecisionRobustness::p8_bytes fn(&self) -> core::result::Result<alloc::vec::Vec<u8>, fforest_core::refusal::Refusal>
fn fforest_claim::robust::EndpointChoice::as_str const fn(self) -> &'static str
fn fforest_claim::robust::ExactBoxInterval::new fn(lo: fforest_core::units::exact::ExactQty, hi: fforest_core::units::exact::ExactQty) -> core::result::Result<Self, fforest_core::refusal::Refusal>
fn fforest_claim::robust::JointBoxDomain::digest fn(&self) -> core::result::Result<fforest_core::ids::Digest32, fforest_core::refusal::Refusal>
fn fforest_claim::robust::JointBoxDomain::from_claims fn(normalized: &fforest_claim::robust::NormalizedContrast, claims_by_id: &alloc::collections::btree::map::BTreeMap<fforest_core::ids::ClaimId, &fforest_claim::claim::Claim>) -> core::option::Option<Self>
fn fforest_claim::robust::JointBoxDomain::from_p8_bytes fn(bytes: &[u8]) -> core::result::Result<Self, fforest_core::refusal::Refusal>
fn fforest_claim::robust::JointBoxDomain::new fn(bounds: alloc::collections::btree::map::BTreeMap<fforest_core::ids::Digest32, fforest_claim::robust::ExactBoxInterval>) -> core::result::Result<Self, fforest_core::refusal::Refusal>
fn fforest_claim::robust::JointBoxDomain::p8_bytes fn(&self) -> core::result::Result<alloc::vec::Vec<u8>, fforest_core::refusal::Refusal>
fn fforest_claim::robust::NormalizedExpression::digest fn(&self) -> core::result::Result<fforest_core::ids::Digest32, fforest_core::refusal::Refusal>
fn fforest_claim::robust::NormalizedExpression::eval_point_exact fn(&self, point: &alloc::collections::btree::map::BTreeMap<fforest_core::ids::Digest32, fforest_core::units::exact::ExactQty>) -> core::result::Result<fforest_core::units::ratio::Ratio, fforest_core::refusal::Refusal>
fn fforest_claim::robust::NormalizedExpression::from_p8_bytes fn(bytes: &[u8]) -> core::result::Result<Self, fforest_core::refusal::Refusal>
fn fforest_claim::robust::NormalizedExpression::p8_bytes fn(&self) -> core::result::Result<alloc::vec::Vec<u8>, fforest_core::refusal::Refusal>
fn fforest_claim::robust::NormalizedExpression::validate fn(&self) -> core::result::Result<(), fforest_core::refusal::Refusal>
fn fforest_claim::robust::add_term_to_total fn(total: &fforest_claim::robust::AffineTotal, constant_delta: fforest_core::units::exact::ExactQty, term: fforest_claim::robust::AffineTerm) -> core::result::Result<fforest_claim::robust::AffineTotal, fforest_core::refusal::Refusal>
fn fforest_claim::robust::bound_contrast fn(req: &fforest_claim::robust::ContrastRequest, expr: &fforest_claim::robust::NormalizedExpression, domain: &fforest_claim::robust::JointBoxDomain, a_feasible: bool, b_feasible: bool) -> core::result::Result<fforest_claim::robust::RobustnessOutcome, fforest_core::refusal::Refusal>
fn fforest_claim::robust::bound_contrast_finite fn(req: &fforest_claim::robust::ContrastRequest, expr: &fforest_claim::robust::NormalizedExpression, members: &[fforest_claim::robust::FiniteMember]) -> core::result::Result<fforest_claim::robust::RobustnessOutcome, fforest_core::refusal::Refusal>
fn fforest_claim::robust::bound_contrast_over_boxes fn(req: &fforest_claim::robust::ContrastRequest, expr: &fforest_claim::robust::NormalizedExpression, cover: &[fforest_claim::robust::CoverBox]) -> core::result::Result<fforest_claim::robust::RobustnessOutcome, fforest_core::refusal::Refusal>
fn fforest_claim::robust::claim_finite_enclosure fn(claim: &fforest_claim::claim::Claim) -> core::option::Option<fforest_claim::robust::ExactBoxInterval>
fn fforest_claim::robust::compute_box_proof fn(expr: &fforest_claim::robust::NormalizedExpression, domain: &fforest_claim::robust::JointBoxDomain) -> core::result::Result<core::result::Result<fforest_claim::robust::CheckedProof, alloc::vec::Vec<fforest_core::ids::Digest32>>, fforest_core::refusal::Refusal>
fn fforest_claim::robust::derive_contrast_claim fn(normalized: &fforest_claim::robust::NormalizedContrast, outcome: &fforest_claim::robust::RobustnessOutcome, prov: &fforest_claim::robust::ContrastProvenanceInputs<'_>) -> core::result::Result<fforest_claim::derive::Derived, fforest_core::refusal::Refusal>
fn fforest_claim::robust::normalize_contrast fn(a: &fforest_claim::robust::AffineTotal, b: &fforest_claim::robust::AffineTotal) -> core::result::Result<fforest_claim::robust::NormalizedContrast, fforest_core::refusal::Refusal>
fn fforest_claim::robust::ratio_to_exact_qty_outward fn(r: fforest_core::units::ratio::Ratio, unit: fforest_core::units::MeasUnit, rule: fforest_core::money::RoundingRule, fallback_scale: u8) -> core::result::Result<fforest_core::units::exact::ExactQty, fforest_core::refusal::Refusal>
fn fforest_claim::robust::verify_robustness fn(cert: &fforest_claim::robust::DecisionRobustness, a_claim: &fforest_claim::claim::Claim, a_total: &fforest_claim::robust::AffineTotal, b_claim: &fforest_claim::claim::Claim, b_total: &fforest_claim::robust::AffineTotal, expression: &fforest_claim::robust::NormalizedExpression, domain: &fforest_claim::robust::JointBoxDomain, proof: &fforest_claim::robust::CheckedProof, threshold: fforest_core::units::ratio::Ratio) -> core::result::Result<fforest_claim::robust::VerifiedRobustness, fforest_core::refusal::Refusal>
fn fforest_claim::robust::verify_robustness_bytes fn(cert_bytes: &[u8], a_claim: &fforest_claim::claim::Claim, a_total: &fforest_claim::robust::AffineTotal, b_claim: &fforest_claim::claim::Claim, b_total: &fforest_claim::robust::AffineTotal, expression_bytes: &[u8], domain_bytes: &[u8], proof_bytes: &[u8], threshold: fforest_core::units::ratio::Ratio) -> core::result::Result<fforest_claim::robust::VerifiedRobustness, fforest_core::refusal::Refusal>
fn fforest_claim::summarize fn(data: &[(&fforest_claim::claim::Claim, &fforest_claim::claim::assess::ClaimAssessment)], world: &fforest_core::ids::context::WorldKind, inputs: &fforest_claim::envelope_summary::FoldInputs) -> fforest_claim::envelope_summary::EpistemicFold
fn fforest_claim::summarize_checked fn(data: &[(&fforest_claim::claim::Claim, &fforest_claim::claim::assess::ClaimAssessment)], world: &fforest_core::ids::context::WorldKind, inputs: &fforest_claim::envelope_summary::FoldInputs, required_scope: core::option::Option<fforest_claim::envelope_summary::CalCertScope>, uu_check: (&fforest_claim::uu::RefClassRegistry, &fforest_claim::uu::FloorTable, &fforest_claim::guards::uu::DecisionUse)) -> fforest_claim::envelope_summary::EpistemicFold
fn fforest_claim::summarize_for_scope fn(data: &[(&fforest_claim::claim::Claim, &fforest_claim::claim::assess::ClaimAssessment)], world: &fforest_core::ids::context::WorldKind, inputs: &fforest_claim::envelope_summary::FoldInputs, required_scope: fforest_claim::envelope_summary::CalCertScope) -> fforest_claim::envelope_summary::EpistemicFold
fn fforest_claim::units_calendar_show_json fn(cal: fforest_claim::units_json::CalendarShowRef<'_>) -> core::result::Result<alloc::vec::Vec<u8>, fforest_core::refusal::Refusal>
fn fforest_claim::units_cards_json fn(from: &fforest_core::units::measurand::MeasurandId, to: &fforest_core::units::measurand::MeasurandId, support_filter: core::option::Option<&fforest_claim::units_json::CardSupportFilter>, cards: &[fforest_core::units::cards::ConversionCard], constants: &[fforest_core::units::unit_registry::ConstantRow]) -> core::result::Result<alloc::vec::Vec<u8>, fforest_core::refusal::Refusal>
fn fforest_claim::units_json::units_calendar_show_json fn(cal: fforest_claim::units_json::CalendarShowRef<'_>) -> core::result::Result<alloc::vec::Vec<u8>, fforest_core::refusal::Refusal>
fn fforest_claim::units_json::units_cards_json fn(from: &fforest_core::units::measurand::MeasurandId, to: &fforest_core::units::measurand::MeasurandId, support_filter: core::option::Option<&fforest_claim::units_json::CardSupportFilter>, cards: &[fforest_core::units::cards::ConversionCard], constants: &[fforest_core::units::unit_registry::ConstantRow]) -> core::result::Result<alloc::vec::Vec<u8>, fforest_core::refusal::Refusal>
fn fforest_claim::units_json::units_money_rate_show_json fn(rate: &fforest_core::money::discount::RateClaim, resolved_basis: core::option::Option<&fforest_core::money::basis::MoneyBasis>) -> core::result::Result<alloc::vec::Vec<u8>, fforest_core::refusal::Refusal>
fn fforest_claim::units_json::units_money_show_json fn(claim: &fforest_claim::claim::Claim, unit: &fforest_core::money::amount::FaUnitRef, basis: &fforest_core::money::basis::MoneyBasis) -> core::result::Result<alloc::vec::Vec<u8>, fforest_core::refusal::Refusal>
fn fforest_claim::units_json::units_show_json fn(claim: &fforest_claim::claim::Claim) -> core::result::Result<alloc::vec::Vec<u8>, fforest_core::refusal::Refusal>
fn fforest_claim::units_json::units_time_show_json fn(claim: &fforest_claim::claim::Claim) -> core::result::Result<alloc::vec::Vec<u8>, fforest_core::refusal::Refusal>
fn fforest_claim::units_map_json fn(claim: &fforest_claim::claim::Claim, card_id: &fforest_core::ids::CardId, book: &dyn fforest_core::units::application::CardBook, dry_run: bool) -> core::result::Result<alloc::vec::Vec<u8>, fforest_core::refusal::Refusal>
fn fforest_claim::units_map_request_json fn(claim: &fforest_claim::claim::Claim, request: &fforest_claim::claim::map::MapRequest, book: &dyn fforest_core::units::application::CardBook, dry_run: bool) -> core::result::Result<alloc::vec::Vec<u8>, fforest_core::refusal::Refusal>
fn fforest_claim::units_money_rate_show_json fn(rate: &fforest_core::money::discount::RateClaim, resolved_basis: core::option::Option<&fforest_core::money::basis::MoneyBasis>) -> core::result::Result<alloc::vec::Vec<u8>, fforest_core::refusal::Refusal>
fn fforest_claim::units_money_show_json fn(claim: &fforest_claim::claim::Claim, unit: &fforest_core::money::amount::FaUnitRef, basis: &fforest_core::money::basis::MoneyBasis) -> core::result::Result<alloc::vec::Vec<u8>, fforest_core::refusal::Refusal>
fn fforest_claim::units_show_json fn(claim: &fforest_claim::claim::Claim) -> core::result::Result<alloc::vec::Vec<u8>, fforest_core::refusal::Refusal>
fn fforest_claim::units_time_show_json fn(claim: &fforest_claim::claim::Claim) -> core::result::Result<alloc::vec::Vec<u8>, fforest_core::refusal::Refusal>
fn fforest_claim::uu::FloorTable::h_min fn(&self, family_tag: &str) -> fforest_core::units::ratio::Ratio
fn fforest_claim::uu::FloorTable::load fn(bytes: &[u8]) -> core::result::Result<Self, fforest_claim::uu::RefClassLoadError>
fn fforest_claim::uu::FloorTable::rows fn(&self) -> alloc::vec::Vec<fforest_claim::uu::UuFloorRow>
fn fforest_claim::uu::RefClassLoadError::code fn(&self) -> fforest_core::refusal::RefusalCode
fn fforest_claim::uu::RefClassLoadError::exit fn(&self) -> fforest_core::refusal::ExitCode
fn fforest_claim::uu::RefClassRegistry::get fn(&self, id: &fforest_core::ids::RefClassId) -> core::option::Option<&fforest_claim::uu::RefClassRow>
fn fforest_claim::uu::RefClassRegistry::is_empty fn(&self) -> bool
fn fforest_claim::uu::RefClassRegistry::list fn(&self) -> &[fforest_claim::uu::RefClassRow]
fn fforest_claim::uu::RefClassRegistry::load fn(bytes: &[u8]) -> core::result::Result<Self, fforest_claim::uu::RefClassLoadError>
fn fforest_claim::uu::RefClassRow::validate fn(&self) -> core::result::Result<(), fforest_core::canonical::Error>
fn fforest_claim::uu::UuFloorRow::validate fn(&self) -> core::result::Result<(), fforest_core::canonical::Error>
fn fforest_claim::uu::catch_all_debit fn(h0: &fforest_core::units::ratio::Ratio, h_min: &fforest_core::units::ratio::Ratio) -> core::result::Result<fforest_core::units::ratio::Ratio, fforest_core::refusal::Refusal>
fn fforest_claim::uu::default_h_min fn() -> fforest_core::units::ratio::Ratio
fn fforest_claim::uu::format_exact_qty fn(q: &fforest_core::units::exact::ExactQty) -> alloc::string::String
fn fforest_claim::uu::measurand_family_tag const fn(family: &fforest_claim::measurand::MeasurandFamily) -> &'static str
fn fforest_claim::uu::parse_exact_qty fn(s: &str) -> core::result::Result<fforest_core::units::exact::ExactQty, fforest_core::canonical::Error>
fn fforest_claim::uu::refclass_list_json fn(reg: &fforest_claim::uu::RefClassRegistry) -> alloc::vec::Vec<u8>
fn fforest_claim::uu::refclass_show_json fn(reg: &fforest_claim::uu::RefClassRegistry, id: &fforest_core::ids::RefClassId) -> core::result::Result<alloc::vec::Vec<u8>, fforest_core::refusal::Refusal>
fn fforest_claim::verify_robustness fn(cert: &fforest_claim::robust::DecisionRobustness, a_claim: &fforest_claim::claim::Claim, a_total: &fforest_claim::robust::AffineTotal, b_claim: &fforest_claim::claim::Claim, b_total: &fforest_claim::robust::AffineTotal, expression: &fforest_claim::robust::NormalizedExpression, domain: &fforest_claim::robust::JointBoxDomain, proof: &fforest_claim::robust::CheckedProof, threshold: fforest_core::units::ratio::Ratio) -> core::result::Result<fforest_claim::robust::VerifiedRobustness, fforest_core::refusal::Refusal>
fn fforest_claim::verify_robustness_bytes fn(cert_bytes: &[u8], a_claim: &fforest_claim::claim::Claim, a_total: &fforest_claim::robust::AffineTotal, b_claim: &fforest_claim::claim::Claim, b_total: &fforest_claim::robust::AffineTotal, expression_bytes: &[u8], domain_bytes: &[u8], proof_bytes: &[u8], threshold: fforest_core::units::ratio::Ratio) -> core::result::Result<fforest_claim::robust::VerifiedRobustness, fforest_core::refusal::Refusal>
mod fforest_claim::absence mod absence
mod fforest_claim::absence::surveylik mod surveylik
mod fforest_claim::assess mod assess
mod fforest_claim::claim mod claim
mod fforest_claim::claim::assess mod assess
mod fforest_claim::claim::calibration mod calibration
mod fforest_claim::claim::card mod card
mod fforest_claim::claim::codec mod codec
mod fforest_claim::claim::color mod color
mod fforest_claim::claim::conservation mod conservation
mod fforest_claim::claim::evidence mod evidence
mod fforest_claim::claim::guard mod guard
mod fforest_claim::claim::interval mod interval
mod fforest_claim::claim::map mod map
mod fforest_claim::claim::provenance mod provenance
mod fforest_claim::claim::representation mod representation
mod fforest_claim::claim::state mod state
mod fforest_claim::claim::support mod support
mod fforest_claim::derive mod derive
mod fforest_claim::envelope_summary mod envelope_summary
mod fforest_claim::envelope_summary::noclaim mod noclaim
mod fforest_claim::guards mod guards
mod fforest_claim::guards::read mod read
mod fforest_claim::guards::uu mod uu
mod fforest_claim::map mod map
mod fforest_claim::measurand mod measurand
mod fforest_claim::measurand::causal mod causal
mod fforest_claim::read mod read
mod fforest_claim::robust mod robust
mod fforest_claim::units_json mod units_json
mod fforest_claim::uu mod uu
struct fforest_claim::AffineTerm struct { pub dep: fforest_core::ids::Digest32, pub claim_id: fforest_core::ids::ClaimId, pub realization: fforest_core::ids::Digest32, pub coef: fforest_core::units::ratio::Ratio, pub unit: fforest_core::units::MeasUnit, pub bases: fforest_core::units::BasisSet, pub world: fforest_core::ids::context::WorldKind, pub support: fforest_claim::claim::support::Support, pub timing: fforest_core::time::TimeInterval, pub expression_id: fforest_core::ids::Digest32 }
struct fforest_claim::AffineTotal struct { pub constant: fforest_core::units::exact::ExactQty, pub terms: alloc::vec::Vec<fforest_claim::robust::AffineTerm> }
struct fforest_claim::AncestorRoots struct { pub claims: alloc::collections::btree::set::BTreeSet<fforest_core::ids::ClaimId>, pub docs: alloc::collections::btree::set::BTreeSet<fforest_claim::guards::read::DocDigest>, pub sources: alloc::collections::btree::set::BTreeSet<fforest_core::ids::SourceId> }
struct fforest_claim::AssessAt struct { pub as_of: fforest_core::time::ForestTime, pub anchor: fforest_core::ids::Anchor, pub policy: fforest_core::ids::PolicyDigest }
struct fforest_claim::AssessEvidence struct<'a> { pub calibration: &'a [fforest_claim::claim::assess::CalibrationEvidence], pub acts: &'a [fforest_claim::claim::assess::VerifiedHumanAct], pub facts: &'a fforest_claim::claim::assess::StateFacts }
struct fforest_claim::AssessmentContext struct<'a> { pub at: fforest_claim::claim::state::AssessAt, pub facts: &'a fforest_claim::claim::assess::StateFacts, pub own_calibration: &'a [fforest_claim::claim::assess::CalibrationEvidence] }
struct fforest_claim::Authority struct { pub attestations: alloc::vec::Vec<fforest_core::ids::HumanActId>, pub attested: bool }
struct fforest_claim::CalCertScope struct(pub fforest_core::ids::Digest32);
struct fforest_claim::CalibrationEvidence struct { .. }
struct fforest_claim::CardSupportFilter struct { pub species_group: core::option::Option<fforest_core::ids::CodeId>, pub product: core::option::Option<fforest_core::units::cards::ProductClass>, pub region: core::option::Option<fforest_core::ids::RegionId>, pub season: core::option::Option<fforest_core::time::SeasonMask>, pub mill: core::option::Option<alloc::string::String> }
struct fforest_claim::CeilingId reexport fforest_core::refusal::CeilingId
struct fforest_claim::CheckedProof struct { pub argmax: alloc::collections::btree::map::BTreeMap<fforest_core::ids::Digest32, fforest_claim::robust::EndpointChoice>, pub argmin: alloc::collections::btree::map::BTreeMap<fforest_core::ids::Digest32, fforest_claim::robust::EndpointChoice>, pub lower: fforest_core::units::ratio::Ratio, pub upper: fforest_core::units::ratio::Ratio }
struct fforest_claim::Claim struct { pub id: fforest_core::ids::ClaimId, pub world: fforest_core::ids::context::WorldKind, pub subject: fforest_core::ids::SubjectRef, pub measurand: fforest_core::units::measurand::MeasurandId, pub family: fforest_claim::measurand::MeasurandFamily, pub qty: fforest_core::units::qty::QtySpec, pub support: fforest_claim::claim::support::Support, pub additivity: fforest_claim::claim::support::Additivity, pub repr: fforest_claim::claim::representation::Representation, pub epistemic: fforest_claim::claim::EpistemicStatus, pub absence: core::option::Option<fforest_claim::claim::state::AbsenceClass>, pub uu: core::option::Option<fforest_claim::uu::UuTerm>, pub validity: fforest_core::units::validity::ValidityBox, pub provenance: fforest_claim::claim::provenance::ProvenanceNode, pub confidentiality: fforest_core::authz::Label, pub origin: fforest_core::ids::Principal, pub forecast: core::option::Option<fforest_core::ids::ForecastRef>, pub time: fforest_core::time::temporal::TemporalStamp, pub determinism: fforest_core::kernelctl::DeterminismClass, pub supersedes: core::option::Option<fforest_core::ids::ClaimId>, .. }
struct fforest_claim::ClaimAssessment struct { .. }
struct fforest_claim::ClaimCard struct { .. }
struct fforest_claim::ClaimDraft struct { pub world: fforest_core::ids::context::WorldKind, pub subject: fforest_core::ids::SubjectRef, pub measurand: fforest_core::units::measurand::MeasurandId, pub family: fforest_claim::measurand::MeasurandFamily, pub qty: fforest_core::units::qty::QtySpec, pub support: fforest_claim::claim::support::Support, pub additivity: fforest_claim::claim::support::Additivity, pub repr: fforest_claim::claim::representation::Representation, pub epistemic: fforest_claim::claim::EpistemicStatus, pub absence: core::option::Option<fforest_claim::claim::state::AbsenceClass>, pub uu: core::option::Option<fforest_claim::uu::UuTerm>, pub validity: fforest_core::units::validity::ValidityBox, pub provenance: fforest_claim::claim::provenance::ProvenanceNode, pub provenance_spill: core::option::Option<alloc::vec::Vec<u8>>, pub confidentiality: fforest_core::authz::Label, pub origin: fforest_core::ids::Principal, pub forecast: core::option::Option<fforest_core::ids::ForecastRef>, pub time: fforest_core::time::temporal::TemporalStamp, pub determinism: fforest_core::kernelctl::DeterminismClass, pub supersedes: core::option::Option<fforest_core::ids::ClaimId> }
struct fforest_claim::ContrastProvenanceInputs struct<'a> { pub a_claim: &'a fforest_claim::claim::Claim, pub a_assessment: &'a fforest_claim::claim::assess::ClaimAssessment, pub b_claim: &'a fforest_claim::claim::Claim, pub b_assessment: &'a fforest_claim::claim::assess::ClaimAssessment, pub dep_roots: &'a [(&'a fforest_claim::claim::Claim, &'a fforest_claim::claim::assess::ClaimAssessment)], pub selection_inputs: &'a [(&'a fforest_claim::claim::Claim, &'a fforest_claim::claim::assess::ClaimAssessment)], pub verb: fforest_claim::derive::VerbScope, pub at: fforest_claim::claim::state::AssessAt, pub base_facts: fforest_claim::claim::assess::StateFacts, pub transform_id: fforest_core::ids::Digest32 }
struct fforest_claim::ContrastRequest struct { pub decision: fforest_core::ids::Digest32, pub a: fforest_core::ids::ClaimRef, pub b: fforest_core::ids::ClaimRef, pub threshold: fforest_core::units::ratio::Ratio, pub interval_metadata: fforest_claim::claim::interval::IntervalMetadata }
struct fforest_claim::CoverBox struct { pub domain: fforest_claim::robust::JointBoxDomain, pub a_feasible: bool, pub b_feasible: bool }
struct fforest_claim::DecisionRobustness struct { .. }
struct fforest_claim::DeriveInput struct<'a> { pub claim: &'a fforest_claim::claim::Claim, pub assessment: &'a fforest_claim::claim::assess::ClaimAssessment, pub edge: fforest_claim::claim::evidence::EdgeKind, pub ensemble_indices: core::option::Option<&'a [u64]> }
struct fforest_claim::DeriveSpec struct { pub subject: fforest_core::ids::SubjectRef, pub measurand: fforest_core::units::measurand::MeasurandId, pub family: fforest_claim::measurand::MeasurandFamily, pub qty: fforest_core::units::qty::QtySpec, pub support: fforest_claim::claim::support::Support, pub additivity: fforest_claim::claim::support::Additivity, pub repr: fforest_claim::claim::representation::Representation, pub epistemic: fforest_claim::claim::EpistemicStatus, pub absence: core::option::Option<fforest_claim::claim::state::AbsenceClass>, pub uu: core::option::Option<fforest_claim::uu::UuTerm>, pub validity: fforest_core::units::validity::ValidityBox, pub origin: fforest_core::ids::Principal, pub forecast: core::option::Option<fforest_core::ids::ForecastRef>, pub time: fforest_core::time::temporal::TemporalStamp, pub determinism: fforest_core::kernelctl::DeterminismClass, pub supersedes: core::option::Option<fforest_core::ids::ClaimId>, pub docs: alloc::vec::Vec<fforest_core::snapshot::DocRef> }
struct fforest_claim::Derived struct { pub claim: fforest_claim::claim::Claim, pub assessment: fforest_claim::claim::assess::ClaimAssessment, pub provenance_spill: core::option::Option<alloc::vec::Vec<u8>> }
struct fforest_claim::EpistemicFold struct { pub decision_grade: bool, pub active_claim_ceiling: fforest_core::refusal::CeilingId, pub non_decision_reasons: alloc::vec::Vec<fforest_claim::envelope_summary::NonDecisionReason>, pub weakest_class: fforest_core::units::evidence::EvidenceClass, pub weakest_color: core::option::Option<fforest_core::units::color::Color>, pub states: alloc::vec::Vec<fforest_claim::claim::state::KnowledgeState>, pub uu: alloc::vec::Vec<fforest_claim::envelope_summary::UuKind>, pub calibration: alloc::vec::Vec<fforest_claim::envelope_summary::CalibKind>, pub families: alloc::vec::Vec<fforest_core::units::evidence::FamilyKind>, pub absence: alloc::vec::Vec<fforest_claim::claim::state::AbsenceClass> }
struct fforest_claim::ExactBoxInterval struct { pub lo: fforest_core::units::exact::ExactQty, pub hi: fforest_core::units::exact::ExactQty }
struct fforest_claim::ExpressionTerm struct { pub coef: fforest_core::units::ratio::Ratio, pub dep: fforest_core::ids::Digest32 }
struct fforest_claim::FiniteMember struct { pub values: alloc::collections::btree::map::BTreeMap<fforest_core::ids::Digest32, fforest_core::units::exact::ExactQty>, pub a_feasible: bool, pub b_feasible: bool }
struct fforest_claim::FloorTable struct { .. }
struct fforest_claim::FoldInputs struct { pub active_ceiling: fforest_core::refusal::CeilingId, pub ceiling_allows: core::option::Option<bool>, pub within_tolerance: core::option::Option<fforest_claim::envelope_summary::CalCertScope>, pub sealer: core::option::Option<fforest_claim::envelope_summary::SealerState> }
struct fforest_claim::JointBoxDomain struct { pub bounds: alloc::collections::btree::map::BTreeMap<fforest_core::ids::Digest32, fforest_claim::robust::ExactBoxInterval> }
struct fforest_claim::MapOutcome struct { pub derived: fforest_claim::derive::Derived, pub exact_rational_bounds: core::option::Option<(fforest_core::units::ratio::Ratio, fforest_core::units::ratio::Ratio)> }
struct fforest_claim::NoClaimAllowlist struct { pub phrases: alloc::vec::Vec<fforest_claim::envelope_summary::noclaim::NoClaimPhrase>, pub templates: alloc::vec::Vec<fforest_claim::envelope_summary::noclaim::NoClaimTemplate> }
struct fforest_claim::NoClaimFlags struct;
struct fforest_claim::NoClaimPhrase struct { pub phrase: alloc::string::String, pub technical_object: alloc::string::String, pub rationale: alloc::string::String }
struct fforest_claim::NoClaimTemplate struct { pub verb: fforest_core::ids::VerbId, pub template: alloc::string::String, pub digest: fforest_core::ids::Digest32 }
struct fforest_claim::NormalizedContrast struct { pub expression: fforest_claim::robust::NormalizedExpression, pub retained_roots: alloc::vec::Vec<fforest_core::ids::ClaimId>, pub cancelled_roots: alloc::vec::Vec<fforest_core::ids::ClaimId>, pub dep_to_claim: alloc::collections::btree::map::BTreeMap<fforest_core::ids::Digest32, fforest_core::ids::ClaimId>, pub term_meta: alloc::collections::btree::map::BTreeMap<fforest_core::ids::Digest32, fforest_claim::robust::AffineTerm> }
struct fforest_claim::NormalizedExpression struct { pub constant: fforest_core::units::exact::ExactQty, pub terms: alloc::vec::Vec<fforest_claim::robust::ExpressionTerm> }
struct fforest_claim::QuarantinedFlagViolation struct { pub refusal: fforest_core::refusal::Refusal, pub quarantined: bool }
struct fforest_claim::RefClassRegistry struct { .. }
struct fforest_claim::RefClassRow struct { pub id: fforest_core::ids::RefClassId, pub vintage: alloc::string::String, pub owner: alloc::string::String, pub measurand: fforest_core::ids::Digest32, pub population: fforest_core::ids::Digest32, pub source: fforest_core::ids::Digest32, pub n: u64, pub error_q: [fforest_core::units::exact::ExactQty; 3], pub eps: fforest_core::units::ratio::Ratio }
struct fforest_claim::StateFacts struct { pub rows: fforest_core::data_contract::RowState, pub applicable: bool, pub expires: core::option::Option<fforest_core::time::ForestTime>, pub landbase: core::option::Option<fforest_core::ids::LandbaseId>, pub source_revised: bool, pub conflicted: bool, pub straddles: bool }
struct fforest_claim::SystemText struct<'a> { pub segments: alloc::vec::Vec<fforest_claim::envelope_summary::noclaim::TextSegment<'a>> }
struct fforest_claim::Transform struct { pub digest: fforest_core::ids::Digest32, pub kind: fforest_claim::derive::TransformKind, pub estimator: core::option::Option<fforest_core::ids::EstimatorId>, pub fallback: core::option::Option<fforest_claim::derive::IdentificationFallback>, pub certified_enclosure: core::option::Option<fforest_core::units::Interval<fforest_core::units::exact::ExactQty>> }
struct fforest_claim::TransformCap struct { .. }
struct fforest_claim::UuFloorRow struct { pub family: alloc::string::String, pub h_min: fforest_core::units::ratio::Ratio }
struct fforest_claim::VerbScope struct { pub world: fforest_core::ids::context::WorldKind, pub tenant: core::option::Option<fforest_core::ids::TenantId>, pub scope: fforest_core::ids::Digest32 }
struct fforest_claim::VerifiedHumanAct struct { .. }
struct fforest_claim::VerifiedRobustness struct { pub preferred: fforest_claim::robust::Preferred, pub exact_cancellation: bool, pub lower: fforest_core::units::ratio::Ratio, pub upper: fforest_core::units::ratio::Ratio, pub certificate_digest: fforest_core::ids::Digest32 }
struct fforest_claim::WorldRoster struct { pub sim: alloc::vec::Vec<(fforest_core::ids::WorldId, fforest_core::ids::context::TruthCommitment)>, pub replay: alloc::vec::Vec<fforest_core::ids::context::AnchorRef> }
struct fforest_claim::absence::ClearanceFacts struct { pub observed: fforest_core::time::TimeInterval, pub clearance_expires: fforest_core::time::ForestTime, pub extent_and_season_match: bool, pub observation: fforest_claim::absence::SurveyObservation, pub coverage: fforest_claim::absence::Coverage }
struct fforest_claim::absence::ClearanceOk struct { .. }
struct fforest_claim::absence::ClearancePolicy struct { pub q_min: fforest_core::units::ratio::Ratio, pub min_coverage: fforest_core::units::ratio::Ratio, pub decay: fforest_core::units::evidence::DecayLaw }
struct fforest_claim::absence::Coverage struct { .. }
struct fforest_claim::absence::EffortFacts struct { pub in_extent: bool, pub in_season: bool, pub effort_recorded: bool, pub q_detect: core::option::Option<fforest_core::units::ratio::Ratio>, pub observation: fforest_claim::absence::SurveyObservation }
struct fforest_claim::absence::JointLawRow struct { pub group: fforest_core::ids::Digest32, pub law: fforest_claim::absence::JointLaw }
struct fforest_claim::absence::ObservationModel struct { pub q: fforest_core::units::ratio::Ratio, pub f: fforest_core::units::ratio::Ratio, pub correlated_group: core::option::Option<fforest_core::ids::Digest32> }
struct fforest_claim::absence::OccupancyTransition struct { pub colonization: fforest_core::units::Interval<fforest_core::units::ratio::Ratio>, pub extinction: fforest_core::units::Interval<fforest_core::units::ratio::Ratio> }
struct fforest_claim::absence::SurveyLikelihood struct { .. }
struct fforest_claim::assess::AssessAt struct { pub as_of: fforest_core::time::ForestTime, pub anchor: fforest_core::ids::Anchor, pub policy: fforest_core::ids::PolicyDigest }
struct fforest_claim::assess::AssessEvidence struct<'a> { pub calibration: &'a [fforest_claim::claim::assess::CalibrationEvidence], pub acts: &'a [fforest_claim::claim::assess::VerifiedHumanAct], pub facts: &'a fforest_claim::claim::assess::StateFacts }
struct fforest_claim::assess::Authority struct { pub attestations: alloc::vec::Vec<fforest_core::ids::HumanActId>, pub attested: bool }
struct fforest_claim::assess::CalibrationEvidence struct { .. }
struct fforest_claim::assess::ClaimAssessment struct { .. }
struct fforest_claim::assess::StateFacts struct { pub rows: fforest_core::data_contract::RowState, pub applicable: bool, pub expires: core::option::Option<fforest_core::time::ForestTime>, pub landbase: core::option::Option<fforest_core::ids::LandbaseId>, pub source_revised: bool, pub conflicted: bool, pub straddles: bool }
struct fforest_claim::assess::VerifiedHumanAct struct { .. }
struct fforest_claim::claim::AssessAt struct { pub as_of: fforest_core::time::ForestTime, pub anchor: fforest_core::ids::Anchor, pub policy: fforest_core::ids::PolicyDigest }
struct fforest_claim::claim::AssessEvidence struct<'a> { pub calibration: &'a [fforest_claim::claim::assess::CalibrationEvidence], pub acts: &'a [fforest_claim::claim::assess::VerifiedHumanAct], pub facts: &'a fforest_claim::claim::assess::StateFacts }
struct fforest_claim::claim::Authority struct { pub attestations: alloc::vec::Vec<fforest_core::ids::HumanActId>, pub attested: bool }
struct fforest_claim::claim::CalibrationEvidence struct { .. }
struct fforest_claim::claim::Claim struct { pub id: fforest_core::ids::ClaimId, pub world: fforest_core::ids::context::WorldKind, pub subject: fforest_core::ids::SubjectRef, pub measurand: fforest_core::units::measurand::MeasurandId, pub family: fforest_claim::measurand::MeasurandFamily, pub qty: fforest_core::units::qty::QtySpec, pub support: fforest_claim::claim::support::Support, pub additivity: fforest_claim::claim::support::Additivity, pub repr: fforest_claim::claim::representation::Representation, pub epistemic: fforest_claim::claim::EpistemicStatus, pub absence: core::option::Option<fforest_claim::claim::state::AbsenceClass>, pub uu: core::option::Option<fforest_claim::uu::UuTerm>, pub validity: fforest_core::units::validity::ValidityBox, pub provenance: fforest_claim::claim::provenance::ProvenanceNode, pub confidentiality: fforest_core::authz::Label, pub origin: fforest_core::ids::Principal, pub forecast: core::option::Option<fforest_core::ids::ForecastRef>, pub time: fforest_core::time::temporal::TemporalStamp, pub determinism: fforest_core::kernelctl::DeterminismClass, pub supersedes: core::option::Option<fforest_core::ids::ClaimId>, .. }
struct fforest_claim::claim::ClaimAssessment struct { .. }
struct fforest_claim::claim::ClaimCard struct { .. }
struct fforest_claim::claim::ClaimDraft struct { pub world: fforest_core::ids::context::WorldKind, pub subject: fforest_core::ids::SubjectRef, pub measurand: fforest_core::units::measurand::MeasurandId, pub family: fforest_claim::measurand::MeasurandFamily, pub qty: fforest_core::units::qty::QtySpec, pub support: fforest_claim::claim::support::Support, pub additivity: fforest_claim::claim::support::Additivity, pub repr: fforest_claim::claim::representation::Representation, pub epistemic: fforest_claim::claim::EpistemicStatus, pub absence: core::option::Option<fforest_claim::claim::state::AbsenceClass>, pub uu: core::option::Option<fforest_claim::uu::UuTerm>, pub validity: fforest_core::units::validity::ValidityBox, pub provenance: fforest_claim::claim::provenance::ProvenanceNode, pub provenance_spill: core::option::Option<alloc::vec::Vec<u8>>, pub confidentiality: fforest_core::authz::Label, pub origin: fforest_core::ids::Principal, pub forecast: core::option::Option<fforest_core::ids::ForecastRef>, pub time: fforest_core::time::temporal::TemporalStamp, pub determinism: fforest_core::kernelctl::DeterminismClass, pub supersedes: core::option::Option<fforest_core::ids::ClaimId> }
struct fforest_claim::claim::ClaimInterval struct { .. }
struct fforest_claim::claim::CodeClass struct { .. }
struct fforest_claim::claim::CodeClassTable struct { .. }
struct fforest_claim::claim::MapOutcome struct { pub derived: fforest_claim::derive::Derived, pub exact_rational_bounds: core::option::Option<(fforest_core::units::ratio::Ratio, fforest_core::units::ratio::Ratio)> }
struct fforest_claim::claim::PreparedProvenance struct { .. }
struct fforest_claim::claim::ProvenanceEdge struct { pub input: fforest_core::ids::ClaimId, pub kind: fforest_claim::claim::evidence::EdgeKind }
struct fforest_claim::claim::ProvenanceNode struct { .. }
struct fforest_claim::claim::ResolvedProvenance struct<'a> { .. }
struct fforest_claim::claim::StateFacts struct { pub rows: fforest_core::data_contract::RowState, pub applicable: bool, pub expires: core::option::Option<fforest_core::time::ForestTime>, pub landbase: core::option::Option<fforest_core::ids::LandbaseId>, pub source_revised: bool, pub conflicted: bool, pub straddles: bool }
struct fforest_claim::claim::Support struct { pub landbase: core::option::Option<fforest_core::ids::LandbaseId>, pub space: fforest_claim::claim::support::SpatialSupport, pub time: fforest_claim::claim::support::TemporalSupport, pub cluster: core::option::Option<fforest_core::ids::ClusterId> }
struct fforest_claim::claim::TransformCap struct { .. }
struct fforest_claim::claim::VerifiedHumanAct struct { .. }
struct fforest_claim::claim::assess::AssessAt struct { pub as_of: fforest_core::time::ForestTime, pub anchor: fforest_core::ids::Anchor, pub policy: fforest_core::ids::PolicyDigest }
struct fforest_claim::claim::assess::AssessEvidence struct<'a> { pub calibration: &'a [fforest_claim::claim::assess::CalibrationEvidence], pub acts: &'a [fforest_claim::claim::assess::VerifiedHumanAct], pub facts: &'a fforest_claim::claim::assess::StateFacts }
struct fforest_claim::claim::assess::Authority struct { pub attestations: alloc::vec::Vec<fforest_core::ids::HumanActId>, pub attested: bool }
struct fforest_claim::claim::assess::CalibrationEvidence struct { .. }
struct fforest_claim::claim::assess::ClaimAssessment struct { .. }
struct fforest_claim::claim::assess::StateFacts struct { pub rows: fforest_core::data_contract::RowState, pub applicable: bool, pub expires: core::option::Option<fforest_core::time::ForestTime>, pub landbase: core::option::Option<fforest_core::ids::LandbaseId>, pub source_revised: bool, pub conflicted: bool, pub straddles: bool }
struct fforest_claim::claim::assess::VerifiedHumanAct struct { .. }
struct fforest_claim::claim::card::ClaimCard struct { .. }
struct fforest_claim::claim::codec::DescriptiveInterval struct { .. }
struct fforest_claim::claim::codec::LegacyClaimV1 struct { .. }
struct fforest_claim::claim::color::ColorComposition struct { .. }
struct fforest_claim::claim::color::TransformColor struct { pub estimator: core::option::Option<fforest_core::ids::EstimatorId>, pub certified_enclosure: core::option::Option<fforest_core::units::Interval<fforest_core::units::exact::ExactQty>> }
struct fforest_claim::claim::conservation::ConservationBalance struct { .. }
struct fforest_claim::claim::interval::ClaimInterval struct { .. }
struct fforest_claim::claim::interval::IntervalMetadata struct { pub target: fforest_core::ids::Digest32, pub population: fforest_core::ids::Digest32, pub horizon: fforest_core::time::TimeInterval, pub conditioning: fforest_core::ids::Digest32, pub method: fforest_core::ids::Digest32, pub scope: fforest_claim::claim::interval::IntervalScope }
struct fforest_claim::claim::map::MapOutcome struct { pub derived: fforest_claim::derive::Derived, pub exact_rational_bounds: core::option::Option<(fforest_core::units::ratio::Ratio, fforest_core::units::ratio::Ratio)> }
struct fforest_claim::claim::provenance::PreparedProvenance struct { .. }
struct fforest_claim::claim::provenance::ProvenanceEdge struct { pub input: fforest_core::ids::ClaimId, pub kind: fforest_claim::claim::evidence::EdgeKind }
struct fforest_claim::claim::provenance::ProvenanceNode struct { .. }
struct fforest_claim::claim::provenance::ResolvedProvenance struct<'a> { .. }
struct fforest_claim::claim::representation::CodeClass struct { .. }
struct fforest_claim::claim::representation::CodeClassTable struct { .. }
struct fforest_claim::claim::state::AssessAt struct { pub as_of: fforest_core::time::ForestTime, pub anchor: fforest_core::ids::Anchor, pub policy: fforest_core::ids::PolicyDigest }
struct fforest_claim::claim::state::AssessmentContextMismatch struct;
struct fforest_claim::claim::state::StateAssessment struct { .. }
struct fforest_claim::claim::state::StateFacts struct { pub rows: fforest_claim::claim::state::SourceState, pub mnpi: bool, pub applicable: bool, pub sub_support: bool, pub expires: core::option::Option<fforest_core::time::ForestTime>, pub landbase_current: bool, pub source_revised: bool, pub conflicted: bool, pub straddles: bool, pub absence: core::option::Option<fforest_claim::claim::state::AbsenceClass>, pub value: fforest_claim::claim::state::ValueState }
struct fforest_claim::claim::support::AtomKey struct { pub cell: fforest_core::ids::CellId, pub index: u16 }
struct fforest_claim::claim::support::CheckedCoverage struct { .. }
struct fforest_claim::claim::support::DisaggregationRule struct { pub id: fforest_core::units::RuleEditionId, pub measurand: fforest_core::units::measurand::MeasurandId, pub conserves: fforest_claim::claim::support::ExtBy, pub evidence: fforest_core::units::evidence::EvidenceClass, pub source: fforest_core::snapshot::DocRef }
struct fforest_claim::claim::support::FuzzedPoint struct { .. }
struct fforest_claim::claim::support::GridSpec struct { pub id: fforest_core::ids::GridId, pub side_m: u32 }
struct fforest_claim::claim::support::LawfulPath struct { pub steps: alloc::vec::Vec<alloc::string::String>, pub target: core::option::Option<fforest_claim::claim::support::Support> }
struct fforest_claim::claim::support::LawfulSupport struct { .. }
struct fforest_claim::claim::support::Operand struct<'a> { pub support: &'a fforest_claim::claim::support::Support, pub additivity: &'a fforest_claim::claim::support::Additivity, pub measurand: &'a fforest_core::units::measurand::MeasurandId, pub unit: fforest_core::units::MeasUnit, pub bases: &'a fforest_core::units::BasisSet, pub evidence: &'a fforest_core::units::evidence::EvidenceClass }
struct fforest_claim::claim::support::Support struct { pub landbase: core::option::Option<fforest_core::ids::LandbaseId>, pub space: fforest_claim::claim::support::SpatialSupport, pub time: fforest_claim::claim::support::TemporalSupport, pub cluster: core::option::Option<fforest_core::ids::ClusterId> }
struct fforest_claim::derive::AssessmentContext struct<'a> { pub at: fforest_claim::claim::state::AssessAt, pub facts: &'a fforest_claim::claim::assess::StateFacts, pub own_calibration: &'a [fforest_claim::claim::assess::CalibrationEvidence] }
struct fforest_claim::derive::DeriveInput struct<'a> { pub claim: &'a fforest_claim::claim::Claim, pub assessment: &'a fforest_claim::claim::assess::ClaimAssessment, pub edge: fforest_claim::claim::evidence::EdgeKind, pub ensemble_indices: core::option::Option<&'a [u64]> }
struct fforest_claim::derive::DeriveSpec struct { pub subject: fforest_core::ids::SubjectRef, pub measurand: fforest_core::units::measurand::MeasurandId, pub family: fforest_claim::measurand::MeasurandFamily, pub qty: fforest_core::units::qty::QtySpec, pub support: fforest_claim::claim::support::Support, pub additivity: fforest_claim::claim::support::Additivity, pub repr: fforest_claim::claim::representation::Representation, pub epistemic: fforest_claim::claim::EpistemicStatus, pub absence: core::option::Option<fforest_claim::claim::state::AbsenceClass>, pub uu: core::option::Option<fforest_claim::uu::UuTerm>, pub validity: fforest_core::units::validity::ValidityBox, pub origin: fforest_core::ids::Principal, pub forecast: core::option::Option<fforest_core::ids::ForecastRef>, pub time: fforest_core::time::temporal::TemporalStamp, pub determinism: fforest_core::kernelctl::DeterminismClass, pub supersedes: core::option::Option<fforest_core::ids::ClaimId>, pub docs: alloc::vec::Vec<fforest_core::snapshot::DocRef> }
struct fforest_claim::derive::Derived struct { pub claim: fforest_claim::claim::Claim, pub assessment: fforest_claim::claim::assess::ClaimAssessment, pub provenance_spill: core::option::Option<alloc::vec::Vec<u8>> }
struct fforest_claim::derive::Transform struct { pub digest: fforest_core::ids::Digest32, pub kind: fforest_claim::derive::TransformKind, pub estimator: core::option::Option<fforest_core::ids::EstimatorId>, pub fallback: core::option::Option<fforest_claim::derive::IdentificationFallback>, pub certified_enclosure: core::option::Option<fforest_core::units::Interval<fforest_core::units::exact::ExactQty>> }
struct fforest_claim::derive::VerbScope struct { pub world: fforest_core::ids::context::WorldKind, pub tenant: core::option::Option<fforest_core::ids::TenantId>, pub scope: fforest_core::ids::Digest32 }
struct fforest_claim::envelope_summary::CalCertScope struct(pub fforest_core::ids::Digest32);
struct fforest_claim::envelope_summary::CeilingId reexport fforest_core::refusal::CeilingId
struct fforest_claim::envelope_summary::EpistemicFold struct { pub decision_grade: bool, pub active_claim_ceiling: fforest_core::refusal::CeilingId, pub non_decision_reasons: alloc::vec::Vec<fforest_claim::envelope_summary::NonDecisionReason>, pub weakest_class: fforest_core::units::evidence::EvidenceClass, pub weakest_color: core::option::Option<fforest_core::units::color::Color>, pub states: alloc::vec::Vec<fforest_claim::claim::state::KnowledgeState>, pub uu: alloc::vec::Vec<fforest_claim::envelope_summary::UuKind>, pub calibration: alloc::vec::Vec<fforest_claim::envelope_summary::CalibKind>, pub families: alloc::vec::Vec<fforest_core::units::evidence::FamilyKind>, pub absence: alloc::vec::Vec<fforest_claim::claim::state::AbsenceClass> }
struct fforest_claim::envelope_summary::FoldInputs struct { pub active_ceiling: fforest_core::refusal::CeilingId, pub ceiling_allows: core::option::Option<bool>, pub within_tolerance: core::option::Option<fforest_claim::envelope_summary::CalCertScope>, pub sealer: core::option::Option<fforest_claim::envelope_summary::SealerState> }
struct fforest_claim::envelope_summary::NoClaimAllowlist struct { pub phrases: alloc::vec::Vec<fforest_claim::envelope_summary::noclaim::NoClaimPhrase>, pub templates: alloc::vec::Vec<fforest_claim::envelope_summary::noclaim::NoClaimTemplate> }
struct fforest_claim::envelope_summary::NoClaimFlags struct;
struct fforest_claim::envelope_summary::NoClaimPhrase struct { pub phrase: alloc::string::String, pub technical_object: alloc::string::String, pub rationale: alloc::string::String }
struct fforest_claim::envelope_summary::NoClaimTemplate struct { pub verb: fforest_core::ids::VerbId, pub template: alloc::string::String, pub digest: fforest_core::ids::Digest32 }
struct fforest_claim::envelope_summary::QuarantinedFlagViolation struct { pub refusal: fforest_core::refusal::Refusal, pub quarantined: bool }
struct fforest_claim::envelope_summary::SystemText struct<'a> { pub segments: alloc::vec::Vec<fforest_claim::envelope_summary::noclaim::TextSegment<'a>> }
struct fforest_claim::envelope_summary::noclaim::NoClaimAllowlist struct { pub phrases: alloc::vec::Vec<fforest_claim::envelope_summary::noclaim::NoClaimPhrase>, pub templates: alloc::vec::Vec<fforest_claim::envelope_summary::noclaim::NoClaimTemplate> }
struct fforest_claim::envelope_summary::noclaim::NoClaimPhrase struct { pub phrase: alloc::string::String, pub technical_object: alloc::string::String, pub rationale: alloc::string::String }
struct fforest_claim::envelope_summary::noclaim::NoClaimTemplate struct { pub verb: fforest_core::ids::VerbId, pub template: alloc::string::String, pub digest: fforest_core::ids::Digest32 }
struct fforest_claim::envelope_summary::noclaim::SystemText struct<'a> { pub segments: alloc::vec::Vec<fforest_claim::envelope_summary::noclaim::TextSegment<'a>> }
struct fforest_claim::guards::AncestorRoots struct { pub claims: alloc::collections::btree::set::BTreeSet<fforest_core::ids::ClaimId>, pub docs: alloc::collections::btree::set::BTreeSet<fforest_claim::guards::read::DocDigest>, pub sources: alloc::collections::btree::set::BTreeSet<fforest_core::ids::SourceId> }
struct fforest_claim::guards::WorldRoster struct { pub sim: alloc::vec::Vec<(fforest_core::ids::WorldId, fforest_core::ids::context::TruthCommitment)>, pub replay: alloc::vec::Vec<fforest_core::ids::context::AnchorRef> }
struct fforest_claim::guards::read::AncestorRoots struct { pub claims: alloc::collections::btree::set::BTreeSet<fforest_core::ids::ClaimId>, pub docs: alloc::collections::btree::set::BTreeSet<fforest_claim::guards::read::DocDigest>, pub sources: alloc::collections::btree::set::BTreeSet<fforest_core::ids::SourceId> }
struct fforest_claim::guards::read::WorldRoster struct { pub sim: alloc::vec::Vec<(fforest_core::ids::WorldId, fforest_core::ids::context::TruthCommitment)>, pub replay: alloc::vec::Vec<fforest_core::ids::context::AnchorRef> }
struct fforest_claim::map::MapOutcome struct { pub derived: fforest_claim::derive::Derived, pub exact_rational_bounds: core::option::Option<(fforest_core::units::ratio::Ratio, fforest_core::units::ratio::Ratio)> }
struct fforest_claim::measurand::ContractInput struct<'a> { pub class: &'a fforest_core::units::evidence::EvidenceClass, pub calibration: &'a [fforest_claim::claim::calibration::CalibrationFlag] }
struct fforest_claim::measurand::causal::CausalAdmission struct { .. }
struct fforest_claim::measurand::causal::CausalDraft struct { pub treatment: fforest_core::ids::Digest32, pub comparator: fforest_core::ids::Digest32, pub outcome: fforest_core::units::measurand::MeasurandId, pub population: fforest_core::ids::Digest32, pub horizon: fforest_core::time::TimeInterval, pub assignment: fforest_claim::measurand::causal::Assignment, pub interference: fforest_claim::measurand::causal::Interference, pub estimator: fforest_core::ids::Digest32, pub identification: fforest_claim::measurand::causal::Identification, pub transport: core::option::Option<fforest_core::ids::Digest32>, pub uncertainty: fforest_claim::claim::interval::ClaimInterval }
struct fforest_claim::measurand::causal::CausalEvidence struct(_);
struct fforest_claim::measurand::causal::OverlapResult struct { pub overlap: fforest_core::ids::Digest32, pub population: fforest_core::ids::Digest32, pub inside: bool }
struct fforest_claim::measurand::causal::PairedEffect struct { .. }
struct fforest_claim::measurand::causal::TransportResult struct { pub transport: fforest_core::ids::Digest32, pub population: fforest_core::ids::Digest32 }
struct fforest_claim::robust::AffineTerm struct { pub dep: fforest_core::ids::Digest32, pub claim_id: fforest_core::ids::ClaimId, pub realization: fforest_core::ids::Digest32, pub coef: fforest_core::units::ratio::Ratio, pub unit: fforest_core::units::MeasUnit, pub bases: fforest_core::units::BasisSet, pub world: fforest_core::ids::context::WorldKind, pub support: fforest_claim::claim::support::Support, pub timing: fforest_core::time::TimeInterval, pub expression_id: fforest_core::ids::Digest32 }
struct fforest_claim::robust::AffineTotal struct { pub constant: fforest_core::units::exact::ExactQty, pub terms: alloc::vec::Vec<fforest_claim::robust::AffineTerm> }
struct fforest_claim::robust::CheckedProof struct { pub argmax: alloc::collections::btree::map::BTreeMap<fforest_core::ids::Digest32, fforest_claim::robust::EndpointChoice>, pub argmin: alloc::collections::btree::map::BTreeMap<fforest_core::ids::Digest32, fforest_claim::robust::EndpointChoice>, pub lower: fforest_core::units::ratio::Ratio, pub upper: fforest_core::units::ratio::Ratio }
struct fforest_claim::robust::ContrastProvenanceInputs struct<'a> { pub a_claim: &'a fforest_claim::claim::Claim, pub a_assessment: &'a fforest_claim::claim::assess::ClaimAssessment, pub b_claim: &'a fforest_claim::claim::Claim, pub b_assessment: &'a fforest_claim::claim::assess::ClaimAssessment, pub dep_roots: &'a [(&'a fforest_claim::claim::Claim, &'a fforest_claim::claim::assess::ClaimAssessment)], pub selection_inputs: &'a [(&'a fforest_claim::claim::Claim, &'a fforest_claim::claim::assess::ClaimAssessment)], pub verb: fforest_claim::derive::VerbScope, pub at: fforest_claim::claim::state::AssessAt, pub base_facts: fforest_claim::claim::assess::StateFacts, pub transform_id: fforest_core::ids::Digest32 }
struct fforest_claim::robust::ContrastRequest struct { pub decision: fforest_core::ids::Digest32, pub a: fforest_core::ids::ClaimRef, pub b: fforest_core::ids::ClaimRef, pub threshold: fforest_core::units::ratio::Ratio, pub interval_metadata: fforest_claim::claim::interval::IntervalMetadata }
struct fforest_claim::robust::CoverBox struct { pub domain: fforest_claim::robust::JointBoxDomain, pub a_feasible: bool, pub b_feasible: bool }
struct fforest_claim::robust::DecisionRobustness struct { .. }
struct fforest_claim::robust::ExactBoxInterval struct { pub lo: fforest_core::units::exact::ExactQty, pub hi: fforest_core::units::exact::ExactQty }
struct fforest_claim::robust::ExpressionTerm struct { pub coef: fforest_core::units::ratio::Ratio, pub dep: fforest_core::ids::Digest32 }
struct fforest_claim::robust::FiniteMember struct { pub values: alloc::collections::btree::map::BTreeMap<fforest_core::ids::Digest32, fforest_core::units::exact::ExactQty>, pub a_feasible: bool, pub b_feasible: bool }
struct fforest_claim::robust::JointBoxDomain struct { pub bounds: alloc::collections::btree::map::BTreeMap<fforest_core::ids::Digest32, fforest_claim::robust::ExactBoxInterval> }
struct fforest_claim::robust::NormalizedContrast struct { pub expression: fforest_claim::robust::NormalizedExpression, pub retained_roots: alloc::vec::Vec<fforest_core::ids::ClaimId>, pub cancelled_roots: alloc::vec::Vec<fforest_core::ids::ClaimId>, pub dep_to_claim: alloc::collections::btree::map::BTreeMap<fforest_core::ids::Digest32, fforest_core::ids::ClaimId>, pub term_meta: alloc::collections::btree::map::BTreeMap<fforest_core::ids::Digest32, fforest_claim::robust::AffineTerm> }
struct fforest_claim::robust::NormalizedExpression struct { pub constant: fforest_core::units::exact::ExactQty, pub terms: alloc::vec::Vec<fforest_claim::robust::ExpressionTerm> }
struct fforest_claim::robust::VerifiedRobustness struct { pub preferred: fforest_claim::robust::Preferred, pub exact_cancellation: bool, pub lower: fforest_core::units::ratio::Ratio, pub upper: fforest_core::units::ratio::Ratio, pub certificate_digest: fforest_core::ids::Digest32 }
struct fforest_claim::units_json::CardSupportFilter struct { pub species_group: core::option::Option<fforest_core::ids::CodeId>, pub product: core::option::Option<fforest_core::units::cards::ProductClass>, pub region: core::option::Option<fforest_core::ids::RegionId>, pub season: core::option::Option<fforest_core::time::SeasonMask>, pub mill: core::option::Option<alloc::string::String> }
struct fforest_claim::uu::FloorTable struct { .. }
struct fforest_claim::uu::RefClassRegistry struct { .. }
struct fforest_claim::uu::RefClassRow struct { pub id: fforest_core::ids::RefClassId, pub vintage: alloc::string::String, pub owner: alloc::string::String, pub measurand: fforest_core::ids::Digest32, pub population: fforest_core::ids::Digest32, pub source: fforest_core::ids::Digest32, pub n: u64, pub error_q: [fforest_core::units::exact::ExactQty; 3], pub eps: fforest_core::units::ratio::Ratio }
struct fforest_claim::uu::UuFloorRow struct { pub family: alloc::string::String, pub h_min: fforest_core::units::ratio::Ratio }
trait fforest_claim::AoaSource trait
trait fforest_claim::claim::support::AmendmentProof trait
trait fforest_claim::claim::support::SupportAtoms trait
trait fforest_claim::guards::AoaSource trait
trait fforest_claim::guards::read::AoaSource trait
```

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

Survey failures expose typed `AbsenceError` and catalogue-backed `FFOREST-REF-122` (exit 3; `AbsenceError::to_refusal`
with deterministic `absence/<reason>` teaching locators covering over-precise input overflow, sensitivity `q < q_min`,
coverage `< min_coverage`, expiry, unsupported extent/season, missing/duplicate/inconsistent correlated groups,
positive detection, model digest mismatch and unknown coverage); malformed `FMT-SURVEYLIK-1` or `ClearancePolicy`
bytes refuse `FFOREST-REF-218` (exit 8).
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

`derive` refuses `FFOREST-REF-114` (exit 3) on NL-10 world/instance/tenant/scope mismatch, `FFOREST-REF-113`
(exit 3) on invalid NL-9 family transitions or non-edition `MeasurandMapping`, `FFOREST-REF-244` (exit 3) on
INV-CLAIM-5 cross-space or misaligned-`r` ensemble joins (naming both space IDs and first misaligned `r`),
`FFOREST-REF-210` (exit 3) at `domain.<axis>` / `domain.<field>` on validity-box or support containment failure
(with range edges in `fix_hint`), `FFOREST-REF-109` (exit 3) on unregistered cards or raw typed-in factors,
`FFOREST-REF-122` (exit 3) on NL-11 A0/A1 laundering, and `FFOREST-REF-232` (exit 3) on unbound calibration receipts.

### §7.5 Claim-read guards, reconciliation guards, and M0 claim reads (BD-051)

- `guards::read`: G-EXEC (`Rendered { Value(ClaimCard), State(KnowledgeState), Refused(Refusal) }`, `render_value`,
  `require_number` raising `FFOREST-REF-211` exit 3 only when a verb demands a number on a `NotObservable` claim),
  G-AOA (`AoaVerdict { Inside, Outside, NoTrain }`, `trait AoaSource`, `check_aoa` refusing `FFOREST-REF-212` exit 3
  fail-closed when no source is supplied or verdict is `Outside`/`NoTrain` for a `Transferred` absolute probability),
  G-WORLD (`ClaimUse { Combined, CitedOnly }`, `check_world` delegating to BD-050's shared NL-10 table and skipping
  `114` for `CitedOnly` per B3D-FINAL-02; `WorldRoster` and `parse_world_id` enforcing BD-030 typed-ID prefixes and
  refusing `FFOREST-REF-110` exit 2 on kind errors), ADR-CLAIM-05 source independence (`DocDigest`, `AncestorRoots`,
  `SourceSelection`, `collect_value_selection_roots`, `check_independence` refusing `FFOREST-REF-236` exit 3 on shared
  Value/Selection roots or session-selected source), and ADR-CLAIM-09 joint difference (`JointErrorLaw`,
  `ConflictVerdict`, `joint_difference`, `gaussian_false_conflict_rate`, `normal_two_sided_p`, refusing
  `FFOREST-REF-215` exit 3 when outward enclosure difference excludes zero or `a - b` leaves the acceptance region,
  leaving unquantified assertions `Unvalidated`).
- `claim::guard`: G-DISC (`Grade { Standard, Disclosure }`, `claim::guard::disclosure(&Claim)`, `disclosure_assessed`,
  `render_with_grade`), refusing `FFOREST-REF-234` (exit 3) when the claim or any transitive Value/Selection ancestor
  has class `Assertion` or `Assumed` (Audit-only excluded) or lacks an `Attested` record.
- Read-move refusals (`fforest-core::refusal`): `FFOREST-REF-104` (separating measurement), `FFOREST-REF-210`
  (validity-box edge), `FFOREST-REF-211` (observing effort), `FFOREST-REF-213` (calibration lane and resolutions
  needed), `FFOREST-REF-215` (conflicting claim IDs opening §24 reconciliation), `FFOREST-REF-216` (coarser published
  aggregate), each exit 3 with concrete move in `fix_hint` and `fix_cmd` null unless registered.
- `read`: six K0 P-8 JSON functions backing M0 `registries/verbs.toml` rows — `claim_show_json` (`View::{Card, Full}`,
  `parse_view_flag` with retired `--card` alias), `claim_absence_json`, `claim_refclass_list_json`,
  `claim_refclass_show_json`, `claim_support_show_json`, and `claim_support_check_json` (dry run only; returns refusal
  plus lawful `next_actions`, never persists).

## No claims

`fforest-claim::envelope_summary` is the sole owner of the zero-sized `NoClaimFlags` struct (INV-ENV-1, ADR-GUARD-04;
no fields, no setters, compile-fail verified). The six frozen flags are always `false` in §11.4 / §29.6 declaration
order: `execution_authorized`, `regulatory_compliance_claim`, `certification_conformance_claim`,
`carbon_verification_claim`, `consultation_adequacy_claim`, and `inventory_disclosure_claim`.
Frozen §11.4 disclaimer (`DISCLAIMER`): "This output makes no execution authorization, regulatory compliance,
certification conformance, carbon verification, consultation adequacy or inventory disclosure claim."

- **Epistemic fold (`EpistemicFold`, `FoldInputs`, `SealerState`, `CalCertScope`, `UuKind`, `CalibKind`,
  `NonDecisionReason`, `summarize`, `summarize_for_scope`, `summarize_checked`)**: folds NL-1/2/5 over envelope `data`
  in §11.4 FMT-ENV-1 declaration key order without `provenance` (BD-303 appends `DataLaneProvenance`); `None` fold
  inputs fail closed (`AboveCeiling`, no `WithinTolerance` / `CalibrationInadmissible`, `Unsealed`); empty `data`
  sets `decision_grade = false` with `EmptyData`, `weakest_class = Assertion`, and `weakest_color = None`;
  `within_tolerance` matches `CalCertScope` (`BLAKE3 derive_key("FMT-CALCERT-1/scope")` over P-8 `{horizon, metrics,
  population, segment}`) by exact digest equality even with `FlipMargin`.
- **G-ENV-1 (`check_received_flags`, `check_received_flags_quarantined`)**: any received `flags` object with a `true`
  flag, missing key, unknown key, duplicate key, or non-boolean value refuses `FFOREST-REF-233` (`EnvelopeFlagViolation`,
  exit 8) and marks the received output quarantined.
- **G-NOCLAIM-1 (`NoClaimAllowlist::load`, `NoClaimTemplate`, `NoClaimPhrase`, `SystemText`, `TextSegment`,
  `lint_template`, `lint_text`)**: loads `[[phrase]]` and `[[template]]` rows from `registries/noclaim_allowlist.toml`
  under the §30.6 TOML subset (refusing `FFOREST-REF-527` exit 8 outside subset and `FFOREST-REF-218` exit 8 on
  malformed rows or `NoClaimTemplate.digest` mismatch against `BLAKE3 derive_key("FMT-ENV-1/noclaim-template")`);
  scans only `TextSegment::SystemText` after NFC normalization, default case folding, and longest-first `[[phrase]]`
  masking on UAX #29 word boundaries (entry `-` matches U+002D/U+2010/U+2011; entry space matches any `White_Space`
  run; quotes in system text exempt nothing), refusing `FFOREST-REF-491` (`NoClaimWording`, exit 3) on the 11 banned
  entries.
- **`DecisionRobustness` (`FMT-ROBUST-1`, ADR-CLAIM-10, BD-654) — no probability and no calibration**:
  `DecisionRobustness` (`BLAKE3 derive_key("FMT-ROBUST-1")` over P-8 JSON with CAS objects under
  `FMT-ROBUST-1/expression`, `FMT-ROBUST-1/joint-domain`, and `FMT-ROBUST-1/proof`) certifies only symbolic
  cancellation of provenance-bound shared dependencies or exact outward sign preservation over the registered
  joint box domain. It supplies **neither a choice probability, nor a confidence level, nor calibration**;
  its `contrast` is always `IntervalKind::Enclosure` with `level = None`, it carries no probability or calibration
  field (compile-fail enforced), it never adds a `CalibrationFlag`, and consumers must render it strictly as a
  robustness statement. Matching numeric amounts alone never identify a dependency, and an unenclosed retained
  dependency renders `Indeterminate` rather than a certified choice or a refusal.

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

Validation surface: `cargo test -p fforest-claim`, `cargo test -p fforest-core units::tests::decay_law_variants`,
the crate's compile-fail doctests, `bash e2e/wp01_family.sh`, `bash e2e/wp01_absence.sh`,
`bash e2e/claim_derive.sh`, `bash e2e/units_map.sh`, `bash e2e/claim_read.sh`, `bash e2e/envelope_summary.sh`,
and `bash e2e/robust.sh` (with `claim::nl_props` executing
15 × 100,000 Philox-generated provenance DAGs). Registered M0 claim-read verb rows in `registries/verbs.toml`:
`fforest claim show`, `fforest claim absence`, `fforest claim refclass list`, `fforest claim refclass show`,
`fforest claim support show`, and `fforest claim support check`.
The known-answer matched outcomes (9,7) and (12,8) give exactly 3; the negative-survey KATs give `3/8`, `3/38`,
`5/19`, and `9/34` exactly; `map` interior knots `(0,0),(10,130),(20,120)` on `[5,15]` give `[65,130]` and
moisture `[9/20,11/20]` gives exact rationals `[9/11,11/9]`; ADR-CLAIM-09 reconciliation KAT gives 70 t enclosure
threshold, 50 t independent Gaussian 95% threshold, and ~0.6% false conflict rate at 70 t. Gate records remain pending.

`cargo run -p fforest-claim --example causal_probe` decodes the frozen matched-pair fixture, admits
its source-population design, computes `(9-7 + 12-8)/2 = 3` exactly, and demonstrates refusal 104
after changing the design to an unidentified observational study. Its stated confidence interval
comes from the fixture; the example does not estimate that interval from the two pairs.

## Split or retirement

No split planned through M4 (§31.4).
