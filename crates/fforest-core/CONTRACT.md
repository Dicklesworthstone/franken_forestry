# fforest-core contract

Status: partial implementation (§0.4), not a frozen WP-01 API. Determinism: exact for time arithmetic and persisted canonical bytes.

## Purpose, layer, closure and unlock

Owns (§31.4 atlas) the shared pure contracts and numerical primitives for every forestry crate.
Layer: S0 core, std only (§31.5). Closure: main. Unlocked at M0.

## Ownership and exclusions

The registry reader and card-convention reader already exist. BD-031 now supplies exact timestamps,
Gregorian dates, half-open intervals and bounded-denominator year fractions.
BD-030 now supplies distinct typed identifiers, checked registry/prefix parsing, replay-anchor bytes,
domain-separated BLAKE3 addresses and streaming SHA-256 external checksums.
BD-032/033 now supply checked ratios and intervals, typed quantities, an admitted unit catalogue,
explicit moisture conversions and exact decimal rounding. DayCount supplies five exact conventions.
BD-058 now supplies the strict P-8 byte codec, scalar/container adapters, 225 primitive identifier
adapters and the specified time and quantity wire DTOs.
BD-034 now supplies measurement identity and explicit directional method-edition mappings.
BD-039/653 now supply basis-aware exact money and work-bounded discount proofs. Money arithmetic
requires an explicitly admitted immutable FA unit scale; the external FA pin remains unadmitted.

BD-037 now supplies quad-temporal evidence stamps, anchor-bounded queries, document references
and immutable publication snapshots.
BD-038 now supplies checked civil reporting periods, regional growth years, G-TIME-1 boundary
validation, and pure RFC 8536 TZif v2/v3 evaluation (`TzifZone`, `ZoneInstantInfo`,
`SiteCalendar::business_day_of`) over caller-supplied compiled zone bytes; instant-to-civil
mapping is never guessed and no host timezone database or clock is ever read.
Ledger I/O, system clocks, growth models, runtime admission and financial policy stay outside this crate.

BD-042 adds checked evidence/distribution DTOs, explicit validity domains and immutable
conversion cards. BD-035 supplies rule-specific log-scale labels and exact actual/nominal lumber
quantities. BD-036 adds `units::logrule` (`LogDims`, `RendererStatus`, `renderer_status`, `render`)
enforcing the `OPEN-UNIT-1` fail-closed default (`default governs (not decided)`): every unpinned
or label-only log-rule edition refuses `FFOREST-REF-109`, the App. D.11 Doyle formula is never
enabled as a renderer, and `OPEN-UNIT-2` retains its `FFOREST-REF-107` undeclared-foot default.
BD-049 now supplies registered numeric point images through `apply_card`.
Evidence-class composition remains in `fforest-claim`; full claim propagation (BD-050) and
admission of empirical card corpora remain separate work.

## Public types and formats

### Deterministic draws and bounded execution (BD-041)

`rand` implements the ADR-DET-02 logical identity tuple, named gate seed roots,
and indexed Philox4x32-10 draws through the L-03 lift. Every identity uses the
specified fixed little-endian bytes, length-prefixed UTF-8 fields and distinct
none/event/occurrence tags. Oversized fields fail before allocation or narrowing.
The first 96 BLAKE3 derive-key bits supply seed/tile; the registered kernel word
remains separate. No mutable global cursor, entropy source or runtime is used.
`kernelctl::draw_key` composes replicate and identity keys in the prescribed
`FFOREST-PHILOX-1/draw` domain. The independent identity and SeedRoot goldens,
Random123 known answers and no-op/reordering tests live in `tests/random_identity.rs`.
These reproducible keys provide no cryptographic secrecy or authentication.

`KernelCtl` carries the replicate key, logical `ForestTime`, stand-year and
solver-iteration allowances, determinism class and a caller-provided `CancelProbe`.
One `WorkMeter` is shared by all substeps of an invocation. Charges happen before
work; a mixed charge debits both dimensions atomically or neither. `at_step`
counts accepted nonempty work batches, not scalar operations. Zero-sized charges
only poll cancellation. The first stop remains latched, so clearing a flag or
retrying a smaller charge cannot resume a partially failed invocation. Kernels
stage output privately and check cancellation again at publication boundaries;
the `Kernel` trait returns a complete result or `KernelStop`. Cancellation and
exhaustion retain exit 4; domain refusals retain their registered code and exit.

Determinism classes are ordered Exact, BitwisePortable, DeterministicPerIsa,
ThreadVariant, with strict canonical variant spellings. A weaker class cannot
satisfy a stronger requirement. `math_path` always selects the deterministic lift
for Exact/BitwisePortable and allows ISA math only when explicitly permitted.
Class selection itself is not a certificate; floating-point helpers cannot
establish Exact arithmetic, and ThreadVariant remains uncertifiable.
`tests/kernel_control.rs` checks cancellation before work and publication, budget
atomicity, full-width counters, refusal propagation and paired-draw invariance.

`data_contract::MillRankKey` carries a rank key and an explicitly ordered haul-cell
list. The sealer's protected-file codec, runtime replicate scheduling, certificate
admission and registry kernel-word uniqueness remain downstream responsibilities.
This library slice does not close BD-041's complete acceptance or runtime gates.

`Color` supplies checked Verified, Validated and Estimated DTOs for BD-045. Its P-8 codec validates
estimator identities and dispersion parameters; closed exact enclosures and validity boxes retain
their checked shapes. A decoded label authenticates no source evidence or calibration certificate.
`data_contract::RowState` (`Emitted`, `Redacted`, `NotObservable`; §33.4) supplies the S0 source-row
availability partition mapped by K0 into `KnowledgeState`. NL-1 composition and capability-backed
assessments live in `fforest-claim`.

The time module exposes ForestTime (signed i64 microseconds from the Unix epoch), CivilDate,
TimeInterval, YearFraction (reduced i128/u64 with denominator dividing L), YearBasis, Days,
DayOffset, SeasonMask, PeriodId and PeriodKind. Its textual codecs reject noncanonical integers
and fractions. The canonical module implements their persisted P-8 representations.

`ReportingCalendar` resolves Monthly, Bimonthly, Quarterly, Annual and explicitly tiled Custom
periods into inclusive `ReportingPeriod` dates. Bimonthly begins Jan–Feb and Quarterly Jan–Mar.
Custom boundaries are cyclic half-open ranges; continuity and exactly one wrap reject omitted or
overlapping portions of the year. `DayOfYear` excludes February 29 because a boundary must exist
in every year. `GrowthCalendar` derives its regional year from that boundary and streams inclusive
`growth_ticks` in constant memory. Calendar arithmetic uses Gregorian dates rather than 365-day shifts.
All types have strict P-8 codecs; admission checks direct Custom construction before every use.
`check_aggregate_boundary` accepts only complete consecutive reporting/growth periods. Refusal 118
retains the exact calendar and declared dates and reconstructs its nearest-boundary teaching text
on decode, rejecting edits to that context. Instant aggregates require an explicit site-zone mapping;
the civil adapter refuses them instead of silently treating them as UTC dates.

FMT-IDS-1 binds CLI prefixes to distinct types. FMT-ANCHOR-1 stores a little-endian count followed by
(cell, sequence, 32-byte head) rows. Only ledger cells 1–8 construct; rows must be unique and ascending.
External Sha256 and internal Digest32 remain different Rust types. Landbase CellId is not LedgerCell.
`BranchSpec { world, at, intervention, draw }` and `BranchRef::of(&BranchSpec)` (`BLAKE3 derive_key("BranchRef")`
over canonical P-8 `BranchSpec` bytes; B3D-WP-01a-51, BD-046) keep `DrawKey` outside claim bodies.

P-8 encodes unique object keys in raw UTF-8 byte order, exact native integers, quoted wide integers,
finite ES2015 binary64 numbers, explicit nulls and lowercase hexadecimal bytes. The Canonical trait
and exact-field helper support typed DTOs. Encoding applies the typed decoder's invariant checks
before emitting bytes, including through nested containers; raw public tuple construction cannot
bypass a Key or Slug constraint. Decoding verifies both canonical JSON and the typed re-encoding,
so narrowing a number or normalizing a field cannot silently change committed bytes.
Raw ExactQty and QtySpec wire decoding preserves explicit unit IDs, bases and decimal scale.
UnitRegistry admission remains explicit; the codec does not assign physical meaning to unknown units.
Depth is bounded at 128 containers; callers own total byte limits at their I/O boundary.

The units module distinguishes dimension, basis and representation. Floating and rational quantities
store SI values. `FamilyKind` (`World`, `Contract`, `Counterfactual`, `PopulationEffect`, `ModelContrast`;
§8.4, §11.4, BD-052) provides the S0 measurand-family tag for envelope epistemic summaries. ExactQty is a raw decimal wire DTO; UnitRegistry::bind_exact and Qty::from_exact admit it
against a caller-provided registry before public arithmetic. ExactValue retains basis tags and the
unit definition; typed exact quantities retain their admitted definition as well. Reusing an ID with
a different definition does not make values compatible.

`LogScaleBoardFeet<R>` binds a sealed rule family, edition, merchandising specification and
admitted registry definitions. Edition/spec conflicts refuse 106; label-only imports remain
possible, but a missing recovery card or unpinned empirical binding refuses 109. Rule/merch
registry parsing is strict; production rule tables are not invented. `LumberBoardFeet` distinguishes
actual physical volume (exactly 144 in³ per BF) from nominal tally with stated thickness, width
and sale rule. Nominal tally cannot supply physical volume. Exact piece arithmetic retains
rational results such as 1/144 BF and requires explicit rounding before a repeating decimal
can become an `ExactQty`. `Known<T>` distinguishes an observed zero or empty collection from
the four explicit unknown reasons; its canonical codec never substitutes a default observation.

`MeasuredQty` retains its method/bases, admitted unit definition and an exact bounded rational.
`CardBook` (and in-memory test/probe book `MemCardBook`) must return the requested key and identical
card content verified by `check_registered` (refusing `109` on absent id or differing `CardRef`).
`CardBinding` fixes and hashes complete input/output coordinate definitions and any log-rule pins; Curve
and Constant coordinates cannot be inferred from a card's bare numeric coefficients. `apply_card` checks
registration (`109`), identity (`105` basis/log-rule, `106` method-only, `109` other kind) and the declared
input range (`210` at `domain.input`), then evaluates constants or exact linear segments with no extrapolation.
`ZoneRulesRef` and `SiteCalendar` carry pinned IANA tzdata release, zone name, and local `DayOffset`
boundary as pure P-8 DTOs (§8.5); `TzifZone::parse` evaluates caller-supplied RFC 8536 v2/v3 bytes
(transitions and POSIX TZ footer) so `SiteCalendar::business_day_of` maps instants to site business
days across DST without reading host files. `CivilDate::{weekday, day_of_year}` supply pure Gregorian
weekday (`0..=6`) and ordinal day (`1..=366`). `CardEvaluation` retains the full binding and CardRef. Table
knots remain exact decimal values; binary64 inputs/curves retain their exact bit values and
always require a declared, logged rounding policy at decimal export. Work/range exhaustion
returns typed arithmetic failure without an approximate substitute. Nominal lumber admission
is refused until a metadata-preserving DimensionBasis bridge exists. Full support/validity
containment, statistical uncertainty propagation and claim construction remain separate
from these numeric adapters; no empirical forestry coefficients are admitted by these fixtures.

`apply_card_interval` computes the exact deterministic image of a closed input interval. Both
endpoints pass the point guards and the registry must reproduce the full binding. Table/Curve
images include every interior knot, so a turning point inside the input interval cannot disappear
from its bounds. Signed constants reverse bounds as required. `CardIntervalEvaluation` retains
the unrounded input and output fractions and complete card binding. Decimal export always requires
explicit lower Floor and upper Ceiling policies and returns two rounding records, even for exactly
representable extrema. Selecting an exact table knot cannot bypass a floating input's logged export
boundary. This numeric enclosure carries no confidence/prediction level or admitted Claim semantics.

`Refusal::conservation_residual` binds a failed exact balance to a typed `ConservationContext`.
It retains signed wide-rational residual bytes, the original decimal tolerance, bases and full unit
definition. Construction and decoding require a nonnegative tolerance and strict absolute residual
excess; the exact diagnostic text is regenerated from that context. Ordinary 101 refusals remain
catalogue-only. The arithmetic balance operation lives in `fforest-claim::claim::conservation`;
diagnostic unit metadata does not confer fresh registry admission or commit authority.
`Refusal::ensemble_space_mismatch` (`FFOREST-REF-244`, exit 3; BD-050) and `Refusal::domain_range_edge`
(`FFOREST-REF-210`, exit 3; BD-050) similarly reconstruct deterministic teaching guidance from validated
locators (`ensemble/space_a=<hex64>/space_b=<hex64>/r=<u64>` and `domain.<field>/lo=<lo>/hi=<hi>`) on decode.
`Refusal::non_identifiable` (`FFOREST-REF-104`), `Refusal::not_observable` (`FFOREST-REF-211`),
`Refusal::calibration_required` (`FFOREST-REF-213`), `Refusal::conflicted_sources` (`FFOREST-REF-215`), and
`Refusal::redacted_input` (`FFOREST-REF-216`) reconstruct concrete §7.5 repair moves on decode (BD-051).

Money exposes FaUnitRef, FaUnitScales, MoneyBasis/MoneyBasisId/MoneyBasisBook, Money, DatedCash,
RateClaim and the nine RoundingRule variants with explicit Rounding data.
FMT-MONEYBASIS-1 binds price level, tax basis and financing by a domain-separated content address;
the basis book rejects forged identities. FaUnitScales contains caller-admitted immutable definitions,
with no inferred currency scale or unverified FA table embedded. Money::from_fraction consumes exact
major-unit rationals and returns one MoneyRoundingRecord alongside the minor-unit amount. Its
output retains the FA unit and money basis, without assigning a measurement-unit identifier to cash.
money::post::post takes exact major-unit legs for one admitted unit and economic basis. It records
the HalfEven rounding of their exact sum, truncates each leg toward zero, and distributes the
residual one minor unit per eligible leg in descending same-sign fractional magnitude, ties by
ascending LegId. Duplicate IDs fail before arithmetic. A total or leg outside i128 refuses 111.
The record codec checks the exact input proves the rounded mantissa; external FA admission still
belongs to the caller. The existing quantity RoundingRecord remains separate.

money::wide provides capped sign/magnitude WideInt and reduced WideFrac arithmetic plus WorkBudget.
money::discount discounts DatedCash at settlement times under all five exact DayCount conventions.
Annual integer horizons and perfect rational roots stay exact; fractional annual and continuous
horizons use outward dyadic log/exp enclosures. FMT-DISCOUNT-1 records the inputs digest, exact or
outward fraction bytes, method, work usage, declared rounding and final mantissa. Bounds are in major
currency units; the low-level discount_terms input is explicitly in integer minor units. Its numeric
input digest uses a separate context from the basis-aware settled-cash input format. Record decoding
verifies canonical fractions and that every bound endpoint proves the recorded rounded amount.

`math::ln_bounds` and `math::sqrt_bounds` expose inclusive `RationalBounds` for exact
statistical consumers, with precision admitted only in 16..=256 and a shared
`money::wide::WorkBudget`. Logarithms require positive inputs and reuse the certified
discount atanh series, directed rounding, and power-of-two normalization. The discount
caller retains its original arithmetic sequence, work count, and proof bytes. Square roots
require nonnegative inputs: an exact integer Newton solve of the scaled rational gives
consecutive dyadic endpoints, collapsing only when the original scaled rational is an
exact square. A truncated integer quotient alone cannot establish exactness. Invalid
domains or precisions refuse `OutOfRange`; integer capacity and work exhaustion refuse
without a fallback. A result consumes at least one work unit, including exact zero roots.
Logarithm precision bounds the internal series target, not a universal absolute width
after scale normalization; downstream proofs use the returned endpoints. These primitives
admit no probabilistic model, independence assumption, or statistical certificate.

The units module also exposes S0 EvidenceClass (eight classes, deliberately no total ordering),
checked DistSpec (Normal, LogNormal, Gamma, Beta, StudentT, Uniform, explicit-basis Dirac and exact
Bernoulli), and DecayLaw clearance metadata. Their P-8 codecs reject unknown fields, noncanonical
probabilities, nonfinite parameters, negative scales, invalid shapes and inverted bounds. Zero scales
remain structural DTO values, requiring later forecast-admission refusal 239; these DTOs grant no
measured class, calibration, distribution computation or predictive-law admission. Evidence meet and
exact absence rules live in fforest-claim.

MeasurandId binds quantity kind, exact method-edition key and the complete ordered BasisSet.
Its P-8 bytes are frozen by shared golden fixtures. MappingIndex admits only an edition-only
change, rejects duplicate directed pairs without overwriting them, and returns the pinned CardRef.
check_edition_mix refuses an unmapped edition change with 113; different kinds or bases remain
the consuming guards' responsibility. No automatic inverse, transitive mapping, latest-edition
preference or numeric conversion is implied. Public tuple bypasses are checked at registration
and canonical-storage boundaries. Edition and duplicate-card context is retained in the refusal
locator; non-locator UTF-8 bytes use lossless percent escaping.

TemporalStamp keeps valid, collected, available and recorded time distinct, with an explicit
optional VintageRef. The pure as_of_decision, for_period and as_published query modes preserve
input order and return their exact anchor high-water marks. Availability queries require the
entire inclusive availability bound to end at or before the decision; period queries use
overlap with the supplied half-open period; vintage queries match both source and edition.
A record above its cell's anchored sequence, or in an absent cell, is excluded regardless of
its wall-clock time. require_available_by is the G-TIME-2 refusal boundary for conditioning
on future information; its 108 refusal carries deterministic record and time context.

Snapshot freezes source, vintage, release, publication bounds, external SHA-256, fetch time,
terms SHA-256 and mirror principal. FMT-SNAP-1 hashes canonical bytes with witness set to null;
attaching a witness leaves SnapshotId unchanged. DocRef distinguishes retained CAS bytes from
reference-only external bytes. The narrow licence DTOs and principal codecs carry metadata;
they do not admit a source, enforce a licence, verify a witness or perform I/O.

The BD-042 additions are exported from `units`:

- `EvidenceClass` and its P-8 codec; the single enum definition has no total ordering.
- `DistSpec`, `DistSpecError` and `DistSpec::check` for Normal, LogNormal, Gamma, Beta,
  StudentT, Uniform, Dirac and Bernoulli descriptions.
- `ValidityBox`, `AxisKey`, `AxisBound`, `AxisValue`, `BoxPoint`, `BoxError`, `AxisFailure`
  and `AxisFailureKind`; checked construction, domain membership, intersection and canonical codecs.
- `CardSupport`, `CardForm`, `ProductClass`, `ConversionCard` and `CardError`. A checked card exposes
  immutable accessors, `p8_bytes`, `from_p8` and `card_ref`. FMT-CONVCARD-1 is the complete P-8
  card body; its `CardRef` is BLAKE3 derive-key with context `FMT-CONVCARD-1` over those bytes.
- `MeasurandMapping`, a checked conversion-card wrapper that registers its exact direction
  in `MappingIndex`; `Interval<ExactQty>::new_exact` and its canonical codec; the checked
  inner-u16 P-8 codec for `SeasonMask`.

### S0 `data_contract` DTOs and FMT-FIAPAIR-1 golden reader (BD-700)

`data_contract` provides all seven S0 wire DTO groups with strict P-8 canonical JSON codecs and frozen goldens under `tests/golden/data_contract/`:

1. **Owner-capture `ValueBridge` (§20.3, §20.8):** `CaptureParty` (5 variants), `CaptureMechanism` (8 variants), `CaptureCosts` (6 signed baseline-relative changes) and `ValueBridge` (`ValueBridge::new(ValueBridgeInput)`). Enforces both rules exactly on `i128` mantissas:
   - **No double-counted transfer price:** each `CaptureParty` appears at most once in `party_splits` (sorted in declaration order; `ValueBridge::new` sorts unique parties, while P-8 decode rejects unsorted bytes with `218` and never re-sorts), `Σ party_splits == total_surplus`, and the `Landowner` split equals `owner_allocation` (0 when absent).
   - **Exact net-capture identity:** `owner_cash − Σ costs_and_risk == net_after_costs_and_risk`.
   A duplicate party or residual refuses `101` (`ConservationResidual`, exit 8) naming the residual; overflow refuses `111`, mixed currency refuses `116`, and mismatched money basis/unit version refuses `115`. `capture_evidence` stays separate from physical evidence.
2. **Objective and risk (§20.8, B3D-WP-01b-23, B3D-WP-07a-84):** `MandateKind` (5 variants), `ObjectiveDenominator`, `ObjectiveUnit`, `ObjectiveAmount`, `ObjectiveValue`, `RiskBudget`, `CvarLimit` (type alias of `RiskBudget`), and `RiskPreference` (`MinimaxVsStatusQuo` | `WeightedFamily { weights, grant }`). Comparing `ObjectiveValue`s checks amount/denominator variant equality first (`105` `BasisMismatch`), then every remaining `ObjectiveUnit` field (`mandate`, `horizon`, `basis`, denominator parameters `ref_shares`/`split_factor`/`acres`), refusing `117` (`DiscountBasisMismatch`) naming both units.
3. **Quality of earnings (§26.8):** `ValuationBasis` (5 variants), `QoeFindingKind` (5 variants; only `Misclassification`/`PolicyBreach` refuse 198 downstream in G-QOE-1), `QoeFlag`, and `QoeCheckReport` (exact 9 slots, `class` in `1..=9` matching `slot + 1`, empty slot = clear).
4. **Rights (§22.6, B3D-WP-01b-24, B3D-WP-20-62):** `RightKind` (12 variants), `IncomeClass` (3 variants), `RightsBundle`, and `IncomeStream` (`terms_floor_class()` returns `Some(EvidenceClass::Assertion)` when `instrument` is `None`).
5. **FIA pair-corpus block & `FMT-FIAPAIR-1` S0 golden reader (§14.4, B3D-WP-05a-01/-03/-41/-42, B3D-WP-05b-02, B3D-LEAD-10/-13):** `SpeciesCode`, `StateCode`, `EvalType`, `FiaSnapshotRef`, `FiaSiteTree`, `FiaPairCond`, `FiaTreeStatus`, `CensoringRecord`, `CauseProtocol`, `DbhProtocol`, `StemMeasurementProtocol`, `FiaPairTree`, `FiaPairRow`, `FiaEpochEntry`, `FiaHoldoutManifest`, and `FiaPairCorpus`. Construction and P-8 decode enforce (`218` on violation): `prev_dbh.is_none() == (status == Ingrowth)`, fixed `QtyValue` units (DBH in inches `MeasUnit(7)`, heights & `si_ft` in feet `MeasUnit(6)`, `tpa` in trees/ac `MeasUnit(1001)`, `condition_ba` in ft²/ac `MeasUnit(1002)`, `water_mm_y` in mm/yr `MeasUnit(1003)`, `ExceptionalHeight.height_m` in metres `MeasUnit(5)`), strictly state-sorted `snapshots` whose P-8 SHA-256 equals `snapshot_sha256`, unique `(StateCode, EvalType)` EVALIDs, `manifest_digest = BLAKE3 derive_key("FMT-FIAPAIR-1")` over P-8 bytes omitting `manifest_digest`, and `FiaPairCorpus::digest` over corpus P-8 bytes. `id` and `lineage` are opaque 32-byte digests; S0 holds no ingest key.
6. **TreeMap stand prior (B3D-WP-05a-65):** `TreeMapStandPrior` with strictly `tm_id`-sorted duplicate-free `mix` and `lists` and finite `f32` `tpa` encoded as exact `f64` widening (refuses `218` otherwise).
7. **Obligation stale notice (§23.4, B3D-WP-11a-65):** `PlanLineStaleNotice { unit, requirement, event, unit_epoch, at }`.

These DTOs carry validation and canonical codecs only; they admit neither physical truth, contract authority, source evidence, accounting-unit registries, nor FIA ingest keys. Validation: `cargo test -p fforest-core data_contract`, `cargo test -p fforest-core --test value_bridge`, and `bash e2e/data_contract.sh > target/e2e/data_contract.ndjson`.

### Evidence outcomes and kill assessments (BD-733)

`fforest_core::evidence_outcome` defines the six exact §36.1 `EvidenceOutcome` variants (`ConfirmedUseful`,
`ConfirmedHarmful`, `PracticallyEquivalent`, `InsufficientEvidence`, `BlockedByData`, `InvalidMechanism`),
`KillAssessment` (addressed under `FMT-GATEREC-1/kill-assessment`), `BandEvidence` (addressed under
`FMT-GATEREC-1/support`), `default_practical_band` (`[-1/20, +1/20]`), `classify`, and `EvidenceOutcome::consequence` /
`blocks_evidence_use`. Evaluation order is fixed: instrument/mechanism validity (`InvalidMechanism`) first, source
adequacy (`BlockedByData` when `!controls_usable || !data_available`) second, then exact rational comparison against
the closed frozen practical band (`lo > band.hi` Useful, `hi < band.lo` Harmful, contained Equivalent, else
InsufficientEvidence). Persisted gate–kill–closure association checks belong to `fforest-verify::gates` (BD-270).

### FMT-CAS-1 pure framing (`cas::root`, BD-044 / B3D-LEAD-21b)

`fforest_core::cas::root(payload: &[u8]) -> Result<Digest32, CasError>` computes the FMT-CAS-1 Merkle root for an
in-memory payload with no store or I/O (4 MiB leaves hashed under `FMT-CAS-1/leaf`; level-grouped fanout-16 parent
nodes hashed under `FMT-CAS-1/node`, with a single leaf wrapped under a level-1 parent). Verified against all five
normative §12.4 all-zero payload roots (0 B, 1 B, 4 MiB, 4 MiB + 1 B, 100 MiB) and the 2,145-byte 65-edge spill
layout in `fforest_core::cas::tests::five_golden_roots`.

## Invariants and guards

All civil days have exactly 86,400 seconds. Dates use the proleptic Gregorian calendar.
Intervals are nonempty and half-open; timestamp arithmetic never wraps or saturates.
Year-fraction arithmetic reduces exact wide intermediates before deciding whether a result fits i128.
No time operation reads a system clock, filesystem or environment.
Act/Act evaluates partial and whole Gregorian years without iterating over each day or year.
30/360 uses Bond Basis and refuses sub-day input; reverse intervals negate the exact result.

Ratio and decimal arithmetic reduce wide intermediates before checking final representation bounds.
Rounding decomposes the actual IEEE-754 binary64 input and uses exact integer quotient/remainder;
it never first multiplies a float by a decimal power. Rounding rules and sites are explicit.
Unit conversion admits only registered exact factors and compatible bases. Green/oven-dry moisture
conversion requires an explicit moisture convention and valid value. No density or log-rule factor
is guessed from the numeric unit identifier.

G-MONEY checks the admitted unit, immutable version, economic basis and checked i128 range.
Discount rates must match cash-flow bases. All signed legs are combined before the single final
rounding; intermediates never use f64. G-DISCOUNT caps every integer at 128 u32 limbs and charges a
work budget before arithmetic. discount-v1 permits at most 2^24 work units, lowerable by the caller.
The enclosure precision starts at 64 bits and doubles; log and exp use the explicit §8.4 series-tail
bounds with directed intermediate rounding. If the aggregate endpoints do not prove one rounded
mantissa within the limits, no Money is returned. The error retains the last completed enclosure,
when one exists, and the consumed budget. Canonical fractions reject negative zero, high zero limbs,
unreduced values and nonpositive denominators.

The minimum timestamp is -290308-12-21T19:59:05.224192Z. The Dec 22 date printed in the
original §8.5/BD-031 example is one day late: floor(i64::MIN / 86,400,000,000) is
-106,751,992, the Gregorian epoch-day of Dec 21. The regression suite independently
counts leap years and checks this identity.

For BD-042, validity axes are sorted, unique and checked against their numeric or categorical
bound kind. Every declared axis is required at use; numeric comparisons preserve exact decimal
values across scales, require identical unit IDs and perform no implicit conversion. Intersections
retain all constraints and distinguish an empty domain (`None`) from an unconstrained empty box.

Every conversion card declares at least one validity axis. Its source, support, form, uncertainty,
evidence and measurands are bound into the content address. Fields are private and accessors are
immutable, so edits require constructing another checked card. Tables and curves require at least
one row and strictly ascending input coordinates; table input units and output units are each
consistent. All curve values are finite. A single-row table or single-knot curve represents a
single coordinate and grants no surrounding interpolation or extrapolation policy.

Distribution scales are nonnegative, shapes positive, and all floating parameters finite;
Bernoulli probabilities are checked exactly in [0,1]. Degenerate zero-scale distributions remain
representable for downstream forecast admission to decide. `dispersion: None` means unstated
uncertainty. Season-mask bits outside the twelve months are invalid even when a public tuple
constructor bypassed checks. Edition mappings never infer an inverse or a transitive conversion.

## Refusals

TimeError distinguishes invalid dates, empty/inverted intervals, invalid periods, noncanonical
encodings, denominators outside L and overflow. Arithmetic also exposes checked Option-returning
operations. The future consuming boundary selects its registered Refusal; these library functions
do not fabricate CLI envelopes or gate outcomes.

IdError uses 110 for malformed/wrong-kind/ambiguous CLI identifiers. AnchorError and IdRegistryError
use 218 for invalid canonical data. No implicit kind conversion, digest truncation or anchor sorting occurs.
UnitsError reports unknown units, incompatible dimensions/bases, nonfinite values, invalid moisture,
noncanonical inputs and overflow without silently relabelling quantities.
Canonical-data errors use 218/exit 8; duplicate keys, nonfinite numbers, nonminimal escapes,
noncanonical ordering and alternate typed representations refuse.

MoneyError carries a catalogue-backed Refusal and input-specific detail: 107 for an unknown FA unit,
115 for a missing/mismatched basis or unit version, 116 for mixed currencies, 117 for a rate/cash basis
mismatch, 121 for missing or wrong-scale rounding, and 111 for actual final i128 range overflow.
Annual 1+r<=0 refuses 210. Work/limb exhaustion without a rounding proof is 242, distinct from 111.
DiscountError additionally carries work evidence and the last completed bounds; failure creates no
postable amount. Malformed fraction or discount-record bytes refuse 218.

BD-042 construction defects use typed `BoxError`, `DistSpecError` or `CardError`; malformed
persisted representations refuse FFOREST-REF-218 (exit 8). `MeasurandMapping` delegates invalid
edition changes and duplicate registration to the existing FFOREST-REF-113 boundary. A validity
check returns the specific missing/outside axis; the consuming guard owns its
FFOREST-REF-210 rendering. These DTOs do not independently perform a claim-read guard.

`Refusal::unbudgeted_unknowns` (BD-048) constructs a deterministic FFOREST-REF-490 (exit 3)
refusal with locator `uu/<reason>/<family>` and `fix_hint` naming the missing or inadmissible
term and the default form for that `MeasurandFamily`. For `unregistered_refclass`, `fix_cmd`
proposes the BD-051 refclass-list verb only when that verb is registered in the active
`VerbTable`; otherwise it requires `<term_author>` input. Decoding reconstructs and validates
every field from the locator against the active `VerbTable`.

## No claims

These primitives do not claim calibrated forestry predictions, economic value, an admitted runtime
or a completed milestone. BD-030/031 remain open until their full integration and gate requirements are met. World/label joins,
remaining DTOs and rounding-history adapters, static claim checks, the source-pinned SHA/BLAKE3 corpus captures and the complete refusal envelope remain unfinished.

The money implementation does not supply FX series, deflator or tax rebasing, FA admission, mandated tax-line
rounding, an economic forecast or an appraisal. The specified FA revision
b91345bc593669140b3b748cac98781b3ece8c92 was not retrievable; no replacement source pin is asserted.
Money and discount library coverage does not close BD-039/653 or certify an unrun cross-ISA gate.

Checked card syntax and domain shape do not establish that a source is admissible or a conversion
is empirically valid. No card corpus is seeded here; the three card goldens are explicitly synthetic
dimensionless fixtures. Unit references are checked for same-unit consistency, not silently
admitted through a global registry. This slice supplies no sampler, numeric `apply_card`, `Claim`,
`TransformCap`, calibration or decision-grade output.

## Stack, lifts and analogues

The time implementation is dependency-free Rust. Three temporary u64 limbs keep exact intermediate
products; the persisted representation remains i128/u64. Streaming SHA-256 is forestry-owned safe Rust and uses
constant memory.

`lift` holds FrankenSim code copied at the FF-SIM-00 pin `f2cc89fb856c8a187c5ff93f786ab399ffb9fa87`. Each file is
the origin blob after its `registries/lifts.toml` row's patches; `xtask check-lifts` replays it, and it is never edited
in place (INV-SCOPE-3).

- L-01 `lift::hash` (BD-440): fs-blake3 `lib.rs`. `identity.rs` is left out and `pub mod identity` (origin line 29)
  removed, and so is the origin's `#[ignore]`d timing A/B test (origin lines 642–761), whose `Instant::now` reads are
  wall-clock that S0 may not hold even in tests (check-caps, INV-CX-1). Both are recorded in
  `excluded_ranges = ["29–29", "642–761"]` and the header's `Excluded:` line. The transform is L-08's
  (`xtask::blake3`); the two files differ only in the `Changes:` line. The removal leaves two adjacent blank lines,
  so the lifted modules are excluded from rustfmt (`#[rustfmt::skip]` on their `mod` lines, as L-08's is) rather than
  widening the excluded range.
- L-03 `lift::philox` (BD-442): fs-rand `philox.rs`, header only. `fs_rand::Stream` and `StreamKey` are not lifted:
  stream keys are P2 §12.4's (BD-041).
- L-02 `lift::det` (BD-441): fs-math `det.rs` and `det/extended.rs` (the deterministic `exp`, `ln`, `sin`, `cos`,
  `tan`, `atan2`, `pow`, `erf`, … and their ULP budgets), with `eft.rs` (`lift::eft`: error-free transforms),
  `dd.rs` (`lift::dd`: double-double `Dd`) and `payne.rs` (`lift::payne`: the Payne–Hanek reduction `det` uses
  above `det::TRIG_DOMAIN` = 2²⁰). Nothing is excluded; besides the header, the only change is the crate-path prefix
  (`crate::payne`, `crate::dd`, `crate::eft` → `crate::lift::…`), one registered patch per file that has any (eft.rs
  has none). `dd` and `payne` are crate-visible: `payne`'s origin-public helpers serve FrankenSim's own tests, so its
  `mod` line also carries `#[allow(dead_code)]`. All four `mod` lines carry `#[rustfmt::skip]`.
- L-06 `lift::qmc` (BD-445): fs-rand `qmc.rs` lines 30–31 (`MAX_SOBOL_DIM` = 10) and 47–217 (the Joe–Kuo D6 head,
  `Sobol` and `owen_scramble`); the module docs and imports, the CBC block and the lattice code with the origin tests
  are left out (`excluded_ranges = ["1–29", "32–46", "218–972"]`). The one code change is the Owen re-key (B3D-WP-14-05):
  `fs_rand::Stream` is not lifted, so `owen_scramble` calls `lift::philox::philox4x32_10` with the origin's word layout
  (`[idx lo, idx hi, dim, 0x0E11]`, key `[seed lo, seed hi]`), keeping the u64 seed signatures, and the scrambled points
  equal the origin's bitwise at every seed. At most 10 dimensions are quasi-random (`Sobol::new(11)` panics); further
  axes take keyed Philox draws until UA-FSIM-13. Use `Sobol::scrambled` or `point_with_owen_scramble`;
  `owen_scramble` is private.

The goldens (`lift::golden`, forestry's own) compare each lift with origin outputs generated at the pin from frozen
corpora under `tests/golden/lift/<id>/` (`crates/xtask/golden_gen/`). L-02's covers 10⁴ left-to-right `Dd` sums and
`sin`, `cos`, `tan` of 10⁴ arguments, 5,000 of them above 2²⁰, bitwise. L-06's covers the unscrambled points of
`Sobol::new(d)`, d = 1–10, 10⁴ each, the origin's stratification fixtures and the Owen-scrambled points at 16 drawn
seeds, compared through BLAKE3 over every coordinate's f64 bits. With FF-SIM-00 retrievable via its P-10
RemoteRef pin (`franken-stack.lock`, `7166b38`), `xtask check-lifts` verifies L-01, L-02, L-03 and L-06
against the pinned origin blobs; GATE-LIFT-01 closure is tracked by BD-446.

## Verbs and gates

No CLI verb is claimed yet. Tests cover all Gregorian dates from 1900 through 2200, 10,000 full-range
timestamp round trips, independent Python Fraction known answers for extreme rational arithmetic,
overflow, canonical encodings and denominator closure. Identifier tests exercise all 22 CLI prefixes,
wrong-kind pairs, 10,000 replay-anchor round trips/mutations, BLAKE3 vectors and FIPS SHA-256 known answers
including padding and arbitrary streaming splits. Canonical-codec tests include 4,096 V8 number
oracles, binary64 exponent boundaries, random round trips, malformed input mutations and a fixed
137-byte golden. Tooling and core retain identical float-engine bytes; a shortest-decimal tie
regression protects the content-ID spelling from Rust/ES2015 formatter differences.
Units tests include 90,000 rational oracle cases, 14,070 independent integer rounding cases,
IEEE-754 boundaries, all nine signed rounding laws, exact unit identities, full-width moisture
fractions and conflicting registry definitions. Compile-fail examples enforce typed basis separation
and prevent raw generic arithmetic from bypassing registry admission. Typed-codec regressions
cover every current digest and String identifier wrapper, nested invalid tuple values, all quantity
kinds, exact mantissa extremes, scale preservation, basis ordering and required rounding fields. Run the time tests with
cargo test -p fforest-core time. Gate records and the WP-01 freeze remain separate unfinished work.

Measurement-identity tests cover 100,000 deterministic method/kind/basis pairs, directional and
non-transitive mapping, duplicate preservation and malformed canonical inputs. The direct-library
probe is exercised by `bash e2e/wp01_measurand.sh`: canonical bytes, unequal editions, registered
mapping, unmapped refusal and invalid registration. This supplies library behavior and evidence,
not a completed BD-034 gate or the future units command surface.

Money tests cover the independent §8.4 30/35/60/100-year cent answers, irrational half-year and
continuous discounting, exact perfect roots, all nine signed tie laws, aggregate rounding, basis and
unit mismatches, malformed fraction bytes, bounded work, true range overflow and canonical proof
records. Independent Decimal(precision=100) vectors exercise positive/negative rates and times;
the enclosure path is also compared against exact rational truths at increasing precision.
Run `cargo test -p fforest-core money::` for this scope.

Temporal tests cover 10,000 generated availability/anchor cases and 10,000 vintage partitions,
inclusive availability and period-overlap boundaries, typed refusal tampering, snapshot
identity, and document/principal codecs. `bash e2e/wp01_stamps.sh` drives the same APIs through
a canonical stdin-only probe. Snapshot and DocRef goldens freeze the P-8 byte shapes; a pinned
snapshot ID is a regression fixture, not independent source or witness verification.

BD-042 tests cover distribution parameter and codec boundaries; full-range exact validity checks;
intersection membership versus conjunction; three independently written synthetic card goldens;
changes to every card field changing its digest; directional edition mapping; malformed card
decoding; singleton forms; and invalid month-bit bypasses. The evidence meet table and algebraic
laws are tested in `fforest-claim`. BD-036 tests (`units::logrule::tests`) verify agreement with
`docs/delivery/OPEN-UNIT-1.md` and `docs/delivery/OPEN-UNIT-2.md`, 24-log grid 109 refusals across
all three log-rule families, App. D.11 formula exclusion, labelled import survival, actual lumber
independence, and `e2e/wp01_logrules.sh`. These tests exercise the implemented library scope and do not
constitute a completed BD-042 gate, registered conversion command or empirical validation.

## Split or retirement

At M2 the authz boundary moves to fforest-authz with its contract (§31.4).
