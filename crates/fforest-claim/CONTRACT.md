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
