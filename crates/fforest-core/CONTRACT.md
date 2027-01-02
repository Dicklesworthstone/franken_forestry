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
BD-038 now supplies checked civil reporting periods, regional growth years, site days, G-TIME-1
boundary validation for all four calendars, and pure RFC 8536 TZif v2/v3 evaluation over
caller-supplied compiled zone bytes; the mapping between instants and civil dates is never guessed
and no host timezone database or clock is ever read.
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
(transitions and POSIX TZ footer) without reading host files. `TzifZone::local_to_utc` answers
`Single`, `Ambiguous` or `Gap`, never a guessed instant. A site day starts at the first instant at
which local clocks reach the day boundary, so site days partition time even when the clocks are set
back over the boundary. `ZoneRules` binds the parsed bytes to their release and zone name;
`SiteCalendar::{site_day, day_interval}` refuse other rules (`ZoneRulesMismatch`), while
`business_day_of` takes a bare zone and leaves that check to its caller. `CalendarRef::Site` and
`ReportingAtSite` carry the rules, so an aggregate declared as instants is checked against site days
or against a source's periods at the site; the `118` refusal records the enclosing boundaries,
because its text is rebuilt on decode without the rules. `CivilDate::{weekday, day_of_year}` supply pure Gregorian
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
money::post::post_mandated_lines covers lines that a contract or tax pack rounds separately: each line
keeps its own declared rule, site and record, the exact sum is still rounded once by HalfEven, and the
difference is returned as a residual for the caller to post. A line with no declared rule refuses 121.
Money of different bases refuses 115, and the refusal's place names every field that differs.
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

`data_contract::fia_baseline` describes the in-memory previous condition,
plot basis, visit links and publication dates. A binding checks an opaque
pair ID, previous year and digest of the exact ordered S0 row before
returning its previous visit. These inputs have no interchange codec.
They add no fields to FMT-FIAPAIR-1 and grant no exchange permission.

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

### Assurance wire codecs (BD-270, BD-271, BD-449)

`assurance` supplies the pure S0 persisted wire types and canonical P-8 codecs for `FMT-GATE-1`
(`ClaimType`, `Verdict`, `GitObjectId`, `GateRun`, `GateDef`, `parse_gates_toml`, `check_gate_registry`),
`FMT-GATEREC-1` (`GateMeasurementRecord`), `FMT-GATEADD-1` (`GateAddendum`), `FMT-ORACLE-1`
(`OracleCaptureRecord`, `oracle_manifest_digest`, `oracle_inputs_digest`, `oracle_outputs_digest`),
`FMT-CARDPIN-1` (`CardPin`, `CardPinFile`), and `FMT-ADVCASE-1` (`AdversarialCase`, `AdvVerdict`,
`AdvVerdictOutcome`, `FMT_ADVCASE_DOMAIN`, `FMT_ADVCASE_BLOB_DOMAIN`, `FMT_ADVCASE_DOMAIN_SPEC`,
`FMT_ADVCASE_GENERATOR_DOMAIN`, `ADVCASE_FAILURE_MODES`, `ADVCASE_NAMED_REGRESSIONS`,
`is_valid_advcase_key`, `is_valid_advcase_failure_mode`, `advcase_blob_digest`, `advcase_domain_digest`,
`advcase_generator_digest`; BD-735, B3D-WP-08-08, B3D-LEAD-21d), alongside `Canonical` implementations
for `Milestone`, `OracleId`, `NoticeEntry`, `SourceObligation`, and `LicenceSet` (B3D-WP-08-08,
B3D-LEAD-21a).
`registries/units.toml` appends the nine SI-coherent card units (`22..=30`, `si = "1/1"`) for Stress,
Density, Force, EnergyDensity, SpecificHeat, ThermalConductivity, Temperature, InvTemp, and InvTemp2.
S0 holds only wire decoding and hashing; gate revalidation, projections, and oracle capture replay
live in T `fforest-verify::{gates,testpit}`.

### Forecast resolver contracts and P5B refusals (BD-277, BD-281, BD-090, BD-092)

`data_contract::resolver` supplies the pure S0 DTOs and admission checks shared between WP-03
data-lane code, K4 `fforest-verify::forecast`, and S1 `fforest-ledger::forecast_registry`:
`OutcomeVintageRule` (`FirstPublicationHashed`, `FinalRevisionAtHorizon { lag_days }`),
`Cadence` (`periods_per_year`), `ResolverSourceSpec` (strict `expected_lag_days` and `[0, 1]`
`prior_rho` validation), `EvidenceMethod` (all seven §33.4 variants including `Imputation` and
`Simulation`), `NativeSupport`, §33.4 `ProductRecord`, forecast-outcome `OutcomeProductRecord`,
`admits_measured`, `admits_measured_product`, and `admits_measured_outcome` (enforcing `G-DATA-OBS` /
`FFOREST-REF-256`, exit 3).
`data_contract::lane` supplies the remaining §33.4 S0 persisted DTOs (`FMT-DATASRC-1`,
`FMT-CORPUS-1`, `FMT-COVMASK-1`, `FMT-NOTICE-1` types): `NoticeLine`, `NoticeBundle`,
`ProductPolicy`, `Entitlement`, `MvcTier`, `DataSourceRecord` (`unversioned_key`), `SourceRow`,
`MirrorReceipt`, `CoverageMask`, `DataLaneProvenance` (`empty`, `to_envelope_json`),
`ValidationCorpusManifest`, `QuarantineReport`, `EmittedCell`, `EmittedRow`, `IngestLeafResult`,
`TerrainThresholds::validate`, `LicenceJoinError::code` (`REF_276`), `Untrusted<T>` and `Label` P-8
codecs, `encode`/`decode`, `decode_sources_toml`, and `decode_terrain_thresholds_toml`, frozen by 23
P-8 goldens and `SHA256SUMS` under `tests/golden/data_contract/`.
`refusal` completes the entire §33.6 data-lane refusal block (`REF_251`..=`REF_276` except retired
`263`, plus `REF_553` and P3C `REF_410` without `docs` per B3D-FINAL-10), plus deterministic
`refusal::forecast` teaching reconstruction for codes `110`, `221`, `224`, `226`, `228`, `239`, and `270`.

### Protected FIA due-slot registration DTOs (BD-560)

`data_contract::fia_due` (re-exported from `data_contract`; `B3D-WP-08-01`, `B3D-WP-08-78`) owns
`FiaSlot`, `FiaRotationPin`, `FiaSlotOutcome`, and sorted-array codecs `encode_fia_roster`,
`decode_fia_roster`, `encode_fia_outcomes`, `decode_fia_outcomes`, frozen by goldens under
`tests/golden/fia_due/`. S0 holds no ingest secret or `PLOT.CN` derivation; `FiaSlot` and
`FiaSlotOutcome` derive `Ord` ascending by raw `slot` bytes.

### Frozen M0 public API (BD-059)

Pinned toolchain rustdoc JSON listing (`xtask api-listing fforest-core`, B3D-WP-01b-18):

- `api-listing fforest-core sha256:2d5b7255b75cb6a531f20d0ae3dd879e078f891855825afe63bac171f94d2fa6`

```api-listing
const fforest_core::assurance::ADVCASE_FAILURE_MODES const: [&str; 9]
const fforest_core::assurance::ADVCASE_NAMED_REGRESSIONS const: [&str; 5]
const fforest_core::assurance::CROSSINGS_PATH const: &str
const fforest_core::assurance::ClaimType::ALL const: &'static [Self]
const fforest_core::assurance::ClosureId::ALL const: &'static [Self]
const fforest_core::assurance::FMT_ADVCASE_BLOB_DOMAIN const: &str
const fforest_core::assurance::FMT_ADVCASE_DOMAIN const: &str
const fforest_core::assurance::FMT_ADVCASE_DOMAIN_SPEC const: &str
const fforest_core::assurance::FMT_ADVCASE_GENERATOR_DOMAIN const: &str
const fforest_core::assurance::FMT_CARDPIN_DOMAIN const: &str
const fforest_core::assurance::FMT_CARDPIN_FILE_DOMAIN const: &str
const fforest_core::assurance::FMT_GATEADD_DOMAIN const: &str
const fforest_core::assurance::FMT_GATEREC_DOMAIN const: &str
const fforest_core::assurance::FMT_GATE_DOMAIN const: &str
const fforest_core::assurance::FMT_ORACLE_DOMAIN const: &str
const fforest_core::assurance::FMT_ORACLE_INPUTS_DOMAIN const: &str
const fforest_core::assurance::FMT_ORACLE_OUTPUTS_DOMAIN const: &str
const fforest_core::assurance::Verdict::ALL const: &'static [Self]
const fforest_core::assurance::crossings::CROSSINGS_PATH const: &str
const fforest_core::assurance::crossings::ClosureId::ALL const: &'static [Self]
const fforest_core::authz::AllowedUse::ALL const: [Self; 5]
const fforest_core::authz::FMT_RATIFY_DOMAIN const: &str
const fforest_core::authz::FMT_RATIFY_PLAN_LINE_DOMAIN const: &str
const fforest_core::authz::FMT_REALELIG_DOMAIN const: &str
const fforest_core::authz::FMT_REALELIG_SCOPE_DOMAIN const: &str
const fforest_core::authz::eligibility::FMT_REALELIG_DOMAIN const: &str
const fforest_core::authz::eligibility::FMT_REALELIG_SCOPE_DOMAIN const: &str
const fforest_core::authz::m1_subset::FMT_EFFECT_OCCURRENCE_DOMAIN const: &str
const fforest_core::authz::m1_subset::FMT_MANDATE_ID_DOMAIN const: &str
const fforest_core::authz::ratify::FMT_RATIFY_DOMAIN const: &str
const fforest_core::authz::ratify::FMT_RATIFY_PLAN_LINE_DOMAIN const: &str
const fforest_core::canonical::MAX_DEPTH const: usize
const fforest_core::canonical::REFUSAL_CODE const: u16
const fforest_core::card_conventions::CARD_BASIS_UNMAPPED const: u16
const fforest_core::card_conventions::CARD_BASIS_UNMAPPED_EXIT const: i32
const fforest_core::card_conventions::CARD_CONVENTIONS_TOML const: &str
const fforest_core::card_conventions::FIXED_BASES const: [&str; 5]
const fforest_core::cas::CHUNK_SIZE const: usize
const fforest_core::cas::FANOUT const: usize
const fforest_core::cas::HEADER_SIZE const: usize
const fforest_core::cas::LEAF_CONTEXT const: &str
const fforest_core::cas::MAX_LEVEL const: u8
const fforest_core::cas::MAX_NODE_SIZE const: usize
const fforest_core::cas::NODE_CONTEXT const: &str
const fforest_core::data_contract::AllowedUse::ALL const: [Self; 5]
const fforest_core::data_contract::FIA_UNIT_FEET const: fforest_core::units::MeasUnit
const fforest_core::data_contract::FIA_UNIT_INCHES const: fforest_core::units::MeasUnit
const fforest_core::data_contract::FIA_UNIT_METRES const: fforest_core::units::MeasUnit
const fforest_core::data_contract::FIA_UNIT_MM_PER_YEAR const: fforest_core::units::MeasUnit
const fforest_core::data_contract::FIA_UNIT_SQFT_PER_ACRE const: fforest_core::units::MeasUnit
const fforest_core::data_contract::FIA_UNIT_TREES_PER_ACRE const: fforest_core::units::MeasUnit
const fforest_core::data_contract::FMT_DATATOMB_1_DOMAIN const: &str
const fforest_core::data_contract::FMT_FIAPAIR_1_DOMAIN const: &str
const fforest_core::data_contract::PROMOTE_CHECKS const: [&str; 8]
const fforest_core::data_contract::exchange::FMT_DATATOMB_1_DOMAIN const: &str
const fforest_core::data_contract::exchange::PROMOTE_CHECKS const: [&str; 8]
const fforest_core::evidence_outcome::EvidenceOutcome::ALL const: &'static [Self]
const fforest_core::evidence_outcome::KILL_ASSESSMENT_DOMAIN const: &str
const fforest_core::evidence_outcome::SUPPORT_DOMAIN const: &str
const fforest_core::ids::CELL_CLAIM const: fforest_core::ids::LedgerCell
const fforest_core::ids::CELL_EFFECT const: fforest_core::ids::LedgerCell
const fforest_core::ids::CELL_EVID const: fforest_core::ids::LedgerCell
const fforest_core::ids::CELL_FCST const: fforest_core::ids::LedgerCell
const fforest_core::ids::CELL_GYM const: fforest_core::ids::LedgerCell
const fforest_core::ids::CELL_OBL const: fforest_core::ids::LedgerCell
const fforest_core::ids::CELL_PLAN const: fforest_core::ids::LedgerCell
const fforest_core::ids::CELL_QUAR const: fforest_core::ids::LedgerCell
const fforest_core::ids::Milestone::ALL const: &'static [Self]
const fforest_core::kernelctl::WorkBudget::ZERO const: Self
const fforest_core::lift::det::ASIN_ULP_BUDGET const: u64
const fforest_core::lift::det::ATAN_ULP_BUDGET const: u64
const fforest_core::lift::det::COS_ULP_BUDGET const: u64
const fforest_core::lift::det::ERFC_ULP_BUDGET const: u64
const fforest_core::lift::det::ERF_ULP_BUDGET const: u64
const fforest_core::lift::det::EXPM1_ULP_BUDGET const: u64
const fforest_core::lift::det::EXP_ULP_BUDGET const: u64
const fforest_core::lift::det::HYPOT_ULP_BUDGET const: u64
const fforest_core::lift::det::LN_ULP_BUDGET const: u64
const fforest_core::lift::det::SIN_LARGE_ULP_BUDGET const: u64
const fforest_core::lift::det::SIN_ULP_BUDGET const: u64
const fforest_core::lift::det::TANH_ULP_BUDGET const: u64
const fforest_core::lift::det::TAN_ULP_BUDGET const: u64
const fforest_core::lift::det::TRIG_DOMAIN const: f64
const fforest_core::lift::qmc::MAX_SOBOL_DIM const: usize
const fforest_core::money::RoundingRule::ALL const: &'static [Self]
const fforest_core::money::fa_laws::FA_PIN_REVISION const: &str
const fforest_core::money::fa_laws::FA_PIN_STATUS const: &str
const fforest_core::money::wide::DEFAULT_WORK_LIMIT const: u64
const fforest_core::money::wide::MAX_LIMBS const: usize
const fforest_core::refusal::OWNED_CODES const: &[u16]
const fforest_core::refusal::REF_101 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_102 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_103 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_104 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_105 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_106 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_107 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_108 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_109 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_110 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_111 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_113 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_114 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_115 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_116 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_117 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_118 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_119 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_120 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_121 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_122 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_123 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_130 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_131 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_132 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_134 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_135 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_136 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_138 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_139 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_140 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_141 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_142 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_143 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_144 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_145 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_146 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_147 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_157 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_158 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_159 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_160 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_161 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_165 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_167 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_210 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_211 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_212 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_213 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_214 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_215 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_216 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_217 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_218 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_219 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_220 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_221 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_222 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_223 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_224 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_225 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_226 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_228 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_229 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_230 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_231 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_232 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_233 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_234 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_235 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_236 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_237 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_238 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_239 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_240 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_241 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_242 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_243 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_244 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_245 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_246 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_247 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_248 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_251 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_252 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_253 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_254 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_255 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_256 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_257 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_258 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_259 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_260 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_261 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_262 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_264 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_265 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_266 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_267 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_268 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_269 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_270 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_271 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_272 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_273 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_274 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_275 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_276 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_304 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_308 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_314 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_316 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_319 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_322 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_323 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_325 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_329 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_330 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_410 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_490 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_491 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_492 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_526 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_527 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_529 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_530 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_531 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_532 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_533 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_537 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_538 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_539 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_553 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_613 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_618 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_620 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_621 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_625 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_626 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_627 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_629 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_700 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_701 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_702 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_703 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_704 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_706 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_708 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_709 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_710 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_711 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_712 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_714 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_715 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_717 const: fforest_core::refusal::RefusalCode
const fforest_core::refusal::REF_718 const: fforest_core::refusal::RefusalCode
const fforest_core::registry::EXIT_CODE const: i32
const fforest_core::registry::REFUSAL_CODE const: u16
const fforest_core::time::ForestTime::EPOCH const: Self
const fforest_core::time::ForestTime::MAX const: Self
const fforest_core::time::ForestTime::MIN const: Self
const fforest_core::time::L const: u64
const fforest_core::time::MICROS_PER_DAY const: u64
const fforest_core::time::SeasonMask::ALL_YEAR const: Self
const fforest_core::time::YearFraction::ONE const: Self
const fforest_core::time::YearFraction::ZERO const: Self
const fforest_core::units::Dim::KIND const: fforest_core::units::QuantityKind
const fforest_core::units::FamilyKind::ALL const: [Self; 5]
const fforest_core::units::LogRule::FAMILY const: &'static str
const fforest_core::units::QuantityKind::ALL const: &'static [Self]
const fforest_core::units::Ratio::ONE const: Self
const fforest_core::units::Ratio::ZERO const: Self
enum fforest_core::assurance::AdvVerdictOutcome enum { Pass, Counterexample, InvalidMechanism }
enum fforest_core::assurance::ClaimType enum { Discipline, Security, Parity, KnownAnswer, RobustValue, Reconciliation, Performance }
enum fforest_core::assurance::ClosureId enum { Main, Ingest, WorkerFsim, Mcp, ExternalFa, Experimental }
enum fforest_core::assurance::GitObjectId enum { Sha1([u8; 20]), Sha256([u8; 32]) }
enum fforest_core::assurance::Verdict enum { Pass, Fail, Indeterminate, Pending, NotApplicable }
enum fforest_core::assurance::crossings::ClosureId enum { Main, Ingest, WorkerFsim, Mcp, ExternalFa, Experimental }
enum fforest_core::authz::AllowedUse enum { Ingest, Fit, Derive, PublicRelease, RawRedistribute }
enum fforest_core::authz::BanReason enum { PaidProprietarySeries, TmsRepublishedExtension, ExchangeMarketDataNoLic, ShareAlikeDatabaseTaint, NonCommercialPlatformTos, RestrictedProvincialLicence }
enum fforest_core::authz::BasketSide enum { Buy, Sell }
enum fforest_core::authz::EligibilitySubject enum { Snapshot(fforest_core::ids::Digest32), Claim(fforest_core::ids::ClaimId), TrialIntent(fforest_core::ids::Digest32) }
enum fforest_core::authz::EligibilityVerdict enum { Eligible, Denied(fforest_core::refusal::RefusalCode) }
enum fforest_core::authz::IsolationBoundary enum { SubprocessOnly, FactsOnlyNoRawExport, OracleLaneTransferred }
enum fforest_core::authz::LabelTier enum { Public, Internal, Venture, Mnpi }
enum fforest_core::authz::LicenceJoinError enum { ConflictingObligation { source_id: alloc::string::String } }
enum fforest_core::authz::LicenceTier enum { T1PublicDomain, T2OpenAttribution { licence_id: alloc::string::String, required_notice: alloc::string::String, change_note_required: bool }, T3IsolatedOrFactsOnly { boundary: fforest_core::data_contract::IsolationBoundary, max_verbatim_bytes: usize }, T4Banned { reason: fforest_core::data_contract::BanReason } }
enum fforest_core::authz::LicenceTierKey enum { T1, T2, T3, T4 }
enum fforest_core::authz::PossessionMode enum { Custodial, ReferenceOnly { hash: fforest_core::ids::Digest32, locator: alloc::string::String } }
enum fforest_core::authz::RealEligibility enum { RealSourceData, RealOutcomeClaim, RealAction }
enum fforest_core::authz::StatutoryFlag enum { FiaTpoProtected, ParcelPiiStripped, RealEntityAnalog }
enum fforest_core::authz::WorldKind enum { Sim { world: fforest_core::ids::WorldId, truth: fforest_core::ids::context::TruthCommitment }, Replay { as_of: fforest_core::ids::context::AnchorRef }, Shadow { tenant: fforest_core::ids::TenantId }, Real { tenant: fforest_core::ids::TenantId } }
enum fforest_core::authz::eligibility::EligibilitySubject enum { Snapshot(fforest_core::ids::Digest32), Claim(fforest_core::ids::ClaimId), TrialIntent(fforest_core::ids::Digest32) }
enum fforest_core::authz::eligibility::EligibilityVerdict enum { Eligible, Denied(fforest_core::refusal::RefusalCode) }
enum fforest_core::authz::eligibility::RealEligibility enum { RealSourceData, RealOutcomeClaim, RealAction }
enum fforest_core::authz::m1_subset::EffectState enum { Prepared, Reserved, Released, Committed, DispatchClaimed, Acknowledged, Unknown, Reconciled(fforest_core::authz::m1_subset::SendOutcome), Revoked }
enum fforest_core::authz::m1_subset::SendOutcome enum { ConfirmedSent, ConfirmedNotSent }
enum fforest_core::canonical::Value enum { Null, Bool(bool), Int(i128), BigInt(i128), BigUInt(u128), Float(f64), Str(alloc::string::String), Array(alloc::vec::Vec<fforest_core::canonical::Value>), Object(alloc::vec::Vec<(alloc::string::String, fforest_core::canonical::Value)>) }
enum fforest_core::card_conventions::RegistryError enum { Subset(fforest_core::registry::SubsetViolation), Malformed { row: core::option::Option<usize>, reason: alloc::string::String } }
enum fforest_core::cas::CasError enum { Node(&'static str), LeafLength(usize), NonFinalShortLeaf, DigestMismatch { expected: fforest_core::ids::Digest32, actual: fforest_core::ids::Digest32 }, LengthMismatch { expected: u64, actual: u64 }, LengthOverflow }
enum fforest_core::cas::VerifyError enum<E> { Integrity(fforest_core::cas::CasError), Load(E), PayloadLimit { len: u64, limit: u64 } }
enum fforest_core::claim::Track enum { Qualified, UnqualifiedResearch }
enum fforest_core::claim::track::Track enum { Qualified, UnqualifiedResearch }
enum fforest_core::data_contract::AllowedUse enum { Ingest, Fit, Derive, PublicRelease, RawRedistribute }
enum fforest_core::data_contract::BanReason enum { PaidProprietarySeries, TmsRepublishedExtension, ExchangeMarketDataNoLic, ShareAlikeDatabaseTaint, NonCommercialPlatformTos, RestrictedProvincialLicence }
enum fforest_core::data_contract::Cadence enum { Monthly, Bimonthly, Quarterly, Annual }
enum fforest_core::data_contract::CaptureMechanism enum { FixedStumpage, DeliveredSale, CompetitiveBid, QualityRevelation, ContingentIndex, SharingContract, MillPartnership, Integration }
enum fforest_core::data_contract::CaptureParty enum { Landowner, Logger, Hauler, Mill, Buyer }
enum fforest_core::data_contract::CensoringRecord enum { Uncensored, IntervalDetected { lo_y: fforest_core::units::ratio::Ratio, hi_y: fforest_core::units::ratio::Ratio }, TimedRemoval { removal_y: fforest_core::units::ratio::Ratio }, UntimedRemoval, MissingStatus }
enum fforest_core::data_contract::DbhProtocol enum { FiaBreastHeight4_5Ft, BcBreastHeight1_3m, RootCollar, ExceptionalHeight { height_m: fforest_core::units::qty::QtyValue } }
enum fforest_core::data_contract::EmittedCell enum { Qty(core::option::Option<fforest_core::units::exact::ExactQty>), Id(alloc::string::String), Time(alloc::string::String), Text(fforest_core::data_contract::Untrusted<alloc::string::String>), Real(u64), Bytes(alloc::vec::Vec<u8>) }
enum fforest_core::data_contract::EvalType enum { ExpCurr, ExpGrow, ExpMort, ExpRemv }
enum fforest_core::data_contract::EvidenceMethod enum { DirectMeasurement, SensorRetrieval, DesignBasedEstimate, ModelBasedEstimate, Imputation, AdministrativeReport, Simulation }
enum fforest_core::data_contract::ExportKind enum { RawBytes, Facts }
enum fforest_core::data_contract::FiaTreeStatus enum { Survivor, Dead, Removed, Unmatched, Ingrowth }
enum fforest_core::data_contract::HazardShift enum { HeavierFireSizeTail { xi_delta: fforest_core::units::ratio::Ratio }, TrendFamily { k: fforest_core::units::ratio::Ratio }, CrossRegionCorrelation { rho: fforest_core::units::ratio::Ratio }, SalvageMarketShock { price_drop: fforest_core::units::ratio::Ratio, lag: fforest_core::time::Days }, SurveyCollapse { q_scale: fforest_core::units::ratio::Ratio }, IndependentDraws }
enum fforest_core::data_contract::IncomeClass enum { Recurring, Optional, FiniteMonetization }
enum fforest_core::data_contract::IsolationBoundary enum { SubprocessOnly, FactsOnlyNoRawExport, OracleLaneTransferred }
enum fforest_core::data_contract::LicenceJoinError enum { ConflictingObligation { source_id: alloc::string::String } }
enum fforest_core::data_contract::LicenceTier enum { T1PublicDomain, T2OpenAttribution { licence_id: alloc::string::String, required_notice: alloc::string::String, change_note_required: bool }, T3IsolatedOrFactsOnly { boundary: fforest_core::data_contract::IsolationBoundary, max_verbatim_bytes: usize }, T4Banned { reason: fforest_core::data_contract::BanReason } }
enum fforest_core::data_contract::LicenceTierKey enum { T1, T2, T3, T4 }
enum fforest_core::data_contract::MandateKind enum { Reit, Timo, Family, Crown, Asset }
enum fforest_core::data_contract::MillEventKind enum { Open, Close, Curtail, Resume }
enum fforest_core::data_contract::MillEventRevision enum { Announced, Revised, Canceled, Restated }
enum fforest_core::data_contract::MillJurisdiction enum { Us([u8; 2]), Canada([u8; 2]) }
enum fforest_core::data_contract::MvcTier enum { Mvc0Wedge, Mvc1DualRegion, Mvc2PrivateMetrology }
enum fforest_core::data_contract::ObjectiveAmount enum { Currency(fforest_core::money::amount::Money), RatioVal(fforest_core::units::ratio::Ratio) }
enum fforest_core::data_contract::ObjectiveDenominator enum { AggregateEquity, InitialCohortShare { ref_shares: fforest_core::units::exact::ExactQty, split_factor: fforest_core::units::ratio::Ratio }, PerAcre { acres: fforest_core::units::exact::ExactQty }, ReturnRatio }
enum fforest_core::data_contract::OutcomeVintageRule enum { FirstPublicationHashed, FinalRevisionAtHorizon { lag_days: u32 } }
enum fforest_core::data_contract::ProductPolicy enum { PublicCore, TenantOverlay { tenant: alloc::string::String } }
enum fforest_core::data_contract::QoeFindingKind enum { Diagnostic, Misclassification, PolicyBreach, ModelUnknown, EvidenceFailure }
enum fforest_core::data_contract::RightKind enum { Timber, Carbon, Easement, Hbu, Recreation, Hunting, Mineral, Water, Mitigation, Solar, Wind, TowerUtility }
enum fforest_core::data_contract::RiskPreference enum { MinimaxVsStatusQuo, WeightedFamily { weights: fforest_core::ids::WeightsDigest, grant: fforest_core::ids::Digest32 } }
enum fforest_core::data_contract::RowState enum { Emitted, Redacted, NotObservable }
enum fforest_core::data_contract::TombstoneCause enum { ExcludedTerms, ProtectedLinkage }
enum fforest_core::data_contract::TombstoneTarget enum { Source(alloc::string::String), Entry { format_id: alloc::string::String, digest: fforest_core::ids::Digest32 } }
enum fforest_core::data_contract::ValuationBasis enum { BookHistoricalCost, ManagementEconomicValue, TaxTimberBasis, ReplacementCost, NetRealizableValue }
enum fforest_core::data_contract::exchange::MillEventKind enum { Open, Close, Curtail, Resume }
enum fforest_core::data_contract::exchange::MillEventRevision enum { Announced, Revised, Canceled, Restated }
enum fforest_core::data_contract::exchange::MillJurisdiction enum { Us([u8; 2]), Canada([u8; 2]) }
enum fforest_core::data_contract::exchange::TombstoneCause enum { ExcludedTerms, ProtectedLinkage }
enum fforest_core::data_contract::exchange::TombstoneTarget enum { Source(alloc::string::String), Entry { format_id: alloc::string::String, digest: fforest_core::ids::Digest32 } }
enum fforest_core::data_contract::fia_baseline::PlotBasis enum { Microplot, Subplot, Macroplot }
enum fforest_core::data_contract::licence_check::ExportKind enum { RawBytes, Facts }
enum fforest_core::data_contract::resolver::Cadence enum { Monthly, Bimonthly, Quarterly, Annual }
enum fforest_core::data_contract::resolver::EvidenceMethod enum { DirectMeasurement, SensorRetrieval, DesignBasedEstimate, ModelBasedEstimate, Imputation, AdministrativeReport, Simulation }
enum fforest_core::data_contract::resolver::OutcomeVintageRule enum { FirstPublicationHashed, FinalRevisionAtHorizon { lag_days: u32 } }
enum fforest_core::evidence_outcome::EvidenceOutcome enum { ConfirmedUseful, ConfirmedHarmful, PracticallyEquivalent, InsufficientEvidence, BlockedByData, InvalidMechanism }
enum fforest_core::ids::AnchorError enum { Duplicate { cell: u16 }, OutOfOrder { at_row: usize }, ReservedCell0, UnlistedCell { n: u16 }, Short { need: usize, have: usize }, Trailing { extra: usize }, CountMismatch }
enum fforest_core::ids::DocRef enum { Stored { cas: fforest_core::ids::Digest32, locator: fforest_core::ids::Url, licence: fforest_core::data_contract::LicenceTier }, ReferenceOnly { sha256: fforest_core::ids::Sha256, locator: fforest_core::ids::Url, licence: fforest_core::data_contract::LicenceTier } }
enum fforest_core::ids::FootprintGranularity enum { ExactFaces { faces: fforest_core::ids::Digest32 }, ConservativeEnvelope { faces: fforest_core::ids::Digest32, area_slack_cm2: u64 } }
enum fforest_core::ids::IdError enum { WrongKind { expected: alloc::string::String, got: alloc::string::String }, BadGrammar { kind: alloc::string::String }, UnknownPrefix, Ambiguous { matches: usize }, TooShort { digits: usize }, NotFound }
enum fforest_core::ids::IdGrammar enum { Hex, Key, Slug, Uint }
enum fforest_core::ids::IdStorage enum { Digest, Utf8, U32 }
enum fforest_core::ids::Milestone enum { M0, M1, M2, M3, M4 }
enum fforest_core::ids::OracleId enum { Tool { row: alloc::string::String }, Published { source: fforest_core::ids::SourceId } }
enum fforest_core::ids::Principal enum { Model { id: fforest_core::ids::ModelId, version: fforest_core::ids::SemVer }, Agent { program: alloc::string::String, model: alloc::string::String, version: alloc::string::String, session: fforest_core::ids::SessionId }, Human { person: fforest_core::ids::PersonId, role: fforest_core::ids::RoleId }, Reference { institution: fforest_core::ids::InstitutionId, series: fforest_core::ids::SeriesId }, Baseline { id: fforest_core::ids::BaselineId } }
enum fforest_core::ids::WorldKind enum { Sim { world: fforest_core::ids::WorldId, truth: fforest_core::ids::context::TruthCommitment }, Replay { as_of: fforest_core::ids::context::AnchorRef }, Shadow { tenant: fforest_core::ids::TenantId }, Real { tenant: fforest_core::ids::TenantId } }
enum fforest_core::kernelctl::DeterminismClass enum { Exact, BitwisePortable, DeterministicPerIsa, ThreadVariant }
enum fforest_core::kernelctl::KernelStop enum { Refused(fforest_core::refusal::Refusal), Cancelled { at_step: u64 }, BudgetExhausted { at_step: u64 } }
enum fforest_core::kernelctl::MathPath enum { Det, Isa }
enum fforest_core::money::Compounding enum { Annual, Continuous }
enum fforest_core::money::DayCount enum { Act365Fixed, Act360, Act366, ActAct, Thirty360 }
enum fforest_core::money::DiscountBounds enum { Exact(alloc::vec::Vec<u8>), Outward { lo: alloc::vec::Vec<u8>, hi: alloc::vec::Vec<u8> } }
enum fforest_core::money::Financing enum { Unlevered, Levered }
enum fforest_core::money::PriceLevel enum { Nominal, Real { base: fforest_core::time::ForestTime, deflator: fforest_core::ids::SourceId } }
enum fforest_core::money::RateSource enum { OwnerHurdle, Market, RefClass(fforest_core::ids::RefClassId), Assumed }
enum fforest_core::money::RoundingInput enum { F64Bits(u64), Exact(fforest_core::units::exact::ExactQty), Fraction(alloc::vec::Vec<u8>) }
enum fforest_core::money::RoundingRule enum { HalfUp = 1, HalfDown = 2, HalfEven = 3, HalfAwayFromZero = 4, HalfTowardZero = 5, Ceiling = 6, Floor = 7, TowardZero = 8, AwayFromZero = 9 }
enum fforest_core::money::TaxBasis enum { PreTax, AfterTax { entity: alloc::string::String, regime: fforest_core::units::RuleEditionId } }
enum fforest_core::money::discount::Compounding enum { Annual, Continuous }
enum fforest_core::money::discount::DiscountBounds enum { Exact(alloc::vec::Vec<u8>), Outward { lo: alloc::vec::Vec<u8>, hi: alloc::vec::Vec<u8> } }
enum fforest_core::money::discount::RateSource enum { OwnerHurdle, Market, RefClass(fforest_core::ids::RefClassId), Assumed }
enum fforest_core::money::post::PostingError enum { DuplicateLegId { leg: fforest_core::money::post::LegId }, Money(fforest_core::money::MoneyError) }
enum fforest_core::money::wide::WideError enum { WorkLimit { limit: u64, used: u64 }, InvalidWorkLimit, LimbLimit, InvalidEncoding, DivisionByZero, OutOfRange }
enum fforest_core::rand::DrawIdentityError enum { TooLong { field: &'static str } }
enum fforest_core::rand::DrawLink enum { None, Event(fforest_core::ids::Digest32), Occurrence(fforest_core::ids::Digest32) }
enum fforest_core::refusal::ConservationKind enum { Mass, Volume, RollForward, Coverage }
enum fforest_core::refusal::InputNeed enum { Arg { name: fforest_core::refusal::ArgName, kind: core::option::Option<fforest_core::refusal::IdPrefix> }, Role { role: fforest_core::ids::RoleId, verb: fforest_core::ids::VerbId } }
enum fforest_core::refusal::Milestone enum { M0, M1, M2, M3, M4 }
enum fforest_core::refusal::VerbKind enum { Read, Explain, Plan, Prepare, Execute, Commit, Admin }
enum fforest_core::registry::Construct enum { InlineTable, MultilineString, DateLiteral, Inf, Nan, QuotedKey, DigitSeparator, NonDecimalInteger, LeadingPlus, DuplicateKey, DuplicateTable, ArrayTableCollision, InvalidUtf8, Other(alloc::string::String) }
enum fforest_core::registry::Value enum { Str(alloc::string::String), Int(i64), Float(f64), Bool(bool), Array(alloc::vec::Vec<fforest_core::registry::Value>), Table(fforest_core::registry::Table) }
enum fforest_core::snapshot::DocRef enum { Stored { cas: fforest_core::ids::Digest32, locator: fforest_core::ids::Url, licence: fforest_core::data_contract::LicenceTier }, ReferenceOnly { sha256: fforest_core::ids::Sha256, locator: fforest_core::ids::Url, licence: fforest_core::data_contract::LicenceTier } }
enum fforest_core::time::AggregatePeriod enum { Instants(fforest_core::time::TimeInterval), Dates { start: fforest_core::time::CivilDate, end: fforest_core::time::CivilDate } }
enum fforest_core::time::CalendarRef enum<'a> { Site(&'a fforest_core::time::calendar::SiteCalendar, &'a fforest_core::time::calendar::site::ZoneRules), Reporting(&'a fforest_core::time::calendar::ReportingCalendar), Growth(&'a fforest_core::time::calendar::GrowthCalendar), ReportingAtSite(&'a fforest_core::time::calendar::ReportingCalendar, &'a fforest_core::time::calendar::SiteCalendar, &'a fforest_core::time::calendar::site::ZoneRules) }
enum fforest_core::time::DayCount enum { Act365Fixed, Act360, Act366, ActAct, Thirty360 }
enum fforest_core::time::DayCountError enum { SubDayNotSupported { convention: fforest_core::time::day_count::DayCount }, Time(fforest_core::time::TimeError) }
enum fforest_core::time::LocalInstant enum { Single(fforest_core::time::ForestTime), Ambiguous { first: fforest_core::time::ForestTime, last: fforest_core::time::ForestTime }, Gap { next: fforest_core::time::ForestTime } }
enum fforest_core::time::PeriodKind enum { Month(u8), Quarter(u8), Year }
enum fforest_core::time::PeriodRule enum { Monthly, Bimonthly, Quarterly, Annual, Custom(alloc::vec::Vec<(fforest_core::time::calendar::DayOfYear, fforest_core::time::calendar::DayOfYear)>) }
enum fforest_core::time::SubMicroSide enum { Registration, Witness, Availability, ValidStart }
enum fforest_core::time::TimeError enum { EmptyInterval, InvertedInterval, InvalidDate { year: i32, month: u8, day: u8 }, InvalidPeriod, BadDayOfYear { month: u8, day: u8 }, CustomPeriodsDoNotTile, InvalidCalendar, InvalidTzif, ZoneRulesMismatch, CalendarBoundaryMismatch, DayOffsetOutOfRange { secs: u32 }, DenominatorOutsideL { den: u64 }, InvalidTimestamp, NonCanonicalInteger, NonCanonicalFraction, Overflow }
enum fforest_core::time::TimeSource enum { HostClock, Witness, Publisher, Mirror }
enum fforest_core::time::YearBasis enum { D360, D365, D366 }
enum fforest_core::time::calendar::AggregatePeriod enum { Instants(fforest_core::time::TimeInterval), Dates { start: fforest_core::time::CivilDate, end: fforest_core::time::CivilDate } }
enum fforest_core::time::calendar::CalendarRef enum<'a> { Site(&'a fforest_core::time::calendar::SiteCalendar, &'a fforest_core::time::calendar::site::ZoneRules), Reporting(&'a fforest_core::time::calendar::ReportingCalendar), Growth(&'a fforest_core::time::calendar::GrowthCalendar), ReportingAtSite(&'a fforest_core::time::calendar::ReportingCalendar, &'a fforest_core::time::calendar::SiteCalendar, &'a fforest_core::time::calendar::site::ZoneRules) }
enum fforest_core::time::calendar::PeriodRule enum { Monthly, Bimonthly, Quarterly, Annual, Custom(alloc::vec::Vec<(fforest_core::time::calendar::DayOfYear, fforest_core::time::calendar::DayOfYear)>) }
enum fforest_core::time::tzif::LocalInstant enum { Single(fforest_core::time::ForestTime), Ambiguous { first: fforest_core::time::ForestTime, last: fforest_core::time::ForestTime }, Gap { next: fforest_core::time::ForestTime } }
enum fforest_core::units::AxisBound enum { Range { lo: fforest_core::units::exact::ExactQty, hi: fforest_core::units::exact::ExactQty }, Codes(alloc::collections::btree::set::BTreeSet<fforest_core::ids::CodeId>) }
enum fforest_core::units::AxisFailureKind enum { Missing, Outside }
enum fforest_core::units::AxisKey enum { Measurand(fforest_core::units::measurand::MeasurandId), Code(fforest_core::ids::CodeClassId) }
enum fforest_core::units::AxisValue enum { Quantity(fforest_core::units::exact::ExactQty), Code(fforest_core::ids::CodeId) }
enum fforest_core::units::BasisTag enum { Green, OvenDry, AtMoisture, WetBasis, DryBasis, SgBasic, SgAtMoisture, SgOvenDryVolume, InsideBark, OutsideBark, Solid, Stacked, Merch(fforest_core::units::MerchSpecId), Rule(fforest_core::units::RuleEditionId) }
enum fforest_core::units::BoardFeetError enum { Refused(fforest_core::refusal::Refusal), Numeric(fforest_core::units::UnitsError), Canonical(fforest_core::canonical::Error) }
enum fforest_core::units::BoxError enum { DuplicateAxis { axis: fforest_core::units::validity::AxisKey }, InvalidAxis { axis: fforest_core::units::validity::AxisKey }, KindMismatch { axis: fforest_core::units::validity::AxisKey }, UnitMismatch { axis: fforest_core::units::validity::AxisKey }, InvertedRange { axis: fforest_core::units::validity::AxisKey }, EmptyCodes { axis: fforest_core::units::validity::AxisKey }, InvalidCode { axis: fforest_core::units::validity::AxisKey, code: fforest_core::ids::CodeId } }
enum fforest_core::units::CardApplyError enum { Refused(fforest_core::refusal::Refusal), Arithmetic(fforest_core::money::wide::WideError), Quantity(fforest_core::units::UnitsError) }
enum fforest_core::units::CardError enum { EmptyBox, EmptyForm, NotAscending { at: usize }, DuplicateInput { at: usize }, NonFinite { at: usize }, MixedUnits { at: usize }, InvertedDiameter, BadDispersion(fforest_core::units::evidence::DistSpecError), InvalidData(fforest_core::canonical::Error) }
enum fforest_core::units::CardForm enum { Constant(fforest_core::units::exact::ExactQty), Table(alloc::vec::Vec<(fforest_core::units::exact::ExactQty, fforest_core::units::exact::ExactQty)>), Curve { knots: alloc::vec::Vec<(f64, f64)> } }
enum fforest_core::units::Color enum { Verified { enclosure: fforest_core::units::Interval<fforest_core::units::exact::ExactQty> }, Validated { regime: fforest_core::units::validity::ValidityBox, dataset: fforest_core::ids::Digest32 }, Estimated { estimator: fforest_core::ids::EstimatorId, dispersion: core::option::Option<fforest_core::units::evidence::DistSpec> } }
enum fforest_core::units::DecayLaw enum { StepAfterSeasons(u8), LinearToZero(fforest_core::time::Days) }
enum fforest_core::units::DimensionBasis enum { Actual, Nominal { thickness: fforest_core::units::exact::ExactQty, width: fforest_core::units::exact::ExactQty, sale_rule: fforest_core::units::RuleEditionId } }
enum fforest_core::units::DistSpec enum { Normal { mu: f64, sd: f64 }, LogNormal { mu: f64, sigma: f64 }, Gamma { k: f64, theta: f64 }, Beta { a: f64, b: f64 }, StudentT { mu: f64, s: f64, nu: f64 }, Uniform { lo: f64, hi: f64 }, Dirac { at: fforest_core::units::exact::ExactQty, basis: fforest_core::ids::Digest32 }, Bernoulli { p: fforest_core::units::ratio::Ratio } }
enum fforest_core::units::DistSpecError enum { NonFinite { field: &'static str }, NegativeScale { field: &'static str }, NonPositiveShape { field: &'static str }, UniformInverted, BernoulliOutOfRange }
enum fforest_core::units::EditionMix enum { Same, Mapped(fforest_core::ids::CardRef), NotEditionOnly }
enum fforest_core::units::EvidenceClass enum { Measured, Derived, ModelledCalibrated, ModelledUncalibrated, Transferred { aoa: fforest_core::ids::AoaId }, Elicited, Assumed, Assertion }
enum fforest_core::units::FamilyKind enum { World, Contract, Counterfactual, PopulationEffect, ModelContrast }
enum fforest_core::units::FlipBound enum { Unbounded, Bounded { ceiling: fforest_core::units::exact::ExactQty, source: fforest_core::snapshot::DocRef }, Joint { proof: fforest_core::ids::Digest32 } }
enum fforest_core::units::ImportedQty enum { Registered(fforest_core::units::qty::QtyValue), Unregistered(fforest_core::units::import::Unregistered) }
enum fforest_core::units::Known enum<T> { Is(T), Unknown(fforest_core::units::known::UnknownWhy) }
enum fforest_core::units::MassBasis enum { Green, OvenDry, AtMoisture { mc: fforest_core::ids::ClaimId } }
enum fforest_core::units::MissingDecl enum { Unit, Basis, Support, Zone, Rule }
enum fforest_core::units::MoistureBasis enum { WetBasis, DryBasis }
enum fforest_core::units::ProductClass enum { Sawlog, ChipNSaw, Panelwood, Pulpwood, Pelletwood, Biomass }
enum fforest_core::units::QuantityKind enum { Mass, Volume, Area, Length, Density, Moisture, Energy, Price, Rate, Count, LogScaleBoardFeet, LumberBoardFeet, Carbon, Stress, Force, EnergyDensity, SpecificHeat, ThermalConductivity, Temperature, InvTemp, InvTemp2, Time, HeatFlux, Diffusivity, SpecificEnergy, MolarEnergy, InvTime, Speed, Dimensionless }
enum fforest_core::units::RendererStatus enum { Pinned { sha256: fforest_core::ids::Sha256 }, Unpinned }
enum fforest_core::units::SgBasis enum { Basic, AtMoisture { mc: fforest_core::units::ratio::Ratio }, OvenDryVolume }
enum fforest_core::units::UnitsError enum { ZeroDenominator, Overflow, NonCanonicalRatio, NonFinite, InvalidInterval, BasisMismatch, LogRuleMix, UndeclaredUnitOrBasis, UnregisteredConversion, InvalidBasisTag, Domain(&'static str), UndeclaredRounding }
enum fforest_core::units::UnknownWhy enum { NoEvidence, NoCrosswalkRow, OutsideMirror, Unrecorded }
enum fforest_core::units::VolumeKind enum { Solid, Stacked }
enum fforest_core::units::logrule::RendererStatus enum { Pinned { sha256: fforest_core::ids::Sha256 }, Unpinned }
fn fforest_core::assurance::AdvVerdict::blob_digest fn(&self) -> core::result::Result<fforest_core::ids::Digest32, fforest_core::canonical::Error>
fn fforest_core::assurance::AdvVerdict::from_p8 fn(bytes: &[u8]) -> core::result::Result<Self, fforest_core::canonical::Error>
fn fforest_core::assurance::AdvVerdict::to_p8 fn(&self) -> core::result::Result<alloc::vec::Vec<u8>, fforest_core::canonical::Error>
fn fforest_core::assurance::AdvVerdictOutcome::as_str const fn(self) -> &'static str
fn fforest_core::assurance::AdvVerdictOutcome::from_name fn(s: &str) -> core::option::Option<Self>
fn fforest_core::assurance::AdversarialCase::from_p8 fn(bytes: &[u8]) -> core::result::Result<Self, fforest_core::canonical::Error>
fn fforest_core::assurance::AdversarialCase::id fn(&self) -> core::result::Result<fforest_core::ids::Digest32, fforest_core::canonical::Error>
fn fforest_core::assurance::AdversarialCase::id_of_bytes fn(bytes: &[u8]) -> fforest_core::ids::Digest32
fn fforest_core::assurance::AdversarialCase::to_p8 fn(&self) -> core::result::Result<alloc::vec::Vec<u8>, fforest_core::canonical::Error>
fn fforest_core::assurance::CardPin::digest fn(&self) -> core::result::Result<fforest_core::ids::Digest32, fforest_core::canonical::Error>
fn fforest_core::assurance::CardPin::digest_of_bytes fn(bytes: &[u8]) -> fforest_core::ids::Digest32
fn fforest_core::assurance::CardPin::from_p8 fn(bytes: &[u8]) -> core::result::Result<Self, fforest_core::canonical::Error>
fn fforest_core::assurance::CardPin::to_p8 fn(&self) -> core::result::Result<alloc::vec::Vec<u8>, fforest_core::canonical::Error>
fn fforest_core::assurance::CardPinFile::file_digest fn(raw_bytes: &[u8]) -> fforest_core::ids::Digest32
fn fforest_core::assurance::ClaimType::as_str const fn(self) -> &'static str
fn fforest_core::assurance::ClosureId::as_str const fn(self) -> &'static str
fn fforest_core::assurance::ClosureId::parse fn(raw: &str) -> core::option::Option<Self>
fn fforest_core::assurance::GateAddendum::digest fn(&self) -> core::result::Result<fforest_core::ids::Digest32, fforest_core::canonical::Error>
fn fforest_core::assurance::GateAddendum::digest_of_bytes fn(bytes: &[u8]) -> fforest_core::ids::Digest32
fn fforest_core::assurance::GateAddendum::from_p8 fn(bytes: &[u8]) -> core::result::Result<Self, fforest_core::canonical::Error>
fn fforest_core::assurance::GateAddendum::to_p8 fn(&self) -> core::result::Result<alloc::vec::Vec<u8>, fforest_core::canonical::Error>
fn fforest_core::assurance::GateDef::definition_digest fn(&self) -> core::result::Result<fforest_core::ids::Digest32, fforest_core::canonical::Error>
fn fforest_core::assurance::GateDef::from_p8 fn(bytes: &[u8]) -> core::result::Result<Self, fforest_core::canonical::Error>
fn fforest_core::assurance::GateDef::to_p8 fn(&self) -> core::result::Result<alloc::vec::Vec<u8>, fforest_core::canonical::Error>
fn fforest_core::assurance::GateMeasurementRecord::from_p8 fn(bytes: &[u8]) -> core::result::Result<Self, fforest_core::canonical::Error>
fn fforest_core::assurance::GateMeasurementRecord::id fn(&self) -> core::result::Result<fforest_core::ids::GateRecordId, fforest_core::canonical::Error>
fn fforest_core::assurance::GateMeasurementRecord::id_of_bytes fn(bytes: &[u8]) -> fforest_core::ids::GateRecordId
fn fforest_core::assurance::GateMeasurementRecord::to_p8 fn(&self) -> core::result::Result<alloc::vec::Vec<u8>, fforest_core::canonical::Error>
fn fforest_core::assurance::GateRun::slot fn(&self) -> (fforest_core::ids::Milestone, &str)
fn fforest_core::assurance::GitObjectId::parse fn(s: &str) -> core::option::Option<Self>
fn fforest_core::assurance::GitObjectId::to_hex fn(self) -> alloc::string::String
fn fforest_core::assurance::OracleCaptureRecord::from_p8 fn(bytes: &[u8]) -> core::result::Result<Self, fforest_core::canonical::Error>
fn fforest_core::assurance::OracleCaptureRecord::has_valid_tool_sha_shape fn(&self) -> bool
fn fforest_core::assurance::OracleCaptureRecord::id fn(&self) -> core::result::Result<fforest_core::ids::Digest32, fforest_core::canonical::Error>
fn fforest_core::assurance::OracleCaptureRecord::id_of_bytes fn(bytes: &[u8]) -> fforest_core::ids::Digest32
fn fforest_core::assurance::OracleCaptureRecord::to_p8 fn(&self) -> core::result::Result<alloc::vec::Vec<u8>, fforest_core::canonical::Error>
fn fforest_core::assurance::Verdict::as_str const fn(self) -> &'static str
fn fforest_core::assurance::advcase_blob_digest fn(raw_bytes: &[u8]) -> fforest_core::ids::Digest32
fn fforest_core::assurance::advcase_domain_digest fn(domain_p8: &[u8]) -> fforest_core::ids::Digest32
fn fforest_core::assurance::advcase_generator_digest fn(generator_p8: &[u8]) -> fforest_core::ids::Digest32
fn fforest_core::assurance::check_gate_registry fn(rows: &[fforest_core::assurance::GateDef]) -> core::result::Result<(), fforest_core::refusal::Refusal>
fn fforest_core::assurance::crossings::ClosureId::as_str const fn(self) -> &'static str
fn fforest_core::assurance::crossings::ClosureId::parse fn(raw: &str) -> core::option::Option<Self>
fn fforest_core::assurance::crossings::decode_crossings_toml fn(bytes: &[u8]) -> core::result::Result<alloc::vec::Vec<fforest_core::assurance::crossings::CrossingRow>, fforest_core::assurance::crossings::CrossingError>
fn fforest_core::assurance::crossings::is_disk_crossing_to_main fn(row: &fforest_core::assurance::crossings::CrossingRow) -> bool
fn fforest_core::assurance::crossings::listed_exchange_formats fn(rows: &[fforest_core::assurance::crossings::CrossingRow]) -> alloc::collections::btree::set::BTreeSet<alloc::string::String>
fn fforest_core::assurance::decode_crossings_toml fn(bytes: &[u8]) -> core::result::Result<alloc::vec::Vec<fforest_core::assurance::crossings::CrossingRow>, fforest_core::assurance::crossings::CrossingError>
fn fforest_core::assurance::is_disk_crossing_to_main fn(row: &fforest_core::assurance::crossings::CrossingRow) -> bool
fn fforest_core::assurance::is_valid_advcase_failure_mode fn(mode: &str) -> bool
fn fforest_core::assurance::is_valid_advcase_key fn(key: &str) -> bool
fn fforest_core::assurance::listed_exchange_formats fn(rows: &[fforest_core::assurance::crossings::CrossingRow]) -> alloc::collections::btree::set::BTreeSet<alloc::string::String>
fn fforest_core::assurance::oracle_inputs_digest fn(entries: &[(&str, fforest_core::ids::Sha256)]) -> core::result::Result<fforest_core::ids::Digest32, fforest_core::canonical::Error>
fn fforest_core::assurance::oracle_manifest_digest fn(domain: &'static str, entries: &[(&str, fforest_core::ids::Sha256)]) -> core::result::Result<fforest_core::ids::Digest32, fforest_core::canonical::Error>
fn fforest_core::assurance::oracle_outputs_digest fn(entries: &[(&str, fforest_core::ids::Sha256)]) -> core::result::Result<fforest_core::ids::Digest32, fforest_core::canonical::Error>
fn fforest_core::assurance::parse_gates_toml fn(file: &str, bytes: &[u8]) -> core::result::Result<alloc::vec::Vec<fforest_core::assurance::GateDef>, fforest_core::refusal::Refusal>
fn fforest_core::authz::ClassCommitment::digest fn(&self) -> fforest_core::ids::Digest32
fn fforest_core::authz::ClassCommitment::id fn(&self) -> &str
fn fforest_core::authz::ClassCommitment::new fn(id: impl core::convert::Into<alloc::string::String>, digest: fforest_core::ids::Digest32) -> Self
fn fforest_core::authz::EligibilityDecision::digest fn(&self) -> core::result::Result<fforest_core::ids::Digest32, fforest_core::canonical::Error>
fn fforest_core::authz::EligibilityScope::digest fn(&self) -> core::result::Result<fforest_core::ids::Digest32, fforest_core::canonical::Error>
fn fforest_core::authz::HumanRoot::at fn(&self) -> fforest_core::authz::ratify::AnchoredTime
fn fforest_core::authz::HumanRoot::key fn(&self) -> fforest_core::ids::KeyId
fn fforest_core::authz::HumanRoot::sig fn(&self) -> &fforest_core::authz::ratify::Signature
fn fforest_core::authz::HumanRoot::signer fn(&self) -> &fforest_core::ids::HumanId
fn fforest_core::authz::HumanRoot::terms fn(&self) -> fforest_core::ids::CanonicalTermsDigest
fn fforest_core::authz::Label::join fn(&self, other: &Self) -> core::result::Result<Self, fforest_core::data_contract::LicenceJoinError>
fn fforest_core::authz::Label::public fn() -> Self
fn fforest_core::authz::LicenceJoinError::code const fn(&self) -> fforest_core::refusal::RefusalCode
fn fforest_core::authz::LicenceSet::allowed_uses fn(&self) -> alloc::collections::btree::set::BTreeSet<fforest_core::data_contract::AllowedUse>
fn fforest_core::authz::LicenceSet::empty fn() -> Self
fn fforest_core::authz::LicenceSet::has_t4_banned fn(&self) -> bool
fn fforest_core::authz::LicenceSet::join fn(&self, other: &Self) -> core::result::Result<Self, fforest_core::data_contract::LicenceJoinError>
fn fforest_core::authz::LicenceTier::key const fn(&self) -> fforest_core::data_contract::LicenceTierKey
fn fforest_core::authz::PlanDigest::from_hex_full fn(s: &str) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::authz::PlanDigest::to_hex fn(self) -> alloc::string::String
fn fforest_core::authz::PlanLineRef::digest fn(&self) -> core::result::Result<fforest_core::ids::Digest32, fforest_core::canonical::Error>
fn fforest_core::authz::PlanLineRef::new fn(plan: fforest_core::authz::ratify::PlanDigest, version: u32, line: fforest_core::ids::PlanLineId) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::authz::PlanLineRef::parse_cli fn(input: &str) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::authz::PlanLineRef::render_cli fn(&self) -> alloc::string::String
fn fforest_core::authz::Ratification::digest fn(&self) -> core::result::Result<fforest_core::ids::Digest32, fforest_core::canonical::Error>
fn fforest_core::authz::RealEligibility::as_str const fn(self) -> &'static str
fn fforest_core::authz::Signature::to_hex fn(&self) -> alloc::string::String
fn fforest_core::authz::TruthCommitment::family fn(&self) -> fforest_core::ids::FamilyDigest
fn fforest_core::authz::TruthCommitment::new fn(family: fforest_core::ids::FamilyDigest, seed_commit: fforest_core::ids::Digest32, sealed_classes: alloc::vec::Vec<fforest_core::ids::context::ClassCommitment>, sealer: fforest_core::ids::HostId) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::authz::TruthCommitment::sealed_classes fn(&self) -> &[fforest_core::ids::context::ClassCommitment]
fn fforest_core::authz::TruthCommitment::sealer fn(&self) -> &fforest_core::ids::HostId
fn fforest_core::authz::TruthCommitment::seed_commit fn(&self) -> fforest_core::ids::Digest32
fn fforest_core::authz::WorldKind::join fn(&self, other: &Self) -> core::option::Option<Self>
fn fforest_core::authz::check_eligibility fn(d: &fforest_core::authz::eligibility::EligibilityDecision, u: &fforest_core::authz::eligibility::EligibilityUse<'_>) -> fforest_core::authz::eligibility::EligibilityVerdict
fn fforest_core::authz::check_eligibility_traced fn(d: &fforest_core::authz::eligibility::EligibilityDecision, u: &fforest_core::authz::eligibility::EligibilityUse<'_>) -> (fforest_core::authz::eligibility::EligibilityVerdict, alloc::vec::Vec<fforest_core::refusal::RefusalCode>)
fn fforest_core::authz::eligibility::EligibilityDecision::digest fn(&self) -> core::result::Result<fforest_core::ids::Digest32, fforest_core::canonical::Error>
fn fforest_core::authz::eligibility::EligibilityScope::digest fn(&self) -> core::result::Result<fforest_core::ids::Digest32, fforest_core::canonical::Error>
fn fforest_core::authz::eligibility::RealEligibility::as_str const fn(self) -> &'static str
fn fforest_core::authz::eligibility::check_eligibility fn(d: &fforest_core::authz::eligibility::EligibilityDecision, u: &fforest_core::authz::eligibility::EligibilityUse<'_>) -> fforest_core::authz::eligibility::EligibilityVerdict
fn fforest_core::authz::eligibility::check_eligibility_traced fn(d: &fforest_core::authz::eligibility::EligibilityDecision, u: &fforest_core::authz::eligibility::EligibilityUse<'_>) -> (fforest_core::authz::eligibility::EligibilityVerdict, alloc::vec::Vec<fforest_core::refusal::RefusalCode>)
fn fforest_core::authz::m1_subset::EffectState::as_unit_snake_str const fn(self) -> core::option::Option<&'static str>
fn fforest_core::authz::m1_subset::SendOutcome::as_snake_str const fn(self) -> &'static str
fn fforest_core::authz::m1_subset::SendOutcome::from_snake_str fn(s: &str) -> core::option::Option<Self>
fn fforest_core::authz::m1_subset::derive_mandate_id fn(mandate_without_id_p8: &[u8]) -> fforest_core::ids::MandateId
fn fforest_core::authz::m1_subset::derive_occurrence_id fn(world_p8: &fforest_core::canonical::Value, key: &str) -> core::result::Result<fforest_core::ids::OccurrenceId, fforest_core::canonical::Error>
fn fforest_core::authz::ratify::HumanRoot::at fn(&self) -> fforest_core::authz::ratify::AnchoredTime
fn fforest_core::authz::ratify::HumanRoot::key fn(&self) -> fforest_core::ids::KeyId
fn fforest_core::authz::ratify::HumanRoot::sig fn(&self) -> &fforest_core::authz::ratify::Signature
fn fforest_core::authz::ratify::HumanRoot::signer fn(&self) -> &fforest_core::ids::HumanId
fn fforest_core::authz::ratify::HumanRoot::terms fn(&self) -> fforest_core::ids::CanonicalTermsDigest
fn fforest_core::authz::ratify::PlanDigest::from_hex_full fn(s: &str) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::authz::ratify::PlanDigest::to_hex fn(self) -> alloc::string::String
fn fforest_core::authz::ratify::PlanLineRef::digest fn(&self) -> core::result::Result<fforest_core::ids::Digest32, fforest_core::canonical::Error>
fn fforest_core::authz::ratify::PlanLineRef::new fn(plan: fforest_core::authz::ratify::PlanDigest, version: u32, line: fforest_core::ids::PlanLineId) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::authz::ratify::PlanLineRef::parse_cli fn(input: &str) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::authz::ratify::PlanLineRef::render_cli fn(&self) -> alloc::string::String
fn fforest_core::authz::ratify::Ratification::digest fn(&self) -> core::result::Result<fforest_core::ids::Digest32, fforest_core::canonical::Error>
fn fforest_core::authz::ratify::Signature::to_hex fn(&self) -> alloc::string::String
fn fforest_core::canonical::Canonical::from_value fn(value: &fforest_core::canonical::Value) -> core::result::Result<Self, fforest_core::canonical::Error>
fn fforest_core::canonical::Canonical::to_value fn(&self) -> fforest_core::canonical::Value
fn fforest_core::canonical::Error::code const fn(&self) -> u16
fn fforest_core::canonical::Error::exit_code const fn(&self) -> u8
fn fforest_core::canonical::Error::new fn(at: usize, message: impl core::convert::Into<alloc::string::String>) -> Self
fn fforest_core::canonical::Value::as_array fn(&self) -> core::option::Option<&[fforest_core::canonical::Value]>
fn fforest_core::canonical::Value::as_bool fn(&self) -> core::option::Option<bool>
fn fforest_core::canonical::Value::as_int fn(&self) -> core::option::Option<i128>
fn fforest_core::canonical::Value::as_object fn(&self) -> core::option::Option<&[(alloc::string::String, fforest_core::canonical::Value)]>
fn fforest_core::canonical::Value::as_str fn(&self) -> core::option::Option<&str>
fn fforest_core::canonical::Value::get fn(&self, key: &str) -> core::option::Option<&fforest_core::canonical::Value>
fn fforest_core::canonical::Value::object fn<K: core::convert::Into<alloc::string::String>>(pairs: impl core::iter::traits::collect::IntoIterator<Item = (K, fforest_core::canonical::Value)>) -> Self
fn fforest_core::canonical::Value::opt_str fn(s: core::option::Option<&str>) -> Self
fn fforest_core::canonical::Value::str fn(s: impl core::convert::Into<alloc::string::String>) -> Self
fn fforest_core::canonical::decode fn(bytes: &[u8]) -> core::result::Result<fforest_core::canonical::Value, fforest_core::canonical::Error>
fn fforest_core::canonical::encode fn(value: &fforest_core::canonical::Value) -> core::result::Result<alloc::vec::Vec<u8>, fforest_core::canonical::Error>
fn fforest_core::canonical::forest_time fn(value: fforest_core::time::ForestTime) -> fforest_core::canonical::Value
fn fforest_core::canonical::format_f64 fn(value: f64) -> core::result::Result<alloc::string::String, fforest_core::canonical::Error>
fn fforest_core::canonical::from_bytes fn<T: fforest_core::canonical::Canonical>(bytes: &[u8]) -> core::result::Result<T, fforest_core::canonical::Error>
fn fforest_core::canonical::hex_bytes fn(bytes: &[u8]) -> fforest_core::canonical::Value
fn fforest_core::canonical::obj fn<K: core::convert::Into<alloc::string::String>>(fields: impl core::iter::traits::collect::IntoIterator<Item = (K, fforest_core::canonical::Value)>) -> fforest_core::canonical::Value
fn fforest_core::canonical::read_hex_bytes fn(value: &fforest_core::canonical::Value) -> core::result::Result<alloc::vec::Vec<u8>, fforest_core::canonical::Error>
fn fforest_core::canonical::require_fields fn<'a>(value: &'a fforest_core::canonical::Value, names: &[&str]) -> core::result::Result<&'a [(alloc::string::String, fforest_core::canonical::Value)], fforest_core::canonical::Error>
fn fforest_core::canonical::to_bytes fn<T: fforest_core::canonical::Canonical>(value: &T) -> core::result::Result<alloc::vec::Vec<u8>, fforest_core::canonical::Error>
fn fforest_core::canonical::unit_variant fn(name: impl core::convert::Into<alloc::string::String>) -> fforest_core::canonical::Value
fn fforest_core::canonical::variant fn(name: impl core::convert::Into<alloc::string::String>, payload: fforest_core::canonical::Value) -> fforest_core::canonical::Value
fn fforest_core::card_conventions::CardBasisUnmapped::code fn(&self) -> u16
fn fforest_core::card_conventions::CardBasisUnmapped::exit fn(&self) -> i32
fn fforest_core::card_conventions::RegistryError::code fn(&self) -> core::option::Option<u16>
fn fforest_core::card_conventions::basis_for fn<'a>(rows: &'a [fforest_core::card_conventions::CardConventionRow], pack: &str, axis: &str) -> core::result::Result<&'a str, fforest_core::card_conventions::CardBasisUnmapped>
fn fforest_core::card_conventions::is_basis fn(s: &str) -> bool
fn fforest_core::card_conventions::load_card_conventions fn(bytes: &[u8]) -> core::result::Result<alloc::vec::Vec<fforest_core::card_conventions::CardConventionRow>, fforest_core::card_conventions::RegistryError>
fn fforest_core::card_conventions::to_canonical fn(rows: &[fforest_core::card_conventions::CardConventionRow]) -> alloc::vec::Vec<u8>
fn fforest_core::cas::Builder::finish fn(self) -> core::result::Result<fforest_core::cas::BuildPlan, fforest_core::cas::CasError>
fn fforest_core::cas::Builder::is_empty const fn(&self) -> bool
fn fforest_core::cas::Builder::len const fn(&self) -> u64
fn fforest_core::cas::Builder::new fn() -> Self
fn fforest_core::cas::Builder::push_leaf fn(&mut self, bytes: &[u8]) -> core::result::Result<fforest_core::ids::Digest32, fforest_core::cas::CasError>
fn fforest_core::cas::Builder::push_leaf_ref fn(&mut self, digest: fforest_core::ids::Digest32, len: u64) -> core::result::Result<(), fforest_core::cas::CasError>
fn fforest_core::cas::CasError::code const fn(&self) -> u16
fn fforest_core::cas::CasError::exit_code const fn(&self) -> u8
fn fforest_core::cas::CasError::to_refusal fn(&self, where_: impl core::convert::Into<alloc::string::String>) -> core::result::Result<fforest_core::refusal::Refusal, fforest_core::refusal::RefusalError>
fn fforest_core::cas::Node::children fn(&self) -> &[fforest_core::ids::Digest32]
fn fforest_core::cas::Node::decode fn(bytes: &[u8]) -> core::result::Result<Self, fforest_core::cas::CasError>
fn fforest_core::cas::Node::digest fn(&self) -> fforest_core::ids::Digest32
fn fforest_core::cas::Node::encode fn(&self) -> alloc::vec::Vec<u8>
fn fforest_core::cas::Node::is_empty const fn(&self) -> bool
fn fforest_core::cas::Node::len const fn(&self) -> u64
fn fforest_core::cas::Node::level const fn(&self) -> u8
fn fforest_core::cas::Node::new fn(level: u8, len: u64, children: alloc::vec::Vec<fforest_core::ids::Digest32>) -> core::result::Result<Self, fforest_core::cas::CasError>
fn fforest_core::cas::leaf_digest fn(bytes: &[u8]) -> core::result::Result<fforest_core::ids::Digest32, fforest_core::cas::CasError>
fn fforest_core::cas::node_digest fn(bytes: &[u8]) -> fforest_core::ids::Digest32
fn fforest_core::cas::read_tree fn<E, F>(root: fforest_core::ids::Digest32, max_payload_len: u64, resolver: F) -> core::result::Result<(fforest_core::cas::VerifiedTree, alloc::vec::Vec<u8>), fforest_core::cas::VerifyError<E>> where F: core::ops::function::FnMut(fforest_core::ids::Digest32, usize) -> core::result::Result<alloc::vec::Vec<u8>, E>
fn fforest_core::cas::read_tree_range fn<E, F>(root: fforest_core::ids::Digest32, max_payload_len: u64, offset: u64, length: usize, resolver: F) -> core::result::Result<(fforest_core::cas::VerifiedTree, alloc::vec::Vec<u8>), fforest_core::cas::VerifyError<E>> where F: core::ops::function::FnMut(fforest_core::ids::Digest32, usize) -> core::result::Result<alloc::vec::Vec<u8>, E>
fn fforest_core::cas::root fn(payload: &[u8]) -> core::result::Result<fforest_core::ids::Digest32, fforest_core::cas::CasError>
fn fforest_core::cas::root_level fn(len: u64) -> u8
fn fforest_core::cas::verify_leaf fn(expected: fforest_core::ids::Digest32, bytes: &[u8]) -> core::result::Result<(), fforest_core::cas::CasError>
fn fforest_core::cas::verify_node fn(expected: fforest_core::ids::Digest32, bytes: &[u8]) -> core::result::Result<fforest_core::cas::Node, fforest_core::cas::CasError>
fn fforest_core::cas::verify_tree fn<E, F>(root: fforest_core::ids::Digest32, max_payload_len: u64, resolver: F) -> core::result::Result<fforest_core::cas::VerifiedTree, fforest_core::cas::VerifyError<E>> where F: core::ops::function::FnMut(fforest_core::ids::Digest32, usize) -> core::result::Result<alloc::vec::Vec<u8>, E>
fn fforest_core::claim::Track::as_str const fn(self) -> &'static str
fn fforest_core::claim::Track::from_p8_object fn(value: &fforest_core::canonical::Value) -> core::result::Result<Self, fforest_core::canonical::Error>
fn fforest_core::claim::Track::parse fn(raw: &str) -> core::result::Result<Self, fforest_core::canonical::Error>
fn fforest_core::claim::TrackRecord::new fn(track: fforest_core::claim::track::Track, kind: impl core::convert::Into<alloc::string::String>, subject: impl core::convert::Into<alloc::string::String>) -> Self
fn fforest_core::claim::admit_as_authority_input fn(input: fforest_core::claim::track::Track) -> core::result::Result<(), fforest_core::refusal::Refusal>
fn fforest_core::claim::admit_as_gate_evidence fn(input: fforest_core::claim::track::Track, gate_is_research: bool) -> core::result::Result<(), fforest_core::refusal::Refusal>
fn fforest_core::claim::admit_realized fn(world: &fforest_core::ids::context::WorldKind) -> core::result::Result<(), fforest_core::refusal::Refusal>
fn fforest_core::claim::track::Track::as_str const fn(self) -> &'static str
fn fforest_core::claim::track::Track::from_p8_object fn(value: &fforest_core::canonical::Value) -> core::result::Result<Self, fforest_core::canonical::Error>
fn fforest_core::claim::track::Track::parse fn(raw: &str) -> core::result::Result<Self, fforest_core::canonical::Error>
fn fforest_core::claim::track::TrackRecord::new fn(track: fforest_core::claim::track::Track, kind: impl core::convert::Into<alloc::string::String>, subject: impl core::convert::Into<alloc::string::String>) -> Self
fn fforest_core::claim::track::admit_as_authority_input fn(input: fforest_core::claim::track::Track) -> core::result::Result<(), fforest_core::refusal::Refusal>
fn fforest_core::claim::track::admit_as_gate_evidence fn(input: fforest_core::claim::track::Track, gate_is_research: bool) -> core::result::Result<(), fforest_core::refusal::Refusal>
fn fforest_core::claim::track::admit_realized fn(world: &fforest_core::ids::context::WorldKind) -> core::result::Result<(), fforest_core::refusal::Refusal>
fn fforest_core::claim::track::track_banner const fn(t: fforest_core::claim::track::Track) -> &'static str
fn fforest_core::claim::track_banner const fn(t: fforest_core::claim::track::Track) -> &'static str
fn fforest_core::data_contract::AnalogMillUniverse::validate fn(&self) -> core::result::Result<(), fforest_core::refusal::Refusal>
fn fforest_core::data_contract::Cadence::periods_per_year const fn(self) -> usize
fn fforest_core::data_contract::CallerClearance::permits fn(&self, label: &fforest_core::authz::Label) -> bool
fn fforest_core::data_contract::CallerClearance::public fn() -> Self
fn fforest_core::data_contract::CaptureCosts::amounts fn(&self) -> [&fforest_core::money::amount::Money; 6]
fn fforest_core::data_contract::CoverageMask::validate fn(&self) -> core::result::Result<(), fforest_core::refusal::Refusal>
fn fforest_core::data_contract::DataLaneProvenance::empty fn() -> Self
fn fforest_core::data_contract::DataLaneProvenance::to_envelope_json fn(&self) -> core::result::Result<alloc::vec::Vec<u8>, fforest_core::refusal::Refusal>
fn fforest_core::data_contract::DataSourceRecord::unversioned_key fn(&self) -> &str
fn fforest_core::data_contract::DataSourceRecord::validate fn(&self) -> core::result::Result<(), fforest_core::refusal::Refusal>
fn fforest_core::data_contract::DbhProtocol::check fn(self) -> core::result::Result<Self, fforest_core::refusal::Refusal>
fn fforest_core::data_contract::DbhProtocol::validate fn(&self) -> core::result::Result<(), fforest_core::canonical::Error>
fn fforest_core::data_contract::Entitlement::is_valid_on fn(&self, d: fforest_core::time::CivilDate) -> bool
fn fforest_core::data_contract::Entitlement::validate fn(&self) -> core::result::Result<(), fforest_core::refusal::Refusal>
fn fforest_core::data_contract::FiaEpochEntry::check fn(self) -> core::result::Result<Self, fforest_core::refusal::Refusal>
fn fforest_core::data_contract::FiaEpochEntry::validate fn(&self) -> core::result::Result<(), fforest_core::canonical::Error>
fn fforest_core::data_contract::FiaHoldoutManifest::compute_manifest_digest fn(&self) -> core::result::Result<fforest_core::ids::Digest32, fforest_core::refusal::Refusal>
fn fforest_core::data_contract::FiaHoldoutManifest::compute_snapshot_sha256 fn(snapshots: &[fforest_core::data_contract::fia::FiaSnapshotRef]) -> core::result::Result<fforest_core::ids::Sha256, fforest_core::refusal::Refusal>
fn fforest_core::data_contract::FiaHoldoutManifest::from_p8 fn(bytes: &[u8]) -> core::result::Result<Self, fforest_core::refusal::Refusal>
fn fforest_core::data_contract::FiaHoldoutManifest::new fn(snapshots: alloc::vec::Vec<fforest_core::data_contract::fia::FiaSnapshotRef>, train_as_of: fforest_core::time::ForestTime, volume_edition: alloc::string::String, holdout_evalids: alloc::vec::Vec<(fforest_core::data_contract::fia::StateCode, fforest_core::data_contract::fia::EvalType, u32)>, entries: alloc::vec::Vec<fforest_core::data_contract::fia::FiaEpochEntry>) -> core::result::Result<Self, fforest_core::refusal::Refusal>
fn fforest_core::data_contract::FiaHoldoutManifest::to_p8 fn(&self) -> core::result::Result<alloc::vec::Vec<u8>, fforest_core::refusal::Refusal>
fn fforest_core::data_contract::FiaHoldoutManifest::validate fn(&self) -> core::result::Result<(), fforest_core::canonical::Error>
fn fforest_core::data_contract::FiaPairCond::check fn(self) -> core::result::Result<Self, fforest_core::refusal::Refusal>
fn fforest_core::data_contract::FiaPairCond::validate fn(&self) -> core::result::Result<(), fforest_core::canonical::Error>
fn fforest_core::data_contract::FiaPairCorpus::compute_snapshot_sha256 fn(snapshots: &[fforest_core::data_contract::fia::FiaSnapshotRef]) -> core::result::Result<fforest_core::ids::Sha256, fforest_core::refusal::Refusal>
fn fforest_core::data_contract::FiaPairCorpus::digest fn(&self) -> core::result::Result<fforest_core::ids::Digest32, fforest_core::refusal::Refusal>
fn fforest_core::data_contract::FiaPairCorpus::from_p8 fn(bytes: &[u8]) -> core::result::Result<Self, fforest_core::refusal::Refusal>
fn fforest_core::data_contract::FiaPairCorpus::new fn(snapshots: alloc::vec::Vec<fforest_core::data_contract::fia::FiaSnapshotRef>, as_of: fforest_core::time::ForestTime, volume_edition: alloc::string::String, evalids: alloc::vec::Vec<(fforest_core::data_contract::fia::StateCode, fforest_core::data_contract::fia::EvalType, u32)>, holdout: fforest_core::ids::Digest32, pairs: alloc::vec::Vec<fforest_core::data_contract::fia::FiaPairRow>) -> core::result::Result<Self, fforest_core::refusal::Refusal>
fn fforest_core::data_contract::FiaPairCorpus::to_p8 fn(&self) -> core::result::Result<alloc::vec::Vec<u8>, fforest_core::refusal::Refusal>
fn fforest_core::data_contract::FiaPairCorpus::validate fn(&self) -> core::result::Result<(), fforest_core::canonical::Error>
fn fforest_core::data_contract::FiaPairRow::check fn(self) -> core::result::Result<Self, fforest_core::refusal::Refusal>
fn fforest_core::data_contract::FiaPairRow::validate fn(&self) -> core::result::Result<(), fforest_core::canonical::Error>
fn fforest_core::data_contract::FiaPairTree::check fn(self) -> core::result::Result<Self, fforest_core::refusal::Refusal>
fn fforest_core::data_contract::FiaPairTree::validate fn(&self) -> core::result::Result<(), fforest_core::canonical::Error>
fn fforest_core::data_contract::FiaRotationPin::from_p8 fn(bytes: &[u8]) -> core::result::Result<Self, fforest_core::refusal::Refusal>
fn fforest_core::data_contract::FiaRotationPin::p8_bytes fn(&self) -> alloc::vec::Vec<u8>
fn fforest_core::data_contract::FiaSiteTree::new fn(species: fforest_core::data_contract::fia::SpeciesCode, dbh: fforest_core::units::qty::QtyValue, ht: fforest_core::units::qty::QtyValue, age_at_dbh_y: u16) -> core::result::Result<Self, fforest_core::refusal::Refusal>
fn fforest_core::data_contract::FiaSiteTree::validate fn(&self) -> core::result::Result<(), fforest_core::canonical::Error>
fn fforest_core::data_contract::FiaSlot::from_p8 fn(bytes: &[u8]) -> core::result::Result<Self, fforest_core::refusal::Refusal>
fn fforest_core::data_contract::FiaSlot::p8_bytes fn(&self) -> alloc::vec::Vec<u8>
fn fforest_core::data_contract::FiaSlotOutcome::from_p8 fn(bytes: &[u8]) -> core::result::Result<Self, fforest_core::refusal::Refusal>
fn fforest_core::data_contract::FiaSlotOutcome::p8_bytes fn(&self) -> alloc::vec::Vec<u8>
fn fforest_core::data_contract::FiaSnapshotRef::validate fn(&self) -> core::result::Result<(), fforest_core::canonical::Error>
fn fforest_core::data_contract::IncomeStream::terms_floor_class fn(&self) -> core::option::Option<fforest_core::units::evidence::EvidenceClass>
fn fforest_core::data_contract::IngestLeafResult::validate fn(&self) -> core::result::Result<(), fforest_core::refusal::Refusal>
fn fforest_core::data_contract::LicenceJoinError::code const fn(&self) -> fforest_core::refusal::RefusalCode
fn fforest_core::data_contract::LicenceSet::allowed_uses fn(&self) -> alloc::collections::btree::set::BTreeSet<fforest_core::data_contract::AllowedUse>
fn fforest_core::data_contract::LicenceSet::empty fn() -> Self
fn fforest_core::data_contract::LicenceSet::has_t4_banned fn(&self) -> bool
fn fforest_core::data_contract::LicenceSet::join fn(&self, other: &Self) -> core::result::Result<Self, fforest_core::data_contract::LicenceJoinError>
fn fforest_core::data_contract::LicenceTier::key const fn(&self) -> fforest_core::data_contract::LicenceTierKey
fn fforest_core::data_contract::MandateKind::as_str const fn(self) -> &'static str
fn fforest_core::data_contract::MillEventKind::as_str const fn(self) -> &'static str
fn fforest_core::data_contract::MillEventRevision::as_str const fn(self) -> &'static str
fn fforest_core::data_contract::MirrorReceipt::validate fn(&self) -> core::result::Result<(), fforest_core::refusal::Refusal>
fn fforest_core::data_contract::NativeSupport::validate fn(&self) -> core::result::Result<(), fforest_core::refusal::Refusal>
fn fforest_core::data_contract::NoticeBundle::validate fn(&self) -> core::result::Result<(), fforest_core::refusal::Refusal>
fn fforest_core::data_contract::NoticeLine::validate fn(&self) -> core::result::Result<(), fforest_core::refusal::Refusal>
fn fforest_core::data_contract::ObjectiveValue::check_compatible fn(&self, other: &Self) -> core::result::Result<(), fforest_core::refusal::Refusal>
fn fforest_core::data_contract::ObjectiveValue::compare fn(&self, other: &Self) -> core::result::Result<core::cmp::Ordering, fforest_core::refusal::Refusal>
fn fforest_core::data_contract::PackedDamage::flags const fn(self) -> u16
fn fforest_core::data_contract::PackedDamage::hazard const fn(self) -> u8
fn fforest_core::data_contract::PackedDamage::pack const fn(hazard: u8, severity: u8, flags: u16) -> Self
fn fforest_core::data_contract::PackedDamage::severity const fn(self) -> u8
fn fforest_core::data_contract::PresaleManifest::validate fn(&self) -> core::result::Result<(), fforest_core::refusal::Refusal>
fn fforest_core::data_contract::ProductPolicy::validate fn(&self) -> core::result::Result<(), fforest_core::refusal::Refusal>
fn fforest_core::data_contract::ProductRecord::validate fn(&self) -> core::result::Result<(), fforest_core::refusal::Refusal>
fn fforest_core::data_contract::PromoteReceipt::validate fn(&self) -> core::result::Result<(), fforest_core::refusal::Refusal>
fn fforest_core::data_contract::QoeCheckReport::is_class_clear fn(&self, class: u8) -> core::option::Option<bool>
fn fforest_core::data_contract::QoeCheckReport::new fn(entity: fforest_core::ids::EntityId, period: fforest_core::time::PeriodId, rules_version: fforest_core::units::RuleEditionId, basis: fforest_core::money::basis::MoneyBasisId, window: fforest_core::units::Interval<fforest_core::time::ForestTime>, classes: [alloc::vec::Vec<fforest_core::data_contract::qoe::QoeFlag>; 9], pack: fforest_core::ids::Digest32) -> core::result::Result<Self, fforest_core::refusal::Refusal>
fn fforest_core::data_contract::QoeCheckReport::validate fn(&self) -> core::result::Result<(), fforest_core::refusal::Refusal>
fn fforest_core::data_contract::QoeFindingKind::refuses_recurring_198 const fn(self) -> bool
fn fforest_core::data_contract::QoeFlag::refuses_recurring_198 const fn(&self) -> bool
fn fforest_core::data_contract::QoeFlag::validate fn(&self) -> core::result::Result<(), fforest_core::canonical::Error>
fn fforest_core::data_contract::QuarantineReport::validate fn(&self) -> core::result::Result<(), fforest_core::refusal::Refusal>
fn fforest_core::data_contract::ResolverSourceSpec::validate fn(&self) -> core::result::Result<(), fforest_core::refusal::Refusal>
fn fforest_core::data_contract::RiskPreference::p8_bytes fn(&self) -> core::result::Result<alloc::vec::Vec<u8>, fforest_core::canonical::Error>
fn fforest_core::data_contract::SourceRow::validate fn(&self) -> core::result::Result<(), fforest_core::refusal::Refusal>
fn fforest_core::data_contract::StateCode::as_str fn(&self) -> core::result::Result<&str, fforest_core::canonical::Error>
fn fforest_core::data_contract::StateCode::new fn(code: &str) -> core::result::Result<Self, fforest_core::refusal::Refusal>
fn fforest_core::data_contract::StateCode::validate fn(&self) -> core::result::Result<(), fforest_core::canonical::Error>
fn fforest_core::data_contract::StemMeasurementProtocol::validate fn(&self) -> core::result::Result<(), fforest_core::canonical::Error>
fn fforest_core::data_contract::TermsIndex::get fn(&self, source_id: &str) -> core::option::Option<&fforest_core::data_contract::notice_bundle::TermsEntry>
fn fforest_core::data_contract::TermsIndex::insert fn(&mut self, source_id: impl core::convert::Into<alloc::string::String>, entry: fforest_core::data_contract::notice_bundle::TermsEntry) -> core::option::Option<fforest_core::data_contract::notice_bundle::TermsEntry>
fn fforest_core::data_contract::TermsIndex::new fn() -> Self
fn fforest_core::data_contract::TerrainThresholds::validate fn(&self) -> core::result::Result<(), fforest_core::refusal::Refusal>
fn fforest_core::data_contract::TombstoneCause::as_str const fn(self) -> &'static str
fn fforest_core::data_contract::TombstoneCause::parse fn(raw: &str) -> core::option::Option<Self>
fn fforest_core::data_contract::TombstoneLine::chain_digest fn(canonical_line_bytes: &[u8]) -> fforest_core::ids::Digest32
fn fforest_core::data_contract::TombstoneLine::from_p8 fn(bytes: &[u8]) -> core::result::Result<Self, fforest_core::refusal::Refusal>
fn fforest_core::data_contract::TombstoneLine::to_p8 fn(&self) -> core::result::Result<alloc::vec::Vec<u8>, fforest_core::refusal::Refusal>
fn fforest_core::data_contract::TombstoneLine::validate fn(&self) -> core::result::Result<(), fforest_core::refusal::Refusal>
fn fforest_core::data_contract::TreeMapStandPrior::check fn(self) -> core::result::Result<Self, fforest_core::refusal::Refusal>
fn fforest_core::data_contract::TreeMapStandPrior::from_p8 fn(bytes: &[u8]) -> core::result::Result<Self, fforest_core::refusal::Refusal>
fn fforest_core::data_contract::TreeMapStandPrior::to_p8 fn(&self) -> core::result::Result<alloc::vec::Vec<u8>, fforest_core::refusal::Refusal>
fn fforest_core::data_contract::TreeMapStandPrior::validate fn(&self) -> core::result::Result<(), fforest_core::canonical::Error>
fn fforest_core::data_contract::ValidationCorpusManifest::validate fn(&self) -> core::result::Result<(), fforest_core::refusal::Refusal>
fn fforest_core::data_contract::ValueBridge::baseline fn(&self) -> fforest_core::ids::Digest32
fn fforest_core::data_contract::ValueBridge::capture_evidence fn(&self) -> &fforest_core::units::evidence::EvidenceClass
fn fforest_core::data_contract::ValueBridge::costs_and_risk fn(&self) -> &fforest_core::data_contract::capture::CaptureCosts
fn fforest_core::data_contract::ValueBridge::from_p8 fn(bytes: &[u8]) -> core::result::Result<Self, fforest_core::refusal::Refusal>
fn fforest_core::data_contract::ValueBridge::mechanism fn(&self) -> fforest_core::data_contract::capture::CaptureMechanism
fn fforest_core::data_contract::ValueBridge::net_after_costs_and_risk fn(&self) -> &fforest_core::money::amount::Money
fn fforest_core::data_contract::ValueBridge::new fn(data: fforest_core::data_contract::capture::ValueBridgeInput) -> core::result::Result<Self, fforest_core::refusal::Refusal>
fn fforest_core::data_contract::ValueBridge::owner_allocation fn(&self) -> &fforest_core::money::amount::Money
fn fforest_core::data_contract::ValueBridge::owner_cash fn(&self) -> &fforest_core::money::amount::Money
fn fforest_core::data_contract::ValueBridge::party_splits fn(&self) -> &[(fforest_core::data_contract::capture::CaptureParty, fforest_core::money::amount::Money)]
fn fforest_core::data_contract::ValueBridge::physical fn(&self) -> fforest_core::ids::ClaimRef
fn fforest_core::data_contract::ValueBridge::total_surplus fn(&self) -> &fforest_core::money::amount::Money
fn fforest_core::data_contract::admit fn(rec: &fforest_core::data_contract::lane::DataSourceRecord, policy: &fforest_core::data_contract::lane::ProductPolicy, ents: &[fforest_core::data_contract::lane::Entitlement], on: fforest_core::time::CivilDate) -> core::result::Result<fforest_core::data_contract::LicenceSet, fforest_core::refusal::Refusal>
fn fforest_core::data_contract::admit_with_change_note fn(rec: &fforest_core::data_contract::lane::DataSourceRecord, policy: &fforest_core::data_contract::lane::ProductPolicy, ents: &[fforest_core::data_contract::lane::Entitlement], on: fforest_core::time::CivilDate, change_note: core::option::Option<alloc::string::String>) -> core::result::Result<fforest_core::data_contract::LicenceSet, fforest_core::refusal::Refusal>
fn fforest_core::data_contract::admits_measured fn(method: fforest_core::data_contract::resolver::EvidenceMethod) -> core::result::Result<(), fforest_core::refusal::Refusal>
fn fforest_core::data_contract::admits_measured_field fn(product: &fforest_core::data_contract::resolver::ProductRecord, field: &str, claim: &fforest_core::data_contract::obs_guard::ObservationClaim<'_>) -> core::result::Result<(), fforest_core::refusal::Refusal>
fn fforest_core::data_contract::admits_measured_outcome fn(product: &fforest_core::data_contract::resolver::OutcomeProductRecord) -> core::result::Result<(), fforest_core::refusal::Refusal>
fn fforest_core::data_contract::admits_measured_product fn(product: &fforest_core::data_contract::resolver::ProductRecord) -> core::result::Result<(), fforest_core::refusal::Refusal>
fn fforest_core::data_contract::admits_stand_prior fn(product: &fforest_core::data_contract::resolver::ProductRecord, single_pixel_stand_truth: bool) -> core::result::Result<(), fforest_core::refusal::Refusal>
fn fforest_core::data_contract::build_notice fn(set: &fforest_core::data_contract::LicenceSet, terms: &fforest_core::data_contract::notice_bundle::TermsIndex) -> core::result::Result<(fforest_core::data_contract::lane::NoticeBundle, alloc::vec::Vec<u8>), fforest_core::refusal::Refusal>
fn fforest_core::data_contract::check_independent_confirmations fn(products: &[&fforest_core::data_contract::resolver::ProductRecord], claimed_confirmations: usize) -> core::result::Result<alloc::vec::Vec<alloc::collections::btree::set::BTreeSet<alloc::string::String>>, fforest_core::refusal::Refusal>
fn fforest_core::data_contract::check_notice fn(manifest: &fforest_core::data_contract::lane::ValidationCorpusManifest, bundle: core::option::Option<&fforest_core::data_contract::lane::NoticeBundle>, notice_txt: core::option::Option<&[u8]>) -> core::result::Result<(), fforest_core::refusal::Refusal>
fn fforest_core::data_contract::check_source_rows fn(rows: &[fforest_core::data_contract::lane::SourceRow], status: &alloc::collections::btree::map::BTreeMap<alloc::string::String, char>) -> core::result::Result<(), fforest_core::refusal::Refusal>
fn fforest_core::data_contract::check_use fn(set: &fforest_core::data_contract::LicenceSet, policy: &fforest_core::data_contract::lane::ProductPolicy, ents: &[fforest_core::data_contract::lane::Entitlement], on: fforest_core::time::CivilDate, use_kind: fforest_core::data_contract::AllowedUse) -> core::result::Result<(), fforest_core::refusal::Refusal>
fn fforest_core::data_contract::decode fn<T: fforest_core::canonical::Canonical>(bytes: &[u8]) -> core::result::Result<T, fforest_core::refusal::Refusal>
fn fforest_core::data_contract::decode_fia_outcomes fn(bytes: &[u8]) -> core::result::Result<alloc::vec::Vec<fforest_core::data_contract::fia_due::FiaSlotOutcome>, fforest_core::refusal::Refusal>
fn fforest_core::data_contract::decode_fia_roster fn(bytes: &[u8]) -> core::result::Result<alloc::vec::Vec<fforest_core::data_contract::fia_due::FiaSlot>, fforest_core::refusal::Refusal>
fn fforest_core::data_contract::decode_resolvers_toml fn(file: &str, bytes: &[u8], known_source_keys: core::option::Option<&alloc::collections::btree::set::BTreeSet<alloc::string::String>>) -> core::result::Result<alloc::vec::Vec<fforest_core::data_contract::resolver::ResolverSourceSpec>, fforest_core::refusal::Refusal>
fn fforest_core::data_contract::decode_sources_toml fn(bytes: &[u8]) -> core::result::Result<alloc::vec::Vec<fforest_core::data_contract::lane::SourceRow>, fforest_core::refusal::Refusal>
fn fforest_core::data_contract::decode_terrain_thresholds_toml fn(bytes: &[u8]) -> core::result::Result<fforest_core::data_contract::TerrainThresholds, fforest_core::refusal::Refusal>
fn fforest_core::data_contract::encode fn<T: fforest_core::canonical::Canonical>(value: &T) -> core::result::Result<alloc::vec::Vec<u8>, fforest_core::refusal::Refusal>
fn fforest_core::data_contract::encode_fia_outcomes fn(rows: &[fforest_core::data_contract::fia_due::FiaSlotOutcome]) -> core::result::Result<alloc::vec::Vec<u8>, fforest_core::refusal::Refusal>
fn fforest_core::data_contract::encode_fia_roster fn(rows: &[fforest_core::data_contract::fia_due::FiaSlot]) -> core::result::Result<alloc::vec::Vec<u8>, fforest_core::refusal::Refusal>
fn fforest_core::data_contract::encode_resolvers_toml fn(rows: &[fforest_core::data_contract::resolver::ResolverSourceSpec]) -> core::result::Result<alloc::string::String, fforest_core::refusal::Refusal>
fn fforest_core::data_contract::entitlement_digest fn(contract_sha256: &fforest_core::ids::Sha256) -> fforest_core::ids::Digest32
fn fforest_core::data_contract::entitlement_valid fn(entitlement: &fforest_core::data_contract::lane::Entitlement, tenant: &str, d: fforest_core::time::CivilDate) -> bool
fn fforest_core::data_contract::exchange::AnalogMillUniverse::validate fn(&self) -> core::result::Result<(), fforest_core::refusal::Refusal>
fn fforest_core::data_contract::exchange::MillEventKind::as_str const fn(self) -> &'static str
fn fforest_core::data_contract::exchange::MillEventRevision::as_str const fn(self) -> &'static str
fn fforest_core::data_contract::exchange::PresaleManifest::validate fn(&self) -> core::result::Result<(), fforest_core::refusal::Refusal>
fn fforest_core::data_contract::exchange::PromoteReceipt::validate fn(&self) -> core::result::Result<(), fforest_core::refusal::Refusal>
fn fforest_core::data_contract::exchange::TombstoneCause::as_str const fn(self) -> &'static str
fn fforest_core::data_contract::exchange::TombstoneCause::parse fn(raw: &str) -> core::option::Option<Self>
fn fforest_core::data_contract::exchange::TombstoneLine::chain_digest fn(canonical_line_bytes: &[u8]) -> fforest_core::ids::Digest32
fn fforest_core::data_contract::exchange::TombstoneLine::from_p8 fn(bytes: &[u8]) -> core::result::Result<Self, fforest_core::refusal::Refusal>
fn fforest_core::data_contract::exchange::TombstoneLine::to_p8 fn(&self) -> core::result::Result<alloc::vec::Vec<u8>, fforest_core::refusal::Refusal>
fn fforest_core::data_contract::exchange::TombstoneLine::validate fn(&self) -> core::result::Result<(), fforest_core::refusal::Refusal>
fn fforest_core::data_contract::exchange::format_utc_second fn(time: fforest_core::time::ForestTime) -> alloc::string::String
fn fforest_core::data_contract::exchange::is_valid_utc_second fn(raw: &str) -> bool
fn fforest_core::data_contract::exchange::is_valid_ymd_date fn(raw: &str) -> bool
fn fforest_core::data_contract::exchange::verify_tombstone_journal fn(bytes: &[u8]) -> core::result::Result<alloc::vec::Vec<fforest_core::data_contract::exchange::TombstoneLine>, fforest_core::refusal::Refusal>
fn fforest_core::data_contract::fia_baseline::Baseline::bind fn(row: &fforest_core::data_contract::fia::FiaPairRow, previous: fforest_core::data_contract::fia_baseline::PreviousVisit) -> core::result::Result<Self, fforest_core::refusal::Refusal>
fn fforest_core::data_contract::fia_baseline::Baseline::pair_id fn(&self) -> fforest_core::ids::Digest32
fn fforest_core::data_contract::fia_baseline::Baseline::previous_for fn(&self, row: &fforest_core::data_contract::fia::FiaPairRow) -> core::result::Result<&fforest_core::data_contract::fia_baseline::PreviousVisit, fforest_core::refusal::Refusal>
fn fforest_core::data_contract::fia_due::FiaRotationPin::from_p8 fn(bytes: &[u8]) -> core::result::Result<Self, fforest_core::refusal::Refusal>
fn fforest_core::data_contract::fia_due::FiaRotationPin::p8_bytes fn(&self) -> alloc::vec::Vec<u8>
fn fforest_core::data_contract::fia_due::FiaSlot::from_p8 fn(bytes: &[u8]) -> core::result::Result<Self, fforest_core::refusal::Refusal>
fn fforest_core::data_contract::fia_due::FiaSlot::p8_bytes fn(&self) -> alloc::vec::Vec<u8>
fn fforest_core::data_contract::fia_due::FiaSlotOutcome::from_p8 fn(bytes: &[u8]) -> core::result::Result<Self, fforest_core::refusal::Refusal>
fn fforest_core::data_contract::fia_due::FiaSlotOutcome::p8_bytes fn(&self) -> alloc::vec::Vec<u8>
fn fforest_core::data_contract::fia_due::decode_fia_outcomes fn(bytes: &[u8]) -> core::result::Result<alloc::vec::Vec<fforest_core::data_contract::fia_due::FiaSlotOutcome>, fforest_core::refusal::Refusal>
fn fforest_core::data_contract::fia_due::decode_fia_roster fn(bytes: &[u8]) -> core::result::Result<alloc::vec::Vec<fforest_core::data_contract::fia_due::FiaSlot>, fforest_core::refusal::Refusal>
fn fforest_core::data_contract::fia_due::encode_fia_outcomes fn(rows: &[fforest_core::data_contract::fia_due::FiaSlotOutcome]) -> core::result::Result<alloc::vec::Vec<u8>, fforest_core::refusal::Refusal>
fn fforest_core::data_contract::fia_due::encode_fia_roster fn(rows: &[fforest_core::data_contract::fia_due::FiaSlot]) -> core::result::Result<alloc::vec::Vec<u8>, fforest_core::refusal::Refusal>
fn fforest_core::data_contract::fold_provenance fn(inputs: &[fforest_core::data_contract::provenance::AdmittedInput], clearance: &fforest_core::data_contract::provenance::CallerClearance) -> core::result::Result<fforest_core::data_contract::lane::DataLaneProvenance, fforest_core::refusal::Refusal>
fn fforest_core::data_contract::format_utc_second fn(time: fforest_core::time::ForestTime) -> alloc::string::String
fn fforest_core::data_contract::independent_groups fn(products: &[&fforest_core::data_contract::resolver::ProductRecord]) -> alloc::vec::Vec<alloc::collections::btree::set::BTreeSet<alloc::string::String>>
fn fforest_core::data_contract::is_decision_grade fn(provenance: &fforest_core::data_contract::lane::DataLaneProvenance, has_inputs: bool) -> bool
fn fforest_core::data_contract::is_valid_utc_second fn(raw: &str) -> bool
fn fforest_core::data_contract::is_valid_ymd_date fn(raw: &str) -> bool
fn fforest_core::data_contract::join_manifest_provenance fn(inputs: &[(&fforest_core::data_contract::LicenceSet, &fforest_core::authz::Label, bool)]) -> core::result::Result<(fforest_core::data_contract::LicenceSet, fforest_core::authz::Label, bool), fforest_core::refusal::Refusal>
fn fforest_core::data_contract::join_sets fn(a: &fforest_core::data_contract::LicenceSet, b: &fforest_core::data_contract::LicenceSet) -> core::result::Result<fforest_core::data_contract::LicenceSet, fforest_core::refusal::Refusal>
fn fforest_core::data_contract::licence_check::admit fn(rec: &fforest_core::data_contract::lane::DataSourceRecord, policy: &fforest_core::data_contract::lane::ProductPolicy, ents: &[fforest_core::data_contract::lane::Entitlement], on: fforest_core::time::CivilDate) -> core::result::Result<fforest_core::data_contract::LicenceSet, fforest_core::refusal::Refusal>
fn fforest_core::data_contract::licence_check::admit_with_change_note fn(rec: &fforest_core::data_contract::lane::DataSourceRecord, policy: &fforest_core::data_contract::lane::ProductPolicy, ents: &[fforest_core::data_contract::lane::Entitlement], on: fforest_core::time::CivilDate, change_note: core::option::Option<alloc::string::String>) -> core::result::Result<fforest_core::data_contract::LicenceSet, fforest_core::refusal::Refusal>
fn fforest_core::data_contract::licence_check::check_source_rows fn(rows: &[fforest_core::data_contract::lane::SourceRow], status: &alloc::collections::btree::map::BTreeMap<alloc::string::String, char>) -> core::result::Result<(), fforest_core::refusal::Refusal>
fn fforest_core::data_contract::licence_check::check_use fn(set: &fforest_core::data_contract::LicenceSet, policy: &fforest_core::data_contract::lane::ProductPolicy, ents: &[fforest_core::data_contract::lane::Entitlement], on: fforest_core::time::CivilDate, use_kind: fforest_core::data_contract::AllowedUse) -> core::result::Result<(), fforest_core::refusal::Refusal>
fn fforest_core::data_contract::licence_check::entitlement_digest fn(contract_sha256: &fforest_core::ids::Sha256) -> fforest_core::ids::Digest32
fn fforest_core::data_contract::licence_check::entitlement_valid fn(entitlement: &fforest_core::data_contract::lane::Entitlement, tenant: &str, d: fforest_core::time::CivilDate) -> bool
fn fforest_core::data_contract::licence_check::join_manifest_provenance fn(inputs: &[(&fforest_core::data_contract::LicenceSet, &fforest_core::authz::Label, bool)]) -> core::result::Result<(fforest_core::data_contract::LicenceSet, fforest_core::authz::Label, bool), fforest_core::refusal::Refusal>
fn fforest_core::data_contract::licence_check::join_sets fn(a: &fforest_core::data_contract::LicenceSet, b: &fforest_core::data_contract::LicenceSet) -> core::result::Result<fforest_core::data_contract::LicenceSet, fforest_core::refusal::Refusal>
fn fforest_core::data_contract::licence_check::verbatim_scan fn(member_bytes: &[u8], custody_text: &[u8], max_verbatim_bytes: usize) -> core::result::Result<(), fforest_core::refusal::Refusal>
fn fforest_core::data_contract::licence_check::verify_export fn(manifest: &fforest_core::data_contract::lane::ValidationCorpusManifest, export: &fforest_core::data_contract::licence_check::ExportBundle, notice: core::option::Option<&fforest_core::data_contract::lane::NoticeBundle>, notice_txt: core::option::Option<&[u8]>, ents: &[fforest_core::data_contract::lane::Entitlement]) -> core::result::Result<fforest_core::data_contract::licence_check::ExportReceipt, fforest_core::refusal::Refusal>
fn fforest_core::data_contract::mvc_tier_rank const fn(tier: fforest_core::data_contract::lane::MvcTier) -> u8
fn fforest_core::data_contract::notice_bundle::TermsIndex::get fn(&self, source_id: &str) -> core::option::Option<&fforest_core::data_contract::notice_bundle::TermsEntry>
fn fforest_core::data_contract::notice_bundle::TermsIndex::insert fn(&mut self, source_id: impl core::convert::Into<alloc::string::String>, entry: fforest_core::data_contract::notice_bundle::TermsEntry) -> core::option::Option<fforest_core::data_contract::notice_bundle::TermsEntry>
fn fforest_core::data_contract::notice_bundle::TermsIndex::new fn() -> Self
fn fforest_core::data_contract::notice_bundle::build_notice fn(set: &fforest_core::data_contract::LicenceSet, terms: &fforest_core::data_contract::notice_bundle::TermsIndex) -> core::result::Result<(fforest_core::data_contract::lane::NoticeBundle, alloc::vec::Vec<u8>), fforest_core::refusal::Refusal>
fn fforest_core::data_contract::notice_bundle::check_notice fn(manifest: &fforest_core::data_contract::lane::ValidationCorpusManifest, bundle: core::option::Option<&fforest_core::data_contract::lane::NoticeBundle>, notice_txt: core::option::Option<&[u8]>) -> core::result::Result<(), fforest_core::refusal::Refusal>
fn fforest_core::data_contract::notice_bundle::notice_digest fn(bundle: &fforest_core::data_contract::lane::NoticeBundle) -> core::result::Result<fforest_core::ids::Sha256, fforest_core::refusal::Refusal>
fn fforest_core::data_contract::notice_bundle::render_notice_txt fn(entries: &[fforest_core::data_contract::lane::NoticeLine]) -> alloc::vec::Vec<u8>
fn fforest_core::data_contract::notice_digest fn(bundle: &fforest_core::data_contract::lane::NoticeBundle) -> core::result::Result<fforest_core::ids::Sha256, fforest_core::refusal::Refusal>
fn fforest_core::data_contract::obs_guard::admits_measured_field fn(product: &fforest_core::data_contract::resolver::ProductRecord, field: &str, claim: &fforest_core::data_contract::obs_guard::ObservationClaim<'_>) -> core::result::Result<(), fforest_core::refusal::Refusal>
fn fforest_core::data_contract::obs_guard::admits_stand_prior fn(product: &fforest_core::data_contract::resolver::ProductRecord, single_pixel_stand_truth: bool) -> core::result::Result<(), fforest_core::refusal::Refusal>
fn fforest_core::data_contract::obs_guard::check_independent_confirmations fn(products: &[&fforest_core::data_contract::resolver::ProductRecord], claimed_confirmations: usize) -> core::result::Result<alloc::vec::Vec<alloc::collections::btree::set::BTreeSet<alloc::string::String>>, fforest_core::refusal::Refusal>
fn fforest_core::data_contract::obs_guard::independent_groups fn(products: &[&fforest_core::data_contract::resolver::ProductRecord]) -> alloc::vec::Vec<alloc::collections::btree::set::BTreeSet<alloc::string::String>>
fn fforest_core::data_contract::obs_guard::require_real fn(manifest: &fforest_core::data_contract::lane::ValidationCorpusManifest, landbases: &[fforest_core::data_contract::obs_guard::LandbaseProvenance]) -> core::result::Result<(), fforest_core::refusal::Refusal>
fn fforest_core::data_contract::provenance::CallerClearance::permits fn(&self, label: &fforest_core::authz::Label) -> bool
fn fforest_core::data_contract::provenance::CallerClearance::public fn() -> Self
fn fforest_core::data_contract::provenance::fold fn(inputs: &[fforest_core::data_contract::provenance::AdmittedInput], clearance: &fforest_core::data_contract::provenance::CallerClearance) -> core::result::Result<fforest_core::data_contract::lane::DataLaneProvenance, fforest_core::refusal::Refusal>
fn fforest_core::data_contract::provenance::is_decision_grade fn(provenance: &fforest_core::data_contract::lane::DataLaneProvenance, has_inputs: bool) -> bool
fn fforest_core::data_contract::provenance::mvc_tier_rank const fn(tier: fforest_core::data_contract::lane::MvcTier) -> u8
fn fforest_core::data_contract::render_notice_txt fn(entries: &[fforest_core::data_contract::lane::NoticeLine]) -> alloc::vec::Vec<u8>
fn fforest_core::data_contract::require_real fn(manifest: &fforest_core::data_contract::lane::ValidationCorpusManifest, landbases: &[fforest_core::data_contract::obs_guard::LandbaseProvenance]) -> core::result::Result<(), fforest_core::refusal::Refusal>
fn fforest_core::data_contract::resolver::Cadence::periods_per_year const fn(self) -> usize
fn fforest_core::data_contract::resolver::NativeSupport::validate fn(&self) -> core::result::Result<(), fforest_core::refusal::Refusal>
fn fforest_core::data_contract::resolver::ProductRecord::validate fn(&self) -> core::result::Result<(), fforest_core::refusal::Refusal>
fn fforest_core::data_contract::resolver::ResolverSourceSpec::validate fn(&self) -> core::result::Result<(), fforest_core::refusal::Refusal>
fn fforest_core::data_contract::resolver::admits_measured fn(method: fforest_core::data_contract::resolver::EvidenceMethod) -> core::result::Result<(), fforest_core::refusal::Refusal>
fn fforest_core::data_contract::resolver::admits_measured_outcome fn(product: &fforest_core::data_contract::resolver::OutcomeProductRecord) -> core::result::Result<(), fforest_core::refusal::Refusal>
fn fforest_core::data_contract::resolver::admits_measured_product fn(product: &fforest_core::data_contract::resolver::ProductRecord) -> core::result::Result<(), fforest_core::refusal::Refusal>
fn fforest_core::data_contract::resolver::decode_resolvers_toml fn(file: &str, bytes: &[u8], known_source_keys: core::option::Option<&alloc::collections::btree::set::BTreeSet<alloc::string::String>>) -> core::result::Result<alloc::vec::Vec<fforest_core::data_contract::resolver::ResolverSourceSpec>, fforest_core::refusal::Refusal>
fn fforest_core::data_contract::resolver::encode_resolvers_toml fn(rows: &[fforest_core::data_contract::resolver::ResolverSourceSpec]) -> core::result::Result<alloc::string::String, fforest_core::refusal::Refusal>
fn fforest_core::data_contract::verbatim_scan fn(member_bytes: &[u8], custody_text: &[u8], max_verbatim_bytes: usize) -> core::result::Result<(), fforest_core::refusal::Refusal>
fn fforest_core::data_contract::verify_export fn(manifest: &fforest_core::data_contract::lane::ValidationCorpusManifest, export: &fforest_core::data_contract::licence_check::ExportBundle, notice: core::option::Option<&fforest_core::data_contract::lane::NoticeBundle>, notice_txt: core::option::Option<&[u8]>, ents: &[fforest_core::data_contract::lane::Entitlement]) -> core::result::Result<fforest_core::data_contract::licence_check::ExportReceipt, fforest_core::refusal::Refusal>
fn fforest_core::data_contract::verify_tombstone_journal fn(bytes: &[u8]) -> core::result::Result<alloc::vec::Vec<fforest_core::data_contract::exchange::TombstoneLine>, fforest_core::refusal::Refusal>
fn fforest_core::evidence_outcome::EvidenceOutcome::as_str const fn(self) -> &'static str
fn fforest_core::evidence_outcome::EvidenceOutcome::blocks_evidence_use const fn(self) -> bool
fn fforest_core::evidence_outcome::EvidenceOutcome::consequence const fn(self) -> &'static str
fn fforest_core::evidence_outcome::KillAssessment::digest fn(&self) -> core::result::Result<fforest_core::ids::Digest32, fforest_core::canonical::Error>
fn fforest_core::evidence_outcome::classify fn(e: &fforest_core::evidence_outcome::BandEvidence) -> fforest_core::evidence_outcome::EvidenceOutcome
fn fforest_core::evidence_outcome::default_practical_band fn() -> fforest_core::units::Interval<fforest_core::units::ratio::Ratio>
fn fforest_core::evidence_outcome::support_digest fn(e: &fforest_core::evidence_outcome::BandEvidence) -> core::result::Result<fforest_core::ids::Digest32, fforest_core::canonical::Error>
fn fforest_core::ids::AccountId::as_str fn(&self) -> &str
fn fforest_core::ids::AccountId::new fn(value: impl core::convert::Into<alloc::string::String>) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::ids::ActionClassId::as_str fn(&self) -> &str
fn fforest_core::ids::ActionClassId::new fn(value: impl core::convert::Into<alloc::string::String>) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::ids::AgentId::as_str fn(&self) -> &str
fn fforest_core::ids::AgentId::new fn(value: impl core::convert::Into<alloc::string::String>) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::ids::AnalysisRegionId::as_str fn(&self) -> &str
fn fforest_core::ids::AnalysisRegionId::new fn(value: impl core::convert::Into<alloc::string::String>) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::ids::Anchor::decode fn(bytes: &[u8]) -> core::result::Result<Self, fforest_core::ids::AnchorError>
fn fforest_core::ids::Anchor::digest fn(&self) -> fforest_core::ids::Digest32
fn fforest_core::ids::Anchor::encode fn(&self) -> alloc::vec::Vec<u8>
fn fforest_core::ids::Anchor::new fn(rows: alloc::vec::Vec<(fforest_core::ids::LedgerCell, u64, fforest_core::ids::Digest32)>) -> core::result::Result<Self, fforest_core::ids::AnchorError>
fn fforest_core::ids::Anchor::rows fn(&self) -> &[(fforest_core::ids::LedgerCell, u64, fforest_core::ids::Digest32)]
fn fforest_core::ids::Anchor::seq_of fn(&self, cell: fforest_core::ids::LedgerCell) -> core::option::Option<(u64, fforest_core::ids::Digest32)>
fn fforest_core::ids::AnchorError::code const fn(&self) -> fforest_core::refusal::RefusalCode
fn fforest_core::ids::AnchorPoint::anchor fn(&self) -> &fforest_core::ids::Anchor
fn fforest_core::ids::AnchorPoint::at fn(&self) -> fforest_core::time::ForestTime
fn fforest_core::ids::AnchorPoint::new fn(at: fforest_core::time::ForestTime, anchor: fforest_core::ids::Anchor, witness: core::option::Option<fforest_core::ids::Digest32>) -> Self
fn fforest_core::ids::AnchorPoint::witness fn(&self) -> core::option::Option<fforest_core::ids::Digest32>
fn fforest_core::ids::AnchorRef::anchor fn(&self) -> &fforest_core::ids::Anchor
fn fforest_core::ids::AnchorRef::at fn(&self) -> fforest_core::time::ForestTime
fn fforest_core::ids::AnchorRef::new fn(point: fforest_core::ids::context::AnchorPoint) -> Self
fn fforest_core::ids::AnchorRef::point fn(&self) -> &fforest_core::ids::context::AnchorPoint
fn fforest_core::ids::AnchorRef::witness fn(&self) -> core::option::Option<fforest_core::ids::Digest32>
fn fforest_core::ids::AssetRef::as_str fn(&self) -> &str
fn fforest_core::ids::AssetRef::new fn(value: impl core::convert::Into<alloc::string::String>) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::ids::BaselineId::as_str fn(&self) -> &str
fn fforest_core::ids::BaselineId::new fn(value: impl core::convert::Into<alloc::string::String>) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::ids::BasketId::as_str fn(&self) -> &str
fn fforest_core::ids::BasketId::new fn(value: impl core::convert::Into<alloc::string::String>) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::ids::BeadId::as_str fn(&self) -> &str
fn fforest_core::ids::BeadId::new fn(value: impl core::convert::Into<alloc::string::String>) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::ids::BlockId::as_str fn(&self) -> &str
fn fforest_core::ids::BlockId::new fn(value: impl core::convert::Into<alloc::string::String>) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::ids::BoundaryId::as_str fn(&self) -> &str
fn fforest_core::ids::BoundaryId::new fn(value: impl core::convert::Into<alloc::string::String>) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::ids::BranchRef::of fn(spec: &fforest_core::ids::BranchSpec) -> Self
fn fforest_core::ids::CardId::as_str fn(&self) -> &str
fn fforest_core::ids::CardId::new fn(value: impl core::convert::Into<alloc::string::String>) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::ids::ClassCommitment::digest fn(&self) -> fforest_core::ids::Digest32
fn fforest_core::ids::ClassCommitment::id fn(&self) -> &str
fn fforest_core::ids::ClassCommitment::new fn(id: impl core::convert::Into<alloc::string::String>, digest: fforest_core::ids::Digest32) -> Self
fn fforest_core::ids::ClusterId::as_str fn(&self) -> &str
fn fforest_core::ids::ClusterId::new fn(value: impl core::convert::Into<alloc::string::String>) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::ids::CodeClassId::as_str fn(&self) -> &str
fn fforest_core::ids::CodeClassId::new fn(value: impl core::convert::Into<alloc::string::String>) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::ids::CodeId::as_str fn(&self) -> &str
fn fforest_core::ids::CodeId::new fn(value: impl core::convert::Into<alloc::string::String>) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::ids::ColumnRef::as_str fn(&self) -> &str
fn fforest_core::ids::ColumnRef::new fn(value: impl core::convert::Into<alloc::string::String>) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::ids::ConditionId::as_str fn(&self) -> &str
fn fforest_core::ids::ConditionId::new fn(value: impl core::convert::Into<alloc::string::String>) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::ids::ContractId::as_str fn(&self) -> &str
fn fforest_core::ids::ContractId::new fn(value: impl core::convert::Into<alloc::string::String>) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::ids::ContractorId::as_str fn(&self) -> &str
fn fforest_core::ids::ContractorId::new fn(value: impl core::convert::Into<alloc::string::String>) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::ids::CoverClassId::as_str fn(&self) -> &str
fn fforest_core::ids::CoverClassId::new fn(value: impl core::convert::Into<alloc::string::String>) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::ids::Digest32::derive fn(context: &'static str, bytes: &[u8]) -> Self
fn fforest_core::ids::Digest32::from_hex_full fn(s: &str) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::ids::Digest32::to_hex fn(self) -> alloc::string::String
fn fforest_core::ids::EdgeId::as_str fn(&self) -> &str
fn fforest_core::ids::EdgeId::new fn(value: impl core::convert::Into<alloc::string::String>) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::ids::EnergyRef::as_str fn(&self) -> &str
fn fforest_core::ids::EnergyRef::new fn(value: impl core::convert::Into<alloc::string::String>) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::ids::EntityId::as_str fn(&self) -> &str
fn fforest_core::ids::EntityId::new fn(value: impl core::convert::Into<alloc::string::String>) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::ids::EstimatorId::as_str fn(&self) -> &str
fn fforest_core::ids::EstimatorId::new fn(value: impl core::convert::Into<alloc::string::String>) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::ids::EvalId::as_str fn(&self) -> &str
fn fforest_core::ids::EvalId::new fn(value: impl core::convert::Into<alloc::string::String>) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::ids::ExternalOpeningId::as_str fn(&self) -> &str
fn fforest_core::ids::ExternalOpeningId::new fn(value: impl core::convert::Into<alloc::string::String>) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::ids::FilerId::as_str fn(&self) -> &str
fn fforest_core::ids::FilerId::new fn(value: impl core::convert::Into<alloc::string::String>) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::ids::Fips::as_str fn(&self) -> &str
fn fforest_core::ids::Fips::new fn(s: &str) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::ids::FormatId::as_str fn(&self) -> &str
fn fforest_core::ids::FormatId::new fn(value: impl core::convert::Into<alloc::string::String>) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::ids::FundId::as_str fn(&self) -> &str
fn fforest_core::ids::FundId::new fn(value: impl core::convert::Into<alloc::string::String>) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::ids::GateId::as_str fn(&self) -> &str
fn fforest_core::ids::GateId::new fn(value: impl core::convert::Into<alloc::string::String>) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::ids::GateRef::as_str fn(&self) -> &str
fn fforest_core::ids::GateRef::new fn(value: impl core::convert::Into<alloc::string::String>) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::ids::GradeId::as_str fn(&self) -> &str
fn fforest_core::ids::GradeId::new fn(value: impl core::convert::Into<alloc::string::String>) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::ids::GridId::as_str fn(&self) -> &str
fn fforest_core::ids::GridId::new fn(value: impl core::convert::Into<alloc::string::String>) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::ids::HostId::as_str fn(&self) -> &str
fn fforest_core::ids::HostId::new fn(value: impl core::convert::Into<alloc::string::String>) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::ids::HumanId::as_str fn(&self) -> &str
fn fforest_core::ids::HumanId::new fn(value: impl core::convert::Into<alloc::string::String>) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::ids::IdError::code const fn(&self) -> fforest_core::refusal::RefusalCode
fn fforest_core::ids::IdRegistryError::code const fn(&self) -> fforest_core::refusal::RefusalCode
fn fforest_core::ids::InstitutionId::as_str fn(&self) -> &str
fn fforest_core::ids::InstitutionId::new fn(value: impl core::convert::Into<alloc::string::String>) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::ids::JobId::as_str fn(&self) -> &str
fn fforest_core::ids::JobId::new fn(value: impl core::convert::Into<alloc::string::String>) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::ids::KernelId::as_str fn(&self) -> &str
fn fforest_core::ids::KernelId::new fn(value: impl core::convert::Into<alloc::string::String>) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::ids::KernelRef::as_str fn(&self) -> &str
fn fforest_core::ids::KernelRef::new fn(value: impl core::convert::Into<alloc::string::String>) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::ids::KillId::as_str fn(&self) -> &str
fn fforest_core::ids::KillId::new fn(value: impl core::convert::Into<alloc::string::String>) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::ids::KillSwitchRef::as_str fn(&self) -> &str
fn fforest_core::ids::KillSwitchRef::new fn(value: impl core::convert::Into<alloc::string::String>) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::ids::LaneId::as_str fn(&self) -> &str
fn fforest_core::ids::LaneId::new fn(value: impl core::convert::Into<alloc::string::String>) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::ids::LedgerCell::get const fn(self) -> u16
fn fforest_core::ids::LedgerCell::new fn(n: u16) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::ids::LoadId::as_str fn(&self) -> &str
fn fforest_core::ids::LoadId::new fn(value: impl core::convert::Into<alloc::string::String>) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::ids::MarketNodeId::as_str fn(&self) -> &str
fn fforest_core::ids::MarketNodeId::new fn(value: impl core::convert::Into<alloc::string::String>) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::ids::MeasurementId::as_str fn(&self) -> &str
fn fforest_core::ids::MeasurementId::new fn(value: impl core::convert::Into<alloc::string::String>) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::ids::MemberId::as_str fn(&self) -> &str
fn fforest_core::ids::MemberId::new fn(value: impl core::convert::Into<alloc::string::String>) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::ids::MethodEditionId::as_str fn(&self) -> &str
fn fforest_core::ids::MethodEditionId::new fn(value: impl core::convert::Into<alloc::string::String>) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::ids::MetricRef::as_str fn(&self) -> &str
fn fforest_core::ids::MetricRef::new fn(value: impl core::convert::Into<alloc::string::String>) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::ids::Milestone::as_str const fn(self) -> &'static str
fn fforest_core::ids::MixRuleId::as_str fn(&self) -> &str
fn fforest_core::ids::MixRuleId::new fn(value: impl core::convert::Into<alloc::string::String>) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::ids::ModelId::as_str fn(&self) -> &str
fn fforest_core::ids::ModelId::new fn(value: impl core::convert::Into<alloc::string::String>) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::ids::NationId::as_str fn(&self) -> &str
fn fforest_core::ids::NationId::new fn(value: impl core::convert::Into<alloc::string::String>) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::ids::NodeId::as_str fn(&self) -> &str
fn fforest_core::ids::NodeId::new fn(value: impl core::convert::Into<alloc::string::String>) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::ids::NodeRef::as_str fn(&self) -> &str
fn fforest_core::ids::NodeRef::new fn(value: impl core::convert::Into<alloc::string::String>) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::ids::OutletRef::as_str fn(&self) -> &str
fn fforest_core::ids::OutletRef::new fn(value: impl core::convert::Into<alloc::string::String>) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::ids::OwnershipId::as_str fn(&self) -> &str
fn fforest_core::ids::OwnershipId::new fn(value: impl core::convert::Into<alloc::string::String>) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::ids::ParcelId::as_str fn(&self) -> &str
fn fforest_core::ids::ParcelId::new fn(value: impl core::convert::Into<alloc::string::String>) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::ids::PartyId::as_str fn(&self) -> &str
fn fforest_core::ids::PartyId::new fn(value: impl core::convert::Into<alloc::string::String>) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::ids::PermitId::as_str fn(&self) -> &str
fn fforest_core::ids::PermitId::new fn(value: impl core::convert::Into<alloc::string::String>) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::ids::PersonId::as_str fn(&self) -> &str
fn fforest_core::ids::PersonId::new fn(value: impl core::convert::Into<alloc::string::String>) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::ids::PlanLineId::as_str fn(&self) -> &str
fn fforest_core::ids::PlanLineId::new fn(value: impl core::convert::Into<alloc::string::String>) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::ids::PlotId::as_str fn(&self) -> &str
fn fforest_core::ids::PlotId::new fn(value: impl core::convert::Into<alloc::string::String>) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::ids::PortfolioId::as_str fn(&self) -> &str
fn fforest_core::ids::PortfolioId::new fn(value: impl core::convert::Into<alloc::string::String>) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::ids::PrincipalId::of fn(principal: &fforest_core::ids::Principal) -> core::result::Result<Self, fforest_core::canonical::Error>
fn fforest_core::ids::ProjectId::as_str fn(&self) -> &str
fn fforest_core::ids::ProjectId::new fn(value: impl core::convert::Into<alloc::string::String>) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::ids::QtpId::as_str fn(&self) -> &str
fn fforest_core::ids::QtpId::new fn(value: impl core::convert::Into<alloc::string::String>) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::ids::QuantityId::as_str fn(&self) -> &str
fn fforest_core::ids::QuantityId::new fn(value: impl core::convert::Into<alloc::string::String>) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::ids::RecipientRef::as_str fn(&self) -> &str
fn fforest_core::ids::RecipientRef::new fn(value: impl core::convert::Into<alloc::string::String>) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::ids::RefClassId::as_str fn(&self) -> &str
fn fforest_core::ids::RefClassId::new fn(value: impl core::convert::Into<alloc::string::String>) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::ids::RefClassRef::as_str fn(&self) -> &str
fn fforest_core::ids::RefClassRef::new fn(value: impl core::convert::Into<alloc::string::String>) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::ids::RegionId::as_str fn(&self) -> &str
fn fforest_core::ids::RegionId::new fn(value: impl core::convert::Into<alloc::string::String>) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::ids::RegionRef::as_str fn(&self) -> &str
fn fforest_core::ids::RegionRef::new fn(value: impl core::convert::Into<alloc::string::String>) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::ids::RegistryRef::as_str fn(&self) -> &str
fn fforest_core::ids::RegistryRef::new fn(value: impl core::convert::Into<alloc::string::String>) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::ids::ReleaseId::as_str fn(&self) -> &str
fn fforest_core::ids::ReleaseId::new fn(value: impl core::convert::Into<alloc::string::String>) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::ids::ReservationId::as_str fn(&self) -> &str
fn fforest_core::ids::ReservationId::new fn(value: impl core::convert::Into<alloc::string::String>) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::ids::ResolverId::as_str fn(&self) -> &str
fn fforest_core::ids::ResolverId::new fn(value: impl core::convert::Into<alloc::string::String>) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::ids::RoleId::as_str fn(&self) -> &str
fn fforest_core::ids::RoleId::new fn(value: impl core::convert::Into<alloc::string::String>) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::ids::RoundingSiteId::as_str fn(&self) -> &str
fn fforest_core::ids::RoundingSiteId::new fn(value: impl core::convert::Into<alloc::string::String>) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::ids::RuleId::as_str fn(&self) -> &str
fn fforest_core::ids::RuleId::new fn(value: impl core::convert::Into<alloc::string::String>) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::ids::SaleId::as_str fn(&self) -> &str
fn fforest_core::ids::SaleId::new fn(value: impl core::convert::Into<alloc::string::String>) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::ids::ScaleTicketRef::as_str fn(&self) -> &str
fn fforest_core::ids::ScaleTicketRef::new fn(value: impl core::convert::Into<alloc::string::String>) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::ids::ScheduleId::as_str fn(&self) -> &str
fn fforest_core::ids::ScheduleId::new fn(value: impl core::convert::Into<alloc::string::String>) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::ids::SchemaId::as_str fn(&self) -> &str
fn fforest_core::ids::SchemaId::new fn(value: impl core::convert::Into<alloc::string::String>) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::ids::SectionId::as_str fn(&self) -> &str
fn fforest_core::ids::SectionId::new fn(value: impl core::convert::Into<alloc::string::String>) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::ids::SectionRef::as_str fn(&self) -> &str
fn fforest_core::ids::SectionRef::new fn(value: impl core::convert::Into<alloc::string::String>) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::ids::SeriesId::as_str fn(&self) -> &str
fn fforest_core::ids::SeriesId::new fn(value: impl core::convert::Into<alloc::string::String>) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::ids::ServiceId::as_str fn(&self) -> &str
fn fforest_core::ids::ServiceId::new fn(value: impl core::convert::Into<alloc::string::String>) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::ids::SessionId::as_str fn(&self) -> &str
fn fforest_core::ids::SessionId::new fn(value: impl core::convert::Into<alloc::string::String>) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::ids::Sha256::from_hex_full fn(s: &str) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::ids::Sha256::to_hex fn(self) -> alloc::string::String
fn fforest_core::ids::SignatureActId::as_str fn(&self) -> &str
fn fforest_core::ids::SignatureActId::new fn(value: impl core::convert::Into<alloc::string::String>) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::ids::SmzId::as_str fn(&self) -> &str
fn fforest_core::ids::SmzId::new fn(value: impl core::convert::Into<alloc::string::String>) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::ids::Snapshot::fetched fn(&self) -> fforest_core::time::ForestTime
fn fforest_core::ids::Snapshot::from_p8 fn(bytes: &[u8]) -> core::result::Result<Self, fforest_core::refusal::Refusal>
fn fforest_core::ids::Snapshot::id fn(&self) -> fforest_core::ids::SnapshotId
fn fforest_core::ids::Snapshot::mirror fn(&self) -> &fforest_core::ids::Principal
fn fforest_core::ids::Snapshot::new fn(source: fforest_core::ids::SourceId, vintage: fforest_core::time::temporal::VintageRef, release: fforest_core::ids::ReleaseId, published: fforest_core::time::evidence::TimeBounds, sha256: fforest_core::ids::Sha256, fetched: fforest_core::time::ForestTime, terms_sha256: fforest_core::ids::Sha256, mirror: fforest_core::ids::Principal) -> core::result::Result<Self, fforest_core::canonical::Error>
fn fforest_core::ids::Snapshot::p8_bytes fn(&self) -> alloc::vec::Vec<u8>
fn fforest_core::ids::Snapshot::published fn(&self) -> fforest_core::time::evidence::TimeBounds
fn fforest_core::ids::Snapshot::release fn(&self) -> &fforest_core::ids::ReleaseId
fn fforest_core::ids::Snapshot::sha256 fn(&self) -> fforest_core::ids::Sha256
fn fforest_core::ids::Snapshot::source fn(&self) -> &fforest_core::ids::SourceId
fn fforest_core::ids::Snapshot::terms_sha256 fn(&self) -> fforest_core::ids::Sha256
fn fforest_core::ids::Snapshot::vintage fn(&self) -> &fforest_core::time::temporal::VintageRef
fn fforest_core::ids::Snapshot::with_witness fn(self, witness: fforest_core::ids::WitnessDigest) -> Self
fn fforest_core::ids::Snapshot::witness fn(&self) -> core::option::Option<fforest_core::ids::WitnessDigest>
fn fforest_core::ids::SoilComponentId::as_str fn(&self) -> &str
fn fforest_core::ids::SoilComponentId::new fn(value: impl core::convert::Into<alloc::string::String>) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::ids::SourceId::as_str fn(&self) -> &str
fn fforest_core::ids::SourceId::new fn(value: impl core::convert::Into<alloc::string::String>) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::ids::SpeciesId::as_str fn(&self) -> &str
fn fforest_core::ids::SpeciesId::new fn(value: impl core::convert::Into<alloc::string::String>) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::ids::StageId::as_str fn(&self) -> &str
fn fforest_core::ids::StageId::new fn(value: impl core::convert::Into<alloc::string::String>) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::ids::StandId::as_str fn(&self) -> &str
fn fforest_core::ids::StandId::new fn(value: impl core::convert::Into<alloc::string::String>) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::ids::StateId::as_str fn(&self) -> &str
fn fforest_core::ids::StateId::new fn(value: impl core::convert::Into<alloc::string::String>) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::ids::StreamId::as_str fn(&self) -> &str
fn fforest_core::ids::StreamId::new fn(value: impl core::convert::Into<alloc::string::String>) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::ids::SurveyId::as_str fn(&self) -> &str
fn fforest_core::ids::SurveyId::new fn(value: impl core::convert::Into<alloc::string::String>) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::ids::TaxRuleId::as_str fn(&self) -> &str
fn fforest_core::ids::TaxRuleId::new fn(value: impl core::convert::Into<alloc::string::String>) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::ids::TenantId::as_str fn(&self) -> &str
fn fforest_core::ids::TenantId::new fn(value: impl core::convert::Into<alloc::string::String>) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::ids::TerrainClassId::as_str fn(&self) -> &str
fn fforest_core::ids::TerrainClassId::new fn(value: impl core::convert::Into<alloc::string::String>) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::ids::TractId::as_str fn(&self) -> &str
fn fforest_core::ids::TractId::new fn(value: impl core::convert::Into<alloc::string::String>) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::ids::TrancheId::as_str fn(&self) -> &str
fn fforest_core::ids::TrancheId::new fn(value: impl core::convert::Into<alloc::string::String>) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::ids::TransferId::as_str fn(&self) -> &str
fn fforest_core::ids::TransferId::new fn(value: impl core::convert::Into<alloc::string::String>) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::ids::TruthCommitment::family fn(&self) -> fforest_core::ids::FamilyDigest
fn fforest_core::ids::TruthCommitment::new fn(family: fforest_core::ids::FamilyDigest, seed_commit: fforest_core::ids::Digest32, sealed_classes: alloc::vec::Vec<fforest_core::ids::context::ClassCommitment>, sealer: fforest_core::ids::HostId) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::ids::TruthCommitment::sealed_classes fn(&self) -> &[fforest_core::ids::context::ClassCommitment]
fn fforest_core::ids::TruthCommitment::sealer fn(&self) -> &fforest_core::ids::HostId
fn fforest_core::ids::TruthCommitment::seed_commit fn(&self) -> fforest_core::ids::Digest32
fn fforest_core::ids::TypedId::as_str fn(&self) -> &str
fn fforest_core::ids::TypedId::new fn(value: impl core::convert::Into<alloc::string::String>) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::ids::Url::as_str fn(&self) -> &str
fn fforest_core::ids::Url::parse fn(s: &str) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::ids::VerbId::as_str fn(&self) -> &str
fn fforest_core::ids::VerbId::new fn(value: impl core::convert::Into<alloc::string::String>) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::ids::WallId::as_str fn(&self) -> &str
fn fforest_core::ids::WallId::new fn(value: impl core::convert::Into<alloc::string::String>) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::ids::WorldKind::join fn(&self, other: &Self) -> core::option::Option<Self>
fn fforest_core::ids::expect_kind fn(parsed: &fforest_core::ids::ParsedId, wanted: &str) -> core::result::Result<(), fforest_core::ids::IdError>
fn fforest_core::ids::load_id_rows fn(toml: &str) -> core::result::Result<alloc::vec::Vec<fforest_core::ids::IdRow>, fforest_core::ids::IdRegistryError>
fn fforest_core::ids::parse_typed fn(s: &str, rows: &[fforest_core::ids::IdRow]) -> core::result::Result<fforest_core::ids::ParsedId, fforest_core::ids::IdError>
fn fforest_core::ids::parse_uint fn(s: &str) -> core::result::Result<u32, fforest_core::ids::IdError>
fn fforest_core::ids::resolve_digest_prefix fn(hex: &str, known: &[fforest_core::ids::Digest32]) -> core::result::Result<fforest_core::ids::Digest32, fforest_core::ids::IdError>
fn fforest_core::ids::valid_key fn(s: &str) -> bool
fn fforest_core::ids::valid_slug fn(s: &str) -> bool
fn fforest_core::kernelctl::CancelProbe::requested fn(&self) -> bool
fn fforest_core::kernelctl::DeterminismClass::certifiable const fn(self) -> bool
fn fforest_core::kernelctl::DeterminismClass::from_name fn(name: &str) -> core::option::Option<Self>
fn fforest_core::kernelctl::DeterminismClass::name const fn(self) -> &'static str
fn fforest_core::kernelctl::DeterminismClass::satisfies const fn(self, required: Self) -> bool
fn fforest_core::kernelctl::Kernel::run fn(&self, ctl: &fforest_core::kernelctl::KernelCtl<'_>, input: &<Self as fforest_core::kernelctl::Kernel>::Input) -> core::result::Result<<Self as fforest_core::kernelctl::Kernel>::Out, fforest_core::kernelctl::KernelStop>
fn fforest_core::kernelctl::KernelCtl::math_path impl<'a> fforest_core::kernelctl::KernelCtl<'a> :: const fn(&self, isa_math_permitted: bool) -> fforest_core::kernelctl::MathPath
fn fforest_core::kernelctl::KernelCtl::meter impl<'a> fforest_core::kernelctl::KernelCtl<'a> :: fn(&self) -> fforest_core::kernelctl::WorkMeter<'a>
fn fforest_core::kernelctl::KernelStop::exit fn(&self) -> fforest_core::refusal::ExitCode
fn fforest_core::kernelctl::WorkBudget::is_empty const fn(self) -> bool
fn fforest_core::kernelctl::WorkMeter::charge impl fforest_core::kernelctl::WorkMeter<'_> :: fn(&mut self, work: fforest_core::kernelctl::WorkBudget) -> core::result::Result<(), fforest_core::kernelctl::KernelStop>
fn fforest_core::kernelctl::WorkMeter::checkpoint impl fforest_core::kernelctl::WorkMeter<'_> :: fn(&mut self) -> core::result::Result<(), fforest_core::kernelctl::KernelStop>
fn fforest_core::kernelctl::WorkMeter::completed_steps impl fforest_core::kernelctl::WorkMeter<'_> :: const fn(&self) -> u64
fn fforest_core::kernelctl::WorkMeter::remaining impl fforest_core::kernelctl::WorkMeter<'_> :: const fn(&self) -> fforest_core::kernelctl::WorkBudget
fn fforest_core::kernelctl::WorkMeter::step_solver_iters impl fforest_core::kernelctl::WorkMeter<'_> :: fn(&mut self, count: u64) -> core::result::Result<(), fforest_core::kernelctl::KernelStop>
fn fforest_core::kernelctl::WorkMeter::step_stand_years impl fforest_core::kernelctl::WorkMeter<'_> :: fn(&mut self, count: u64) -> core::result::Result<(), fforest_core::kernelctl::KernelStop>
fn fforest_core::kernelctl::draw_key fn(replicate: &fforest_core::rand::PhiloxKey, identity: &fforest_core::rand::PhiloxKey) -> fforest_core::rand::PhiloxKey
fn fforest_core::kernelctl::math_path const fn(class: fforest_core::kernelctl::DeterminismClass, isa_math_permitted: bool) -> fforest_core::kernelctl::MathPath
fn fforest_core::lift::det::acos fn(x: f64) -> f64
fn fforest_core::lift::det::asin fn(x: f64) -> f64
fn fforest_core::lift::det::atan fn(x: f64) -> f64
fn fforest_core::lift::det::atan2 fn(y: f64, x: f64) -> f64
fn fforest_core::lift::det::cos fn(x: f64) -> f64
fn fforest_core::lift::det::erf fn(x: f64) -> f64
fn fforest_core::lift::det::erfc fn(x: f64) -> f64
fn fforest_core::lift::det::exp fn(x: f64) -> f64
fn fforest_core::lift::det::expm1 fn(x: f64) -> f64
fn fforest_core::lift::det::hypot fn(x: f64, y: f64) -> f64
fn fforest_core::lift::det::ln fn(x: f64) -> f64
fn fforest_core::lift::det::pow fn(x: f64, y: f64) -> f64
fn fforest_core::lift::det::pow_ulp_budget fn(x: f64, y: f64) -> u64
fn fforest_core::lift::det::powi fn(x: f64, n: i32) -> f64
fn fforest_core::lift::det::sin fn(x: f64) -> f64
fn fforest_core::lift::det::sin_cos fn(x: f64) -> (f64, f64)
fn fforest_core::lift::det::sin_cos_dd fn(angle: fforest_core::lift::dd::Dd) -> (fforest_core::lift::dd::Dd, fforest_core::lift::dd::Dd)
fn fforest_core::lift::det::sqrt fn(x: f64) -> f64
fn fforest_core::lift::det::tan fn(x: f64) -> f64
fn fforest_core::lift::det::tanh fn(x: f64) -> f64
fn fforest_core::lift::eft::quick_two_sum fn(a: f64, b: f64) -> (f64, f64)
fn fforest_core::lift::eft::two_prod fn(a: f64, b: f64) -> (f64, f64)
fn fforest_core::lift::eft::two_sum fn(a: f64, b: f64) -> (f64, f64)
fn fforest_core::lift::hash::Blake3::finalize fn(&self) -> fforest_core::lift::hash::ContentHash
fn fforest_core::lift::hash::Blake3::new fn() -> Self
fn fforest_core::lift::hash::Blake3::update fn(&mut self, input: &[u8])
fn fforest_core::lift::hash::ContentHash::as_bytes fn(&self) -> &[u8; 32]
fn fforest_core::lift::hash::ContentHash::from_hex fn(s: &str) -> core::option::Option<fforest_core::lift::hash::ContentHash>
fn fforest_core::lift::hash::ContentHash::from_slice fn(bytes: &[u8]) -> core::option::Option<fforest_core::lift::hash::ContentHash>
fn fforest_core::lift::hash::ContentHash::to_hex fn(&self) -> alloc::string::String
fn fforest_core::lift::hash::DomainHasher::finalize fn(&self) -> fforest_core::lift::hash::ContentHash
fn fforest_core::lift::hash::DomainHasher::new fn(domain: &str) -> Self
fn fforest_core::lift::hash::DomainHasher::update fn(&mut self, chunk: &[u8])
fn fforest_core::lift::hash::hash_bytes fn(bytes: &[u8]) -> fforest_core::lift::hash::ContentHash
fn fforest_core::lift::hash::hash_domain fn(domain: &str, payload: &[u8]) -> fforest_core::lift::hash::ContentHash
fn fforest_core::lift::philox::philox4x32_10 fn(ctr: [u32; 4], key: [u32; 2]) -> [u32; 4]
fn fforest_core::lift::philox::philox4x32_10_batch fn<const L: usize>(ctr: &[[u32; 4]; L], key: [u32; 2]) -> [[u32; 4]; L]
fn fforest_core::lift::qmc::Sobol::dim fn(&self) -> usize
fn fforest_core::lift::qmc::Sobol::new fn(dim: usize) -> fforest_core::lift::qmc::Sobol
fn fforest_core::lift::qmc::Sobol::point fn(&self, n: u32, out: &mut [f64])
fn fforest_core::lift::qmc::Sobol::point_with_owen_scramble fn(&self, n: u32, out: &mut [f64], seed: u64)
fn fforest_core::lift::qmc::Sobol::points fn(&self, n: u32) -> alloc::vec::Vec<f64>
fn fforest_core::lift::qmc::Sobol::scrambled fn(dim: usize, seed: u64) -> fforest_core::lift::qmc::Sobol
fn fforest_core::math::ln_bounds fn(value: &fforest_core::money::wide::WideFrac, precision_bits: u16, work: &mut fforest_core::money::wide::WorkBudget) -> core::result::Result<fforest_core::math::RationalBounds, fforest_core::money::wide::WideError>
fn fforest_core::math::sqrt_bounds fn(value: &fforest_core::money::wide::WideFrac, precision_bits: u16, work: &mut fforest_core::money::wide::WorkBudget) -> core::result::Result<fforest_core::math::RationalBounds, fforest_core::money::wide::WideError>
fn fforest_core::money::DayCount::year_fraction fn(self, start: fforest_core::time::ForestTime, end: fforest_core::time::ForestTime) -> core::result::Result<fforest_core::time::YearFraction, fforest_core::time::day_count::DayCountError>
fn fforest_core::money::DayCount::year_fraction_dates fn(self, start: fforest_core::time::CivilDate, end: fforest_core::time::CivilDate) -> core::result::Result<fforest_core::time::YearFraction, fforest_core::time::day_count::DayCountError>
fn fforest_core::money::DiscountRecord::digest fn(&self) -> core::result::Result<fforest_core::ids::Digest32, fforest_core::canonical::Error>
fn fforest_core::money::DiscoveryEstimate::as_f64 const fn(self) -> f64
fn fforest_core::money::DiscoveryEstimate::to_bits const fn(self) -> u64
fn fforest_core::money::FaUnitScales::from_rows fn(rows: impl core::iter::traits::collect::IntoIterator<Item = (fforest_core::money::amount::FaUnitRef, u8)>) -> core::result::Result<Self, fforest_core::money::MoneyError>
fn fforest_core::money::FaUnitScales::scale fn(&self, unit: &fforest_core::money::amount::FaUnitRef) -> core::result::Result<u8, fforest_core::money::MoneyError>
fn fforest_core::money::FxRateTypeId::as_str fn(&self) -> &str
fn fforest_core::money::FxRateTypeId::new fn(value: impl core::convert::Into<alloc::string::String>) -> core::result::Result<Self, fforest_core::money::MoneyError>
fn fforest_core::money::Money::checked_add fn(&self, rhs: &Self, book: &fforest_core::money::basis::MoneyBasisBook, fa: &fforest_core::money::amount::FaUnitScales) -> core::result::Result<Self, fforest_core::money::MoneyError>
fn fforest_core::money::Money::checked_neg fn(&self, book: &fforest_core::money::basis::MoneyBasisBook, fa: &fforest_core::money::amount::FaUnitScales) -> core::result::Result<Self, fforest_core::money::MoneyError>
fn fforest_core::money::Money::checked_sub fn(&self, rhs: &Self, book: &fforest_core::money::basis::MoneyBasisBook, fa: &fforest_core::money::amount::FaUnitScales) -> core::result::Result<Self, fforest_core::money::MoneyError>
fn fforest_core::money::Money::cmp_value fn(&self, rhs: &Self, book: &fforest_core::money::basis::MoneyBasisBook, fa: &fforest_core::money::amount::FaUnitScales) -> core::result::Result<core::cmp::Ordering, fforest_core::money::MoneyError>
fn fforest_core::money::Money::from_fraction fn(value: &fforest_core::money::wide::WideFrac, unit: fforest_core::money::amount::FaUnitRef, basis: fforest_core::money::basis::MoneyBasisId, rounding: core::option::Option<&fforest_core::money::Rounding>, book: &fforest_core::money::basis::MoneyBasisBook, fa: &fforest_core::money::amount::FaUnitScales, work: &mut fforest_core::money::wide::WorkBudget) -> core::result::Result<(Self, fforest_core::money::amount::MoneyRoundingRecord), fforest_core::money::MoneyError>
fn fforest_core::money::Money::from_minor_units fn(mantissa: i128, unit: fforest_core::money::amount::FaUnitRef, basis: fforest_core::money::basis::MoneyBasisId, book: &fforest_core::money::basis::MoneyBasisBook, fa: &fforest_core::money::amount::FaUnitScales) -> core::result::Result<Self, fforest_core::money::MoneyError>
fn fforest_core::money::Money::scale fn(&self, fa: &fforest_core::money::amount::FaUnitScales) -> core::result::Result<u8, fforest_core::money::MoneyError>
fn fforest_core::money::MoneyBasis::id fn(&self) -> core::result::Result<fforest_core::money::basis::MoneyBasisId, fforest_core::canonical::Error>
fn fforest_core::money::MoneyBasisBook::get fn(&self, id: fforest_core::money::basis::MoneyBasisId) -> core::result::Result<&fforest_core::money::basis::MoneyBasis, fforest_core::money::MoneyError>
fn fforest_core::money::MoneyBasisBook::insert fn(&mut self, id: fforest_core::money::basis::MoneyBasisId, basis: fforest_core::money::basis::MoneyBasis) -> core::result::Result<(), fforest_core::money::MoneyError>
fn fforest_core::money::MoneyBasisBook::intern fn(&mut self, basis: fforest_core::money::basis::MoneyBasis) -> core::result::Result<fforest_core::money::basis::MoneyBasisId, fforest_core::money::MoneyError>
fn fforest_core::money::MoneyError::code fn(&self) -> fforest_core::refusal::RefusalCode
fn fforest_core::money::Rounding::validate fn(&self) -> core::result::Result<(), fforest_core::units::UnitsError>
fn fforest_core::money::RoundingRule::from_id const fn(id: u8) -> core::option::Option<Self>
fn fforest_core::money::discount::DiscountError::code fn(&self) -> fforest_core::refusal::RefusalCode
fn fforest_core::money::discount::DiscountRecord::digest fn(&self) -> core::result::Result<fforest_core::ids::Digest32, fforest_core::canonical::Error>
fn fforest_core::money::discount::discount fn(flows: &[fforest_core::money::amount::DatedCash], rate: &fforest_core::money::discount::RateClaim, book: &fforest_core::money::basis::MoneyBasisBook, fa: &fforest_core::money::amount::FaUnitScales, rounding: core::option::Option<&fforest_core::money::Rounding>, work_limit: u64) -> core::result::Result<fforest_core::money::discount::DiscountOutcome, fforest_core::money::discount::DiscountError>
fn fforest_core::money::discount::discount_terms fn(legs: &[fforest_core::money::discount::DiscountLeg], rate: fforest_core::units::ratio::Ratio, compounding: fforest_core::money::discount::Compounding, rounding: &fforest_core::money::Rounding, work_limit: u64) -> core::result::Result<fforest_core::money::discount::DiscountRecord, fforest_core::money::discount::DiscountError>
fn fforest_core::money::discover_continuous fn(cash: &fforest_core::money::amount::Money, rho: &fforest_core::units::ratio::Ratio, t: fforest_core::time::YearFraction, fa: &fforest_core::money::amount::FaUnitScales) -> core::result::Result<fforest_core::money::fx::DiscoveryEstimate, fforest_core::money::MoneyError>
fn fforest_core::money::fa_laws::parse_fa_units_toml fn(bytes: &[u8]) -> core::result::Result<fforest_core::money::amount::FaUnitScales, fforest_core::money::MoneyError>
fn fforest_core::money::fa_laws::pinned_fa_unit_scales fn() -> fforest_core::money::amount::FaUnitScales
fn fforest_core::money::fa_laws::verify_pinned_fa_tables fn() -> core::result::Result<fforest_core::money::fa_laws::FaLawsCheck, fforest_core::money::MoneyError>
fn fforest_core::money::fx::DiscoveryEstimate::as_f64 const fn(self) -> f64
fn fforest_core::money::fx::DiscoveryEstimate::to_bits const fn(self) -> u64
fn fforest_core::money::fx::FxRateTypeId::as_str fn(&self) -> &str
fn fforest_core::money::fx::FxRateTypeId::new fn(value: impl core::convert::Into<alloc::string::String>) -> core::result::Result<Self, fforest_core::money::MoneyError>
fn fforest_core::money::fx::discover_continuous fn(cash: &fforest_core::money::amount::Money, rho: &fforest_core::units::ratio::Ratio, t: fforest_core::time::YearFraction, fa: &fforest_core::money::amount::FaUnitScales) -> core::result::Result<fforest_core::money::fx::DiscoveryEstimate, fforest_core::money::MoneyError>
fn fforest_core::money::fx::rebase_fx fn(cash: &fforest_core::money::amount::DatedCash, fx: &fforest_core::money::fx::FxClaim, rounding: core::option::Option<&fforest_core::money::Rounding>, book: &fforest_core::money::basis::MoneyBasisBook, fa: &fforest_core::money::amount::FaUnitScales, work: &mut fforest_core::money::wide::WorkBudget) -> core::result::Result<(fforest_core::money::amount::DatedCash, fforest_core::money::amount::MoneyRoundingRecord), fforest_core::money::MoneyError>
fn fforest_core::money::fx::round_interval_outward fn(lo: &fforest_core::money::wide::WideFrac, hi: &fforest_core::money::wide::WideFrac, unit: &fforest_core::money::amount::FaUnitRef, basis: fforest_core::money::basis::MoneyBasisId, site: fforest_core::ids::RoundingSiteId, book: &fforest_core::money::basis::MoneyBasisBook, fa: &fforest_core::money::amount::FaUnitScales, work: &mut fforest_core::money::wide::WorkBudget) -> core::result::Result<(fforest_core::money::amount::Money, fforest_core::money::amount::Money, fforest_core::money::amount::MoneyRoundingRecord, fforest_core::money::amount::MoneyRoundingRecord), fforest_core::money::MoneyError>
fn fforest_core::money::post::post fn(legs: &[(fforest_core::money::post::LegId, fforest_core::money::wide::WideFrac)], unit: &fforest_core::money::amount::FaUnitRef, basis: fforest_core::money::basis::MoneyBasisId, site: fforest_core::ids::RoundingSiteId, book: &fforest_core::money::basis::MoneyBasisBook, fa: &fforest_core::money::amount::FaUnitScales, work: &mut fforest_core::money::wide::WorkBudget) -> core::result::Result<fforest_core::money::post::Posting, fforest_core::money::post::PostingError>
fn fforest_core::money::post::post_mandated_lines fn(lines: &[fforest_core::money::post::MandatedLine], unit: &fforest_core::money::amount::FaUnitRef, basis: fforest_core::money::basis::MoneyBasisId, total_site: fforest_core::ids::RoundingSiteId, book: &fforest_core::money::basis::MoneyBasisBook, fa: &fforest_core::money::amount::FaUnitScales, work: &mut fforest_core::money::wide::WorkBudget) -> core::result::Result<fforest_core::money::post::MandatedPosting, fforest_core::money::post::PostingError>
fn fforest_core::money::rebase_fx fn(cash: &fforest_core::money::amount::DatedCash, fx: &fforest_core::money::fx::FxClaim, rounding: core::option::Option<&fforest_core::money::Rounding>, book: &fforest_core::money::basis::MoneyBasisBook, fa: &fforest_core::money::amount::FaUnitScales, work: &mut fforest_core::money::wide::WorkBudget) -> core::result::Result<(fforest_core::money::amount::DatedCash, fforest_core::money::amount::MoneyRoundingRecord), fforest_core::money::MoneyError>
fn fforest_core::money::round_interval_outward fn(lo: &fforest_core::money::wide::WideFrac, hi: &fforest_core::money::wide::WideFrac, unit: &fforest_core::money::amount::FaUnitRef, basis: fforest_core::money::basis::MoneyBasisId, site: fforest_core::ids::RoundingSiteId, book: &fforest_core::money::basis::MoneyBasisBook, fa: &fforest_core::money::amount::FaUnitScales, work: &mut fforest_core::money::wide::WorkBudget) -> core::result::Result<(fforest_core::money::amount::Money, fforest_core::money::amount::Money, fforest_core::money::amount::MoneyRoundingRecord, fforest_core::money::amount::MoneyRoundingRecord), fforest_core::money::MoneyError>
fn fforest_core::money::wide::WideError::code const fn(&self) -> fforest_core::refusal::RefusalCode
fn fforest_core::money::wide::WideError::refusal fn(&self) -> fforest_core::refusal::Refusal
fn fforest_core::money::wide::WideFrac::abs fn(&self) -> Self
fn fforest_core::money::wide::WideFrac::add fn(&self, other: &Self, work: &mut fforest_core::money::wide::WorkBudget) -> core::result::Result<Self, fforest_core::money::wide::WideError>
fn fforest_core::money::wide::WideFrac::cmp fn(&self, other: &Self, work: &mut fforest_core::money::wide::WorkBudget) -> core::result::Result<core::cmp::Ordering, fforest_core::money::wide::WideError>
fn fforest_core::money::wide::WideFrac::denominator fn(&self) -> &fforest_core::money::wide::WideInt
fn fforest_core::money::wide::WideFrac::div fn(&self, other: &Self, work: &mut fforest_core::money::wide::WorkBudget) -> core::result::Result<Self, fforest_core::money::wide::WideError>
fn fforest_core::money::wide::WideFrac::from_bytes fn(bytes: &[u8], work: &mut fforest_core::money::wide::WorkBudget) -> core::result::Result<Self, fforest_core::money::wide::WideError>
fn fforest_core::money::wide::WideFrac::from_ratio fn(value: fforest_core::units::ratio::Ratio) -> Self
fn fforest_core::money::wide::WideFrac::integer fn(value: i128) -> Self
fn fforest_core::money::wide::WideFrac::is_negative fn(&self) -> bool
fn fforest_core::money::wide::WideFrac::is_zero fn(&self) -> bool
fn fforest_core::money::wide::WideFrac::mul fn(&self, other: &Self, work: &mut fforest_core::money::wide::WorkBudget) -> core::result::Result<Self, fforest_core::money::wide::WideError>
fn fforest_core::money::wide::WideFrac::negated fn(&self) -> Self
fn fforest_core::money::wide::WideFrac::new fn(num: fforest_core::money::wide::WideInt, den: fforest_core::money::wide::WideInt, work: &mut fforest_core::money::wide::WorkBudget) -> core::result::Result<Self, fforest_core::money::wide::WideError>
fn fforest_core::money::wide::WideFrac::numerator fn(&self) -> &fforest_core::money::wide::WideInt
fn fforest_core::money::wide::WideFrac::pow fn(&self, exponent: i128, work: &mut fforest_core::money::wide::WorkBudget) -> core::result::Result<Self, fforest_core::money::wide::WideError>
fn fforest_core::money::wide::WideFrac::round fn(&self, rule: fforest_core::money::RoundingRule, work: &mut fforest_core::money::wide::WorkBudget) -> core::result::Result<i128, fforest_core::money::wide::WideError>
fn fforest_core::money::wide::WideFrac::sub fn(&self, other: &Self, work: &mut fforest_core::money::wide::WorkBudget) -> core::result::Result<Self, fforest_core::money::wide::WideError>
fn fforest_core::money::wide::WideFrac::to_bytes fn(&self) -> alloc::vec::Vec<u8>
fn fforest_core::money::wide::WideInt::abs fn(&self) -> Self
fn fforest_core::money::wide::WideInt::add fn(&self, other: &Self, work: &mut fforest_core::money::wide::WorkBudget) -> core::result::Result<Self, fforest_core::money::wide::WideError>
fn fforest_core::money::wide::WideInt::bit_len fn(&self) -> usize
fn fforest_core::money::wide::WideInt::cmp fn(&self, other: &Self, work: &mut fforest_core::money::wide::WorkBudget) -> core::result::Result<core::cmp::Ordering, fforest_core::money::wide::WideError>
fn fforest_core::money::wide::WideInt::div_rem fn(&self, den: &Self, work: &mut fforest_core::money::wide::WorkBudget) -> core::result::Result<(Self, Self), fforest_core::money::wide::WideError>
fn fforest_core::money::wide::WideInt::from_bytes fn(bytes: &[u8]) -> core::result::Result<Self, fforest_core::money::wide::WideError>
fn fforest_core::money::wide::WideInt::from_i128 fn(n: i128) -> Self
fn fforest_core::money::wide::WideInt::from_u128 fn(n: u128) -> Self
fn fforest_core::money::wide::WideInt::gcd fn(&self, other: &Self, work: &mut fforest_core::money::wide::WorkBudget) -> core::result::Result<Self, fforest_core::money::wide::WideError>
fn fforest_core::money::wide::WideInt::is_negative fn(&self) -> bool
fn fforest_core::money::wide::WideInt::is_zero fn(&self) -> bool
fn fforest_core::money::wide::WideInt::limb_count fn(&self) -> usize
fn fforest_core::money::wide::WideInt::mul fn(&self, other: &Self, work: &mut fforest_core::money::wide::WorkBudget) -> core::result::Result<Self, fforest_core::money::wide::WideError>
fn fforest_core::money::wide::WideInt::negated fn(&self) -> Self
fn fforest_core::money::wide::WideInt::pow fn(&self, exponent: u128, work: &mut fforest_core::money::wide::WorkBudget) -> core::result::Result<Self, fforest_core::money::wide::WideError>
fn fforest_core::money::wide::WideInt::shl fn(&self, bits: usize, work: &mut fforest_core::money::wide::WorkBudget) -> core::result::Result<Self, fforest_core::money::wide::WideError>
fn fforest_core::money::wide::WideInt::sub fn(&self, other: &Self, work: &mut fforest_core::money::wide::WorkBudget) -> core::result::Result<Self, fforest_core::money::wide::WideError>
fn fforest_core::money::wide::WideInt::to_bytes fn(&self) -> alloc::vec::Vec<u8>
fn fforest_core::money::wide::WideInt::to_i128 fn(&self) -> core::result::Result<i128, fforest_core::money::wide::WideError>
fn fforest_core::money::wide::WorkBudget::limit const fn(&self) -> u64
fn fforest_core::money::wide::WorkBudget::new fn(limit: u64) -> core::result::Result<Self, fforest_core::money::wide::WideError>
fn fforest_core::money::wide::WorkBudget::used const fn(&self) -> u64
fn fforest_core::rand::DrawIdentity::canonical_bytes fn(&self) -> core::result::Result<alloc::vec::Vec<u8>, fforest_core::rand::DrawIdentityError>
fn fforest_core::rand::PhiloxKey::canonical_bytes fn(self) -> [u8; 16]
fn fforest_core::rand::PhiloxKey::derive fn(id: &fforest_core::rand::DrawIdentity, kernel_word: u32) -> core::result::Result<Self, fforest_core::rand::DrawIdentityError>
fn fforest_core::rand::PhiloxKey::key12 fn(self) -> [u8; 12]
fn fforest_core::rand::draw fn(key: &fforest_core::rand::PhiloxKey, i: u64) -> [u32; 4]
fn fforest_core::rand::draw_u64 fn(key: &fforest_core::rand::PhiloxKey, i: u64) -> u64
fn fforest_core::rand::seed_root fn(domain: &str, kernel_word: u32) -> (fforest_core::ids::Digest32, fforest_core::rand::PhiloxKey)
fn fforest_core::refusal::Arg::as_str fn(&self) -> &str
fn fforest_core::refusal::Arg::new fn(value: impl core::convert::Into<alloc::string::String>) -> core::result::Result<Self, fforest_core::refusal::RefusalError>
fn fforest_core::refusal::ArgName::as_str fn(&self) -> &str
fn fforest_core::refusal::ArgName::new fn(value: impl core::convert::Into<alloc::string::String>) -> core::result::Result<Self, fforest_core::refusal::RefusalError>
fn fforest_core::refusal::CeilingId::as_str fn(&self) -> &str
fn fforest_core::refusal::CeilingId::new fn(value: impl core::convert::Into<alloc::string::String>) -> core::result::Result<Self, fforest_core::refusal::RefusalError>
fn fforest_core::refusal::CommandRef::validate_for fn(&self, verbs: &fforest_core::refusal::commands::VerbTable) -> core::result::Result<(), fforest_core::refusal::RefusalError>
fn fforest_core::refusal::ConservationContext::bases fn(&self) -> &fforest_core::units::BasisSet
fn fforest_core::refusal::ConservationContext::kind fn(&self) -> fforest_core::refusal::conservation::ConservationKind
fn fforest_core::refusal::ConservationContext::residual fn(&self) -> &fforest_core::money::wide::WideFrac
fn fforest_core::refusal::ConservationContext::tolerance fn(&self) -> fforest_core::units::exact::ExactQty
fn fforest_core::refusal::ConservationContext::unit_definition fn(&self) -> &fforest_core::units::unit_registry::UnitRow
fn fforest_core::refusal::ConservationKind::as_str const fn(self) -> &'static str
fn fforest_core::refusal::DocAnchor::as_str fn(&self) -> &str
fn fforest_core::refusal::DocAnchor::new fn(value: impl core::convert::Into<alloc::string::String>) -> core::result::Result<Self, fforest_core::refusal::RefusalError>
fn fforest_core::refusal::ExitCode::new fn(value: u8) -> core::result::Result<Self, fforest_core::refusal::RefusalError>
fn fforest_core::refusal::IdPrefix::as_str fn(&self) -> &str
fn fforest_core::refusal::IdPrefix::new fn(value: impl core::convert::Into<alloc::string::String>) -> core::result::Result<Self, fforest_core::refusal::RefusalError>
fn fforest_core::refusal::Locator::as_str fn(&self) -> &str
fn fforest_core::refusal::Locator::new fn(value: impl core::convert::Into<alloc::string::String>) -> core::result::Result<Self, fforest_core::refusal::RefusalError>
fn fforest_core::refusal::Milestone::parse fn(value: &str) -> core::result::Result<Self, fforest_core::refusal::RefusalError>
fn fforest_core::refusal::Refusal::alternatives fn(&self) -> &[fforest_core::refusal::CommandRef]
fn fforest_core::refusal::Refusal::at fn(code: fforest_core::refusal::RefusalCode, where_: impl core::convert::Into<alloc::string::String>) -> core::result::Result<Self, fforest_core::refusal::RefusalError>
fn fforest_core::refusal::Refusal::availability_lookahead fn(record: &fforest_core::time::temporal::RecordRef, available: &fforest_core::time::evidence::TimeBounds, decision: fforest_core::time::ForestTime) -> core::result::Result<Self, fforest_core::refusal::RefusalError>
fn fforest_core::refusal::Refusal::builder fn(code: fforest_core::refusal::RefusalCode, where_: fforest_core::refusal::Locator, why: fforest_core::ids::RegistryRef) -> core::result::Result<fforest_core::refusal::RefusalBuilder<'static>, fforest_core::refusal::RefusalError>
fn fforest_core::refusal::Refusal::builder_at fn(code: fforest_core::refusal::RefusalCode, where_: impl core::convert::Into<alloc::string::String>) -> core::result::Result<fforest_core::refusal::RefusalBuilder<'static>, fforest_core::refusal::RefusalError>
fn fforest_core::refusal::Refusal::builder_with fn<'a>(code: fforest_core::refusal::RefusalCode, where_: fforest_core::refusal::Locator, why: fforest_core::ids::RegistryRef, verbs: &'a fforest_core::refusal::commands::VerbTable) -> core::result::Result<fforest_core::refusal::RefusalBuilder<'a>, fforest_core::refusal::RefusalError>
fn fforest_core::refusal::Refusal::calendar_boundary_mismatch fn(calendar: fforest_core::time::calendar::CalendarRef<'_>, declared: &fforest_core::time::calendar::AggregatePeriod) -> core::result::Result<Self, fforest_core::refusal::RefusalError>
fn fforest_core::refusal::Refusal::calibration_required fn(lane: &str, resolutions_needed: u32) -> core::result::Result<Self, fforest_core::refusal::RefusalError>
fn fforest_core::refusal::Refusal::check_conservation_code fn(owner: core::option::Option<fforest_core::refusal::RefusalCode>) -> core::result::Result<fforest_core::refusal::RefusalCode, fforest_core::refusal::RefusalError>
fn fforest_core::refusal::Refusal::code fn(&self) -> fforest_core::refusal::RefusalCode
fn fforest_core::refusal::Refusal::conflicted_sources fn(claim_a: fforest_core::ids::Digest32, claim_b: fforest_core::ids::Digest32) -> core::result::Result<Self, fforest_core::refusal::RefusalError>
fn fforest_core::refusal::Refusal::conservation_context fn(&self) -> core::result::Result<core::option::Option<fforest_core::refusal::conservation::ConservationContext>, fforest_core::refusal::RefusalError>
fn fforest_core::refusal::Refusal::conservation_residual fn(kind: fforest_core::refusal::conservation::ConservationKind, residual: &fforest_core::money::wide::WideFrac, tolerance: &fforest_core::units::bound::ExactValue, owner: core::option::Option<fforest_core::refusal::RefusalCode>) -> core::result::Result<Self, fforest_core::refusal::RefusalError>
fn fforest_core::refusal::Refusal::docs fn(&self) -> &fforest_core::refusal::DocAnchor
fn fforest_core::refusal::Refusal::domain_range_edge fn(field: &str, lo: &str, hi: &str) -> core::result::Result<Self, fforest_core::refusal::RefusalError>
fn fforest_core::refusal::Refusal::ensemble_space_mismatch fn(space_a: fforest_core::ids::RealizationSpaceId, space_b: fforest_core::ids::RealizationSpaceId, first_misaligned_r: u64) -> core::result::Result<Self, fforest_core::refusal::RefusalError>
fn fforest_core::refusal::Refusal::exit fn(&self) -> fforest_core::refusal::ExitCode
fn fforest_core::refusal::Refusal::fix_cmd fn(&self) -> core::option::Option<&fforest_core::refusal::CommandRef>
fn fforest_core::refusal::Refusal::fix_hint fn(&self) -> &str
fn fforest_core::refusal::Refusal::from_canonical_with fn(bytes: &[u8], verbs: &fforest_core::refusal::commands::VerbTable) -> core::result::Result<Self, fforest_core::canonical::Error>
fn fforest_core::refusal::Refusal::new fn(code: fforest_core::refusal::RefusalCode, where_: fforest_core::refusal::Locator, why: fforest_core::ids::RegistryRef) -> core::result::Result<Self, fforest_core::refusal::RefusalError>
fn fforest_core::refusal::Refusal::non_identifiable fn(measurement: &str) -> core::result::Result<Self, fforest_core::refusal::RefusalError>
fn fforest_core::refusal::Refusal::not_observable fn(effort: &str) -> core::result::Result<Self, fforest_core::refusal::RefusalError>
fn fforest_core::refusal::Refusal::redacted_input fn(aggregate: &str) -> core::result::Result<Self, fforest_core::refusal::RefusalError>
fn fforest_core::refusal::Refusal::requires_input fn(&self) -> &[fforest_core::refusal::InputNeed]
fn fforest_core::refusal::Refusal::retry_after_s fn(&self) -> core::option::Option<u32>
fn fforest_core::refusal::Refusal::retryable fn(&self) -> bool
fn fforest_core::refusal::Refusal::stale_refs fn(&self) -> &[fforest_core::refusal::StaleRef]
fn fforest_core::refusal::Refusal::to_canonical_with fn(&self, verbs: &fforest_core::refusal::commands::VerbTable) -> core::result::Result<alloc::vec::Vec<u8>, fforest_core::canonical::Error>
fn fforest_core::refusal::Refusal::unbudgeted_unknowns fn(reason: &str, family: &str, verbs: &fforest_core::refusal::commands::VerbTable) -> core::result::Result<Self, fforest_core::refusal::RefusalError>
fn fforest_core::refusal::Refusal::unpinned_log_rule fn(family: &str, edition: &str) -> core::result::Result<Self, fforest_core::refusal::RefusalError>
fn fforest_core::refusal::Refusal::what fn(&self) -> &str
fn fforest_core::refusal::Refusal::where_ fn(&self) -> &fforest_core::refusal::Locator
fn fforest_core::refusal::Refusal::why fn(&self) -> &fforest_core::ids::RegistryRef
fn fforest_core::refusal::RefusalBuilder::build impl fforest_core::refusal::RefusalBuilder<'_> :: fn(self) -> core::result::Result<fforest_core::refusal::Refusal, fforest_core::refusal::RefusalError>
fn fforest_core::refusal::RefusalBuilder::held impl fforest_core::refusal::RefusalBuilder<'_> :: fn(self, name: impl core::convert::Into<alloc::string::String>, id: fforest_core::ids::TypedId) -> core::result::Result<Self, fforest_core::refusal::RefusalError>
fn fforest_core::refusal::RefusalBuilder::role_required impl fforest_core::refusal::RefusalBuilder<'_> :: fn(self, role: fforest_core::ids::RoleId, verb: fforest_core::ids::VerbId) -> core::result::Result<Self, fforest_core::refusal::RefusalError>
fn fforest_core::refusal::RefusalBuilder::stale impl fforest_core::refusal::RefusalBuilder<'_> :: fn(self, reference: fforest_core::refusal::StaleRef) -> core::result::Result<Self, fforest_core::refusal::RefusalError>
fn fforest_core::refusal::RefusalBuilder::typo impl fforest_core::refusal::RefusalBuilder<'_> :: fn(self, verb: fforest_core::ids::VerbId, token: &str) -> core::result::Result<Self, fforest_core::refusal::RefusalError>
fn fforest_core::refusal::RefusalCode::is_retired fn(self) -> bool
fn fforest_core::refusal::RefusalCode::parse fn(value: &str) -> core::result::Result<Self, fforest_core::refusal::RefusalError>
fn fforest_core::refusal::VerbKind::parse fn(value: &str) -> core::result::Result<Self, fforest_core::refusal::RefusalError>
fn fforest_core::refusal::VerbTable::ceiling fn(&self) -> fforest_core::refusal::commands::Milestone
fn fforest_core::refusal::VerbTable::embedded fn() -> &'static Self
fn fforest_core::refusal::VerbTable::from_toml fn(source: &str, ceiling: fforest_core::refusal::commands::Milestone) -> core::result::Result<Self, fforest_core::refusal::RefusalError>
fn fforest_core::refusal::VerbTable::get fn(&self, name: &str) -> core::option::Option<&fforest_core::refusal::commands::VerbSpec>
fn fforest_core::refusal::VerbTable::new fn(verbs: alloc::vec::Vec<fforest_core::refusal::commands::VerbSpec>, ceiling: fforest_core::refusal::commands::Milestone) -> core::result::Result<Self, fforest_core::refusal::RefusalError>
fn fforest_core::refusal::catalogue fn() -> &'static [fforest_core::refusal::RefusalRow]
fn fforest_core::refusal::code const fn(n: u16) -> fforest_core::refusal::RefusalCode
fn fforest_core::refusal::parse_owned_catalogue fn(source: &str) -> core::result::Result<alloc::vec::Vec<fforest_core::refusal::RefusalRow>, fforest_core::refusal::RefusalError>
fn fforest_core::refusal::row fn(code: fforest_core::refusal::RefusalCode) -> core::option::Option<&'static fforest_core::refusal::RefusalRow>
fn fforest_core::refusal::within_one_edit fn(left: &str, right: &str) -> bool
fn fforest_core::registry::Construct::name fn(&self) -> &str
fn fforest_core::registry::Table::get fn(&self, key: &str) -> core::option::Option<&fforest_core::registry::Value>
fn fforest_core::registry::parse fn(file: &str, bytes: &[u8]) -> core::result::Result<fforest_core::registry::Document, fforest_core::registry::SubsetViolation>
fn fforest_core::registry::to_canonical fn(doc: &fforest_core::registry::Document) -> alloc::vec::Vec<u8>
fn fforest_core::sha256::Sha256Hasher::finalize fn(self) -> fforest_core::ids::Sha256
fn fforest_core::sha256::Sha256Hasher::new const fn() -> Self
fn fforest_core::sha256::Sha256Hasher::update fn(&mut self, data: &[u8])
fn fforest_core::sha256::sha256 fn(data: &[u8]) -> fforest_core::ids::Sha256
fn fforest_core::snapshot::Snapshot::fetched fn(&self) -> fforest_core::time::ForestTime
fn fforest_core::snapshot::Snapshot::from_p8 fn(bytes: &[u8]) -> core::result::Result<Self, fforest_core::refusal::Refusal>
fn fforest_core::snapshot::Snapshot::id fn(&self) -> fforest_core::ids::SnapshotId
fn fforest_core::snapshot::Snapshot::mirror fn(&self) -> &fforest_core::ids::Principal
fn fforest_core::snapshot::Snapshot::new fn(source: fforest_core::ids::SourceId, vintage: fforest_core::time::temporal::VintageRef, release: fforest_core::ids::ReleaseId, published: fforest_core::time::evidence::TimeBounds, sha256: fforest_core::ids::Sha256, fetched: fforest_core::time::ForestTime, terms_sha256: fforest_core::ids::Sha256, mirror: fforest_core::ids::Principal) -> core::result::Result<Self, fforest_core::canonical::Error>
fn fforest_core::snapshot::Snapshot::p8_bytes fn(&self) -> alloc::vec::Vec<u8>
fn fforest_core::snapshot::Snapshot::published fn(&self) -> fforest_core::time::evidence::TimeBounds
fn fforest_core::snapshot::Snapshot::release fn(&self) -> &fforest_core::ids::ReleaseId
fn fforest_core::snapshot::Snapshot::sha256 fn(&self) -> fforest_core::ids::Sha256
fn fforest_core::snapshot::Snapshot::source fn(&self) -> &fforest_core::ids::SourceId
fn fforest_core::snapshot::Snapshot::terms_sha256 fn(&self) -> fforest_core::ids::Sha256
fn fforest_core::snapshot::Snapshot::vintage fn(&self) -> &fforest_core::time::temporal::VintageRef
fn fforest_core::snapshot::Snapshot::with_witness fn(self, witness: fforest_core::ids::WitnessDigest) -> Self
fn fforest_core::snapshot::Snapshot::witness fn(&self) -> core::option::Option<fforest_core::ids::WitnessDigest>
fn fforest_core::time::CivilDate::checked_add_days fn(self, days: i64) -> core::option::Option<Self>
fn fforest_core::time::CivilDate::day const fn(self) -> u8
fn fforest_core::time::CivilDate::day_of_year const fn(self) -> u16
fn fforest_core::time::CivilDate::days_from_epoch fn(self) -> i64
fn fforest_core::time::CivilDate::from_days_from_epoch fn(days: i64) -> core::result::Result<Self, fforest_core::time::TimeError>
fn fforest_core::time::CivilDate::month const fn(self) -> u8
fn fforest_core::time::CivilDate::new fn(year: i32, month: u8, day: u8) -> core::result::Result<Self, fforest_core::time::TimeError>
fn fforest_core::time::CivilDate::weekday fn(self) -> u8
fn fforest_core::time::CivilDate::year const fn(self) -> i32
fn fforest_core::time::DayCount::year_fraction fn(self, start: fforest_core::time::ForestTime, end: fforest_core::time::ForestTime) -> core::result::Result<fforest_core::time::YearFraction, fforest_core::time::day_count::DayCountError>
fn fforest_core::time::DayCount::year_fraction_dates fn(self, start: fforest_core::time::CivilDate, end: fforest_core::time::CivilDate) -> core::result::Result<fforest_core::time::YearFraction, fforest_core::time::day_count::DayCountError>
fn fforest_core::time::DayOfYear::day const fn(self) -> u8
fn fforest_core::time::DayOfYear::in_year fn(self, year: i32) -> fforest_core::time::CivilDate
fn fforest_core::time::DayOfYear::month const fn(self) -> u8
fn fforest_core::time::DayOfYear::new fn(month: u8, day: u8) -> core::result::Result<Self, fforest_core::time::TimeError>
fn fforest_core::time::DayOffset::new fn(secs: u32) -> core::result::Result<Self, fforest_core::time::TimeError>
fn fforest_core::time::DayOffset::seconds const fn(self) -> u32
fn fforest_core::time::ForestTime::as_micros const fn(self) -> i64
fn fforest_core::time::ForestTime::checked_add_days fn(self, days: i64) -> core::option::Option<Self>
fn fforest_core::time::ForestTime::checked_add_micros fn(self, delta: i64) -> core::option::Option<Self>
fn fforest_core::time::ForestTime::checked_since fn(self, earlier: Self) -> core::option::Option<i64>
fn fforest_core::time::ForestTime::checked_sub_micros fn(self, delta: i64) -> core::option::Option<Self>
fn fforest_core::time::ForestTime::from_canonical_micros fn(text: &str) -> core::result::Result<Self, fforest_core::time::TimeError>
fn fforest_core::time::ForestTime::from_civil fn(date: fforest_core::time::CivilDate, micros_of_day: u64) -> core::option::Option<Self>
fn fforest_core::time::ForestTime::from_micros const fn(micros: i64) -> Self
fn fforest_core::time::ForestTime::from_nanos_rounded fn(nanos: i128, side: fforest_core::time::SubMicroSide) -> core::option::Option<Self>
fn fforest_core::time::ForestTime::micros_since fn(self, earlier: Self) -> i128
fn fforest_core::time::ForestTime::to_canonical_micros fn(self) -> alloc::string::String
fn fforest_core::time::ForestTime::to_civil fn(self) -> (fforest_core::time::CivilDate, u64)
fn fforest_core::time::ForestTime::to_rfc3339 fn(self) -> alloc::string::String
fn fforest_core::time::GrowthCalendar::growth_ticks fn(&self, from: fforest_core::time::CivilDate, to: fforest_core::time::CivilDate) -> core::result::Result<fforest_core::time::calendar::GrowthTicks, fforest_core::time::TimeError>
fn fforest_core::time::GrowthCalendar::growth_year_of fn(&self, date: fforest_core::time::CivilDate) -> core::result::Result<i32, fforest_core::time::TimeError>
fn fforest_core::time::GrowthCalendar::growth_year_range fn(&self, year: i32) -> core::result::Result<(fforest_core::time::CivilDate, fforest_core::time::CivilDate), fforest_core::time::TimeError>
fn fforest_core::time::GrowthCalendar::new fn(year_boundary: fforest_core::time::calendar::DayOfYear, region: fforest_core::ids::RegionId) -> core::result::Result<Self, fforest_core::time::TimeError>
fn fforest_core::time::GrowthCalendar::region fn(&self) -> &fforest_core::ids::RegionId
fn fforest_core::time::GrowthCalendar::year_boundary const fn(&self) -> fforest_core::time::calendar::DayOfYear
fn fforest_core::time::LocalInstant::earliest const fn(self) -> fforest_core::time::ForestTime
fn fforest_core::time::PeriodId::is_month const fn(self) -> bool
fn fforest_core::time::PeriodId::month fn(year: u16, month: u8) -> core::result::Result<Self, fforest_core::time::TimeError>
fn fforest_core::time::PeriodId::quarter fn(year: u16, quarter: u8) -> core::result::Result<Self, fforest_core::time::TimeError>
fn fforest_core::time::PeriodId::validate fn(self) -> core::result::Result<(), fforest_core::time::TimeError>
fn fforest_core::time::PeriodId::year const fn(year: u16) -> Self
fn fforest_core::time::PeriodKind::is_valid const fn(self) -> bool
fn fforest_core::time::PeriodRule::custom fn(pairs: alloc::vec::Vec<(fforest_core::time::calendar::DayOfYear, fforest_core::time::calendar::DayOfYear)>) -> core::result::Result<Self, fforest_core::time::TimeError>
fn fforest_core::time::PeriodRule::range_containing fn(&self, date: fforest_core::time::CivilDate) -> core::result::Result<(fforest_core::time::CivilDate, fforest_core::time::CivilDate), fforest_core::time::TimeError>
fn fforest_core::time::PeriodRule::validate fn(&self) -> core::result::Result<(), fforest_core::time::TimeError>
fn fforest_core::time::RecordRef::at_or_below fn(&self, anchor: &fforest_core::ids::Anchor) -> bool
fn fforest_core::time::ReportingCalendar::new fn(source: fforest_core::ids::SourceId, periods: fforest_core::time::calendar::PeriodRule) -> core::result::Result<Self, fforest_core::time::TimeError>
fn fforest_core::time::ReportingCalendar::period_of fn(&self, date: fforest_core::time::CivilDate) -> core::result::Result<fforest_core::time::calendar::ReportingPeriod, fforest_core::time::TimeError>
fn fforest_core::time::ReportingCalendar::period_range fn(&self, period: &fforest_core::time::calendar::ReportingPeriod) -> core::result::Result<(fforest_core::time::CivilDate, fforest_core::time::CivilDate), fforest_core::time::TimeError>
fn fforest_core::time::ReportingCalendar::periods fn(&self) -> &fforest_core::time::calendar::PeriodRule
fn fforest_core::time::ReportingCalendar::source fn(&self) -> &fforest_core::ids::SourceId
fn fforest_core::time::ReportingPeriod::days fn(&self) -> u64
fn fforest_core::time::ReportingPeriod::end const fn(&self) -> fforest_core::time::CivilDate
fn fforest_core::time::ReportingPeriod::source fn(&self) -> &fforest_core::ids::SourceId
fn fforest_core::time::ReportingPeriod::start const fn(&self) -> fforest_core::time::CivilDate
fn fforest_core::time::SeasonMask::contains_month const fn(self, month: u8) -> bool
fn fforest_core::time::SeasonMask::is_valid const fn(self) -> bool
fn fforest_core::time::SiteCalendar::business_day_of fn(&self, instant: fforest_core::time::ForestTime, zone: &fforest_core::time::tzif::TzifZone) -> core::result::Result<fforest_core::time::CivilDate, fforest_core::time::TimeError>
fn fforest_core::time::SiteCalendar::day_boundary const fn(&self) -> fforest_core::time::DayOffset
fn fforest_core::time::SiteCalendar::day_interval fn(&self, rules: &fforest_core::time::calendar::site::ZoneRules, date: fforest_core::time::CivilDate) -> core::result::Result<fforest_core::time::TimeInterval, fforest_core::time::TimeError>
fn fforest_core::time::SiteCalendar::new fn(zone: fforest_core::time::calendar::ZoneRulesRef, day_boundary: fforest_core::time::DayOffset) -> core::result::Result<Self, fforest_core::time::TimeError>
fn fforest_core::time::SiteCalendar::site_day fn(&self, rules: &fforest_core::time::calendar::site::ZoneRules, instant: fforest_core::time::ForestTime) -> core::result::Result<fforest_core::time::CivilDate, fforest_core::time::TimeError>
fn fforest_core::time::SiteCalendar::zone fn(&self) -> &fforest_core::time::calendar::ZoneRulesRef
fn fforest_core::time::Stamped::stamp fn(&self) -> &fforest_core::time::temporal::TemporalStamp
fn fforest_core::time::TimeBounds::from_nanos fn(lo_ns: i128, hi_ns: i128, evidence: fforest_core::time::evidence::TimeEvidence) -> core::result::Result<Self, fforest_core::time::TimeError>
fn fforest_core::time::TimeBounds::from_utc_date fn(date: fforest_core::time::CivilDate, evidence: fforest_core::time::evidence::TimeEvidence) -> core::result::Result<Self, fforest_core::time::TimeError>
fn fforest_core::time::TimeBounds::new fn(lo: fforest_core::time::ForestTime, hi: fforest_core::time::ForestTime, evidence: fforest_core::time::evidence::TimeEvidence) -> core::result::Result<Self, fforest_core::time::TimeError>
fn fforest_core::time::TimeBounds::strictly_precedes fn(&self, later: &Self) -> bool
fn fforest_core::time::TimeInterval::contains fn(self, time: fforest_core::time::ForestTime) -> bool
fn fforest_core::time::TimeInterval::duration_micros fn(self) -> core::option::Option<i64>
fn fforest_core::time::TimeInterval::duration_micros_exact fn(self) -> i128
fn fforest_core::time::TimeInterval::end const fn(self) -> fforest_core::time::ForestTime
fn fforest_core::time::TimeInterval::new fn(start: fforest_core::time::ForestTime, end: fforest_core::time::ForestTime) -> core::result::Result<Self, fforest_core::time::TimeError>
fn fforest_core::time::TimeInterval::overlaps fn(&self, other: &Self) -> bool
fn fforest_core::time::TimeInterval::start const fn(self) -> fforest_core::time::ForestTime
fn fforest_core::time::TzifZone::designation_at fn(&self, instant: fforest_core::time::ForestTime) -> core::result::Result<&str, fforest_core::time::TimeError>
fn fforest_core::time::TzifZone::info_at fn(&self, instant: fforest_core::time::ForestTime) -> core::result::Result<fforest_core::time::tzif::ZoneInstantInfo, fforest_core::time::TimeError>
fn fforest_core::time::TzifZone::local_civil fn(&self, instant: fforest_core::time::ForestTime) -> core::result::Result<(fforest_core::time::CivilDate, u64, fforest_core::time::tzif::ZoneInstantInfo), fforest_core::time::TimeError>
fn fforest_core::time::TzifZone::local_to_utc fn(&self, date: fforest_core::time::CivilDate, time: fforest_core::time::DayOffset) -> core::result::Result<fforest_core::time::tzif::LocalInstant, fforest_core::time::TimeError>
fn fforest_core::time::TzifZone::parse fn(bytes: &[u8]) -> core::result::Result<Self, fforest_core::time::TimeError>
fn fforest_core::time::YearBasis::days const fn(self) -> u64
fn fforest_core::time::YearFraction::act fn(span_micros: i64, basis: fforest_core::time::YearBasis) -> Self
fn fforest_core::time::YearFraction::between fn(start: fforest_core::time::ForestTime, end: fforest_core::time::ForestTime, basis: fforest_core::time::YearBasis) -> Self
fn fforest_core::time::YearFraction::checked_add fn(self, other: Self) -> core::option::Option<Self>
fn fforest_core::time::YearFraction::checked_neg fn(self) -> core::option::Option<Self>
fn fforest_core::time::YearFraction::checked_sub fn(self, other: Self) -> core::option::Option<Self>
fn fforest_core::time::YearFraction::den const fn(self) -> u64
fn fforest_core::time::YearFraction::new_checked fn(num: i128, den: u64) -> core::result::Result<Self, fforest_core::time::TimeError>
fn fforest_core::time::YearFraction::num const fn(self) -> i128
fn fforest_core::time::YearFraction::to_f64_lossy fn(self) -> f64
fn fforest_core::time::YearFraction::whole_days fn(days: i64, basis: fforest_core::time::YearBasis) -> Self
fn fforest_core::time::ZoneRules::from_tzif fn(rules_ref: fforest_core::time::calendar::ZoneRulesRef, bytes: &[u8]) -> core::result::Result<Self, fforest_core::time::TimeError>
fn fforest_core::time::ZoneRules::rules_ref fn(&self) -> &fforest_core::time::calendar::ZoneRulesRef
fn fforest_core::time::ZoneRules::zone fn(&self) -> &fforest_core::time::tzif::TzifZone
fn fforest_core::time::ZoneRulesRef::new fn(tzdata_release: impl core::convert::Into<alloc::string::String>, zone: impl core::convert::Into<alloc::string::String>) -> core::result::Result<Self, fforest_core::time::TimeError>
fn fforest_core::time::as_of_decision fn<'a, R: fforest_core::time::temporal::Stamped>(records: &'a [R], decision: fforest_core::time::ForestTime, anchor: &fforest_core::ids::Anchor) -> fforest_core::time::temporal::AsOf<'a, R>
fn fforest_core::time::as_published fn<'a, R: fforest_core::time::temporal::Stamped>(records: &'a [R], source: &fforest_core::ids::SourceId, vintage: &fforest_core::time::temporal::VintageRef, anchor: &fforest_core::ids::Anchor) -> fforest_core::time::temporal::AsOf<'a, R>
fn fforest_core::time::calendar::DayOfYear::day const fn(self) -> u8
fn fforest_core::time::calendar::DayOfYear::in_year fn(self, year: i32) -> fforest_core::time::CivilDate
fn fforest_core::time::calendar::DayOfYear::month const fn(self) -> u8
fn fforest_core::time::calendar::DayOfYear::new fn(month: u8, day: u8) -> core::result::Result<Self, fforest_core::time::TimeError>
fn fforest_core::time::calendar::GrowthCalendar::growth_ticks fn(&self, from: fforest_core::time::CivilDate, to: fforest_core::time::CivilDate) -> core::result::Result<fforest_core::time::calendar::GrowthTicks, fforest_core::time::TimeError>
fn fforest_core::time::calendar::GrowthCalendar::growth_year_of fn(&self, date: fforest_core::time::CivilDate) -> core::result::Result<i32, fforest_core::time::TimeError>
fn fforest_core::time::calendar::GrowthCalendar::growth_year_range fn(&self, year: i32) -> core::result::Result<(fforest_core::time::CivilDate, fforest_core::time::CivilDate), fforest_core::time::TimeError>
fn fforest_core::time::calendar::GrowthCalendar::new fn(year_boundary: fforest_core::time::calendar::DayOfYear, region: fforest_core::ids::RegionId) -> core::result::Result<Self, fforest_core::time::TimeError>
fn fforest_core::time::calendar::GrowthCalendar::region fn(&self) -> &fforest_core::ids::RegionId
fn fforest_core::time::calendar::GrowthCalendar::year_boundary const fn(&self) -> fforest_core::time::calendar::DayOfYear
fn fforest_core::time::calendar::PeriodRule::custom fn(pairs: alloc::vec::Vec<(fforest_core::time::calendar::DayOfYear, fforest_core::time::calendar::DayOfYear)>) -> core::result::Result<Self, fforest_core::time::TimeError>
fn fforest_core::time::calendar::PeriodRule::range_containing fn(&self, date: fforest_core::time::CivilDate) -> core::result::Result<(fforest_core::time::CivilDate, fforest_core::time::CivilDate), fforest_core::time::TimeError>
fn fforest_core::time::calendar::PeriodRule::validate fn(&self) -> core::result::Result<(), fforest_core::time::TimeError>
fn fforest_core::time::calendar::ReportingCalendar::new fn(source: fforest_core::ids::SourceId, periods: fforest_core::time::calendar::PeriodRule) -> core::result::Result<Self, fforest_core::time::TimeError>
fn fforest_core::time::calendar::ReportingCalendar::period_of fn(&self, date: fforest_core::time::CivilDate) -> core::result::Result<fforest_core::time::calendar::ReportingPeriod, fforest_core::time::TimeError>
fn fforest_core::time::calendar::ReportingCalendar::period_range fn(&self, period: &fforest_core::time::calendar::ReportingPeriod) -> core::result::Result<(fforest_core::time::CivilDate, fforest_core::time::CivilDate), fforest_core::time::TimeError>
fn fforest_core::time::calendar::ReportingCalendar::periods fn(&self) -> &fforest_core::time::calendar::PeriodRule
fn fforest_core::time::calendar::ReportingCalendar::source fn(&self) -> &fforest_core::ids::SourceId
fn fforest_core::time::calendar::ReportingPeriod::days fn(&self) -> u64
fn fforest_core::time::calendar::ReportingPeriod::end const fn(&self) -> fforest_core::time::CivilDate
fn fforest_core::time::calendar::ReportingPeriod::source fn(&self) -> &fforest_core::ids::SourceId
fn fforest_core::time::calendar::ReportingPeriod::start const fn(&self) -> fforest_core::time::CivilDate
fn fforest_core::time::calendar::SiteCalendar::business_day_of fn(&self, instant: fforest_core::time::ForestTime, zone: &fforest_core::time::tzif::TzifZone) -> core::result::Result<fforest_core::time::CivilDate, fforest_core::time::TimeError>
fn fforest_core::time::calendar::SiteCalendar::day_boundary const fn(&self) -> fforest_core::time::DayOffset
fn fforest_core::time::calendar::SiteCalendar::day_interval fn(&self, rules: &fforest_core::time::calendar::site::ZoneRules, date: fforest_core::time::CivilDate) -> core::result::Result<fforest_core::time::TimeInterval, fforest_core::time::TimeError>
fn fforest_core::time::calendar::SiteCalendar::new fn(zone: fforest_core::time::calendar::ZoneRulesRef, day_boundary: fforest_core::time::DayOffset) -> core::result::Result<Self, fforest_core::time::TimeError>
fn fforest_core::time::calendar::SiteCalendar::site_day fn(&self, rules: &fforest_core::time::calendar::site::ZoneRules, instant: fforest_core::time::ForestTime) -> core::result::Result<fforest_core::time::CivilDate, fforest_core::time::TimeError>
fn fforest_core::time::calendar::SiteCalendar::zone fn(&self) -> &fforest_core::time::calendar::ZoneRulesRef
fn fforest_core::time::calendar::ZoneRules::from_tzif fn(rules_ref: fforest_core::time::calendar::ZoneRulesRef, bytes: &[u8]) -> core::result::Result<Self, fforest_core::time::TimeError>
fn fforest_core::time::calendar::ZoneRules::rules_ref fn(&self) -> &fforest_core::time::calendar::ZoneRulesRef
fn fforest_core::time::calendar::ZoneRules::zone fn(&self) -> &fforest_core::time::tzif::TzifZone
fn fforest_core::time::calendar::ZoneRulesRef::new fn(tzdata_release: impl core::convert::Into<alloc::string::String>, zone: impl core::convert::Into<alloc::string::String>) -> core::result::Result<Self, fforest_core::time::TimeError>
fn fforest_core::time::calendar::check_aggregate_boundary fn(calendar: fforest_core::time::calendar::CalendarRef<'_>, declared: &fforest_core::time::calendar::AggregatePeriod) -> core::result::Result<(), fforest_core::refusal::Refusal>
fn fforest_core::time::ceil_to_micros fn(nanos: i128) -> core::option::Option<fforest_core::time::ForestTime>
fn fforest_core::time::check_aggregate_boundary fn(calendar: fforest_core::time::calendar::CalendarRef<'_>, declared: &fforest_core::time::calendar::AggregatePeriod) -> core::result::Result<(), fforest_core::refusal::Refusal>
fn fforest_core::time::days_in_month const fn(year: i32, month: u8) -> core::option::Option<u8>
fn fforest_core::time::floor_to_micros fn(nanos: i128) -> core::option::Option<fforest_core::time::ForestTime>
fn fforest_core::time::for_period fn<'a, R: fforest_core::time::temporal::Stamped>(records: &'a [R], period: fforest_core::time::TimeInterval, anchor: &fforest_core::ids::Anchor) -> fforest_core::time::temporal::AsOf<'a, R>
fn fforest_core::time::is_leap_year const fn(year: i32) -> bool
fn fforest_core::time::require_available_by fn<R: fforest_core::time::temporal::Stamped>(inputs: &[R], decision: fforest_core::time::ForestTime) -> core::result::Result<(), fforest_core::refusal::Refusal>
fn fforest_core::time::temporal::RecordRef::at_or_below fn(&self, anchor: &fforest_core::ids::Anchor) -> bool
fn fforest_core::time::temporal::Stamped::stamp fn(&self) -> &fforest_core::time::temporal::TemporalStamp
fn fforest_core::time::temporal::as_of_decision fn<'a, R: fforest_core::time::temporal::Stamped>(records: &'a [R], decision: fforest_core::time::ForestTime, anchor: &fforest_core::ids::Anchor) -> fforest_core::time::temporal::AsOf<'a, R>
fn fforest_core::time::temporal::as_published fn<'a, R: fforest_core::time::temporal::Stamped>(records: &'a [R], source: &fforest_core::ids::SourceId, vintage: &fforest_core::time::temporal::VintageRef, anchor: &fforest_core::ids::Anchor) -> fforest_core::time::temporal::AsOf<'a, R>
fn fforest_core::time::temporal::for_period fn<'a, R: fforest_core::time::temporal::Stamped>(records: &'a [R], period: fforest_core::time::TimeInterval, anchor: &fforest_core::ids::Anchor) -> fforest_core::time::temporal::AsOf<'a, R>
fn fforest_core::time::temporal::require_available_by fn<R: fforest_core::time::temporal::Stamped>(inputs: &[R], decision: fforest_core::time::ForestTime) -> core::result::Result<(), fforest_core::refusal::Refusal>
fn fforest_core::time::tzif::LocalInstant::earliest const fn(self) -> fforest_core::time::ForestTime
fn fforest_core::time::tzif::TzifZone::designation_at fn(&self, instant: fforest_core::time::ForestTime) -> core::result::Result<&str, fforest_core::time::TimeError>
fn fforest_core::time::tzif::TzifZone::info_at fn(&self, instant: fforest_core::time::ForestTime) -> core::result::Result<fforest_core::time::tzif::ZoneInstantInfo, fforest_core::time::TimeError>
fn fforest_core::time::tzif::TzifZone::local_civil fn(&self, instant: fforest_core::time::ForestTime) -> core::result::Result<(fforest_core::time::CivilDate, u64, fforest_core::time::tzif::ZoneInstantInfo), fforest_core::time::TimeError>
fn fforest_core::time::tzif::TzifZone::local_to_utc fn(&self, date: fforest_core::time::CivilDate, time: fforest_core::time::DayOffset) -> core::result::Result<fforest_core::time::tzif::LocalInstant, fforest_core::time::TimeError>
fn fforest_core::time::tzif::TzifZone::parse fn(bytes: &[u8]) -> core::result::Result<Self, fforest_core::time::TimeError>
fn fforest_core::units::Basis::admits fn(kind: fforest_core::units::QuantityKind) -> bool
fn fforest_core::units::Basis::tags fn() -> fforest_core::units::BasisSet
fn fforest_core::units::BasisTag::parse fn(s: &str) -> core::result::Result<Self, fforest_core::units::UnitsError>
fn fforest_core::units::BoardFeetError::as_refusal fn(&self) -> core::option::Option<&fforest_core::refusal::Refusal>
fn fforest_core::units::BoardFeetError::code fn(&self) -> core::option::Option<fforest_core::refusal::RefusalCode>
fn fforest_core::units::CardApplyError::refusal fn(&self) -> core::option::Option<&fforest_core::refusal::Refusal>
fn fforest_core::units::CardBinding::card_ref fn(&self) -> fforest_core::ids::CardRef
fn fforest_core::units::CardBinding::id fn(&self) -> fforest_core::ids::Digest32
fn fforest_core::units::CardBinding::input fn(&self) -> &fforest_core::units::unit_registry::UnitRow
fn fforest_core::units::CardBinding::new fn(card: &fforest_core::units::cards::ConversionCard, input: fforest_core::units::MeasUnit, output: fforest_core::units::MeasUnit, registry: &fforest_core::units::unit_registry::UnitRegistry) -> core::result::Result<Self, fforest_core::units::application::CardApplyError>
fn fforest_core::units::CardBinding::output fn(&self) -> &fforest_core::units::unit_registry::UnitRow
fn fforest_core::units::CardBinding::p8_bytes fn(&self) -> alloc::vec::Vec<u8>
fn fforest_core::units::CardBook::get fn(&self, id: &fforest_core::ids::CardId) -> core::option::Option<&fforest_core::units::cards::ConversionCard>
fn fforest_core::units::CardError::code const fn(&self) -> u16
fn fforest_core::units::CardError::exit_code const fn(&self) -> u8
fn fforest_core::units::CardEvaluation::binding fn(&self) -> &fforest_core::units::application::CardBinding
fn fforest_core::units::CardEvaluation::binding_id fn(&self) -> fforest_core::ids::Digest32
fn fforest_core::units::CardEvaluation::card_ref fn(&self) -> fforest_core::ids::CardRef
fn fforest_core::units::CardEvaluation::into_quantity fn(self) -> fforest_core::units::application::MeasuredQty
fn fforest_core::units::CardEvaluation::quantity fn(&self) -> &fforest_core::units::application::MeasuredQty
fn fforest_core::units::CardForm::check fn(&self) -> core::result::Result<(), fforest_core::units::cards::CardError>
fn fforest_core::units::CardIntervalEvaluation::binding fn(&self) -> &fforest_core::units::application::CardBinding
fn fforest_core::units::CardIntervalEvaluation::card_ref fn(&self) -> fforest_core::ids::CardRef
fn fforest_core::units::CardIntervalEvaluation::input fn(&self) -> (&fforest_core::money::wide::WideFrac, &fforest_core::money::wide::WideFrac)
fn fforest_core::units::CardIntervalEvaluation::lower fn(&self) -> &fforest_core::money::wide::WideFrac
fn fforest_core::units::CardIntervalEvaluation::measurand fn(&self) -> &fforest_core::units::measurand::MeasurandId
fn fforest_core::units::CardIntervalEvaluation::to_exact fn(&self, lower: &fforest_core::money::Rounding, upper: &fforest_core::money::Rounding, registry: &fforest_core::units::unit_registry::UnitRegistry, work: &mut fforest_core::money::wide::WorkBudget) -> core::result::Result<fforest_core::units::application_interval::CardIntervalExport, fforest_core::units::application::CardApplyError>
fn fforest_core::units::CardIntervalEvaluation::unit fn(&self) -> fforest_core::units::MeasUnit
fn fforest_core::units::CardIntervalEvaluation::upper fn(&self) -> &fforest_core::money::wide::WideFrac
fn fforest_core::units::CardIntervalExport::binding fn(&self) -> &fforest_core::units::application::CardBinding
fn fforest_core::units::CardIntervalExport::lower fn(&self) -> &fforest_core::units::bound::ExactValue
fn fforest_core::units::CardIntervalExport::rounding fn(&self) -> &[fforest_core::money::RoundingRecord; 2]
fn fforest_core::units::CardIntervalExport::unrounded fn(&self) -> &fforest_core::units::application_interval::CardIntervalEvaluation
fn fforest_core::units::CardIntervalExport::upper fn(&self) -> &fforest_core::units::bound::ExactValue
fn fforest_core::units::Color::check fn(&self) -> core::result::Result<(), fforest_core::canonical::Error>
fn fforest_core::units::Color::rank const fn(&self) -> u8
fn fforest_core::units::ConversionCard::card_ref fn(&self) -> fforest_core::ids::CardRef
fn fforest_core::units::ConversionCard::dispersion fn(&self) -> core::option::Option<&fforest_core::units::evidence::DistSpec>
fn fforest_core::units::ConversionCard::evidence fn(&self) -> &fforest_core::units::evidence::EvidenceClass
fn fforest_core::units::ConversionCard::form fn(&self) -> &fforest_core::units::cards::CardForm
fn fforest_core::units::ConversionCard::from fn(&self) -> &fforest_core::units::measurand::MeasurandId
fn fforest_core::units::ConversionCard::from_p8 fn(bytes: &[u8]) -> core::result::Result<Self, fforest_core::units::cards::CardError>
fn fforest_core::units::ConversionCard::id fn(&self) -> &fforest_core::ids::CardId
fn fforest_core::units::ConversionCard::new fn(id: fforest_core::ids::CardId, from: fforest_core::units::measurand::MeasurandId, to: fforest_core::units::measurand::MeasurandId, support: fforest_core::units::cards::CardSupport, form: fforest_core::units::cards::CardForm, dispersion: core::option::Option<fforest_core::units::evidence::DistSpec>, evidence: fforest_core::units::evidence::EvidenceClass, validity: fforest_core::units::validity::ValidityBox, source: fforest_core::snapshot::DocRef) -> core::result::Result<Self, fforest_core::units::cards::CardError>
fn fforest_core::units::ConversionCard::p8_bytes fn(&self) -> alloc::vec::Vec<u8>
fn fforest_core::units::ConversionCard::source fn(&self) -> &fforest_core::snapshot::DocRef
fn fforest_core::units::ConversionCard::support fn(&self) -> &fforest_core::units::cards::CardSupport
fn fforest_core::units::ConversionCard::to fn(&self) -> &fforest_core::units::measurand::MeasurandId
fn fforest_core::units::ConversionCard::validity fn(&self) -> &fforest_core::units::validity::ValidityBox
fn fforest_core::units::DistSpec::check fn(&self) -> core::result::Result<(), fforest_core::units::evidence::DistSpecError>
fn fforest_core::units::ExactQty::new const fn(mantissa: i128, scale: u8, unit: fforest_core::units::MeasUnit) -> Self
fn fforest_core::units::ExactValue::bases fn(&self) -> &fforest_core::units::BasisSet
fn fforest_core::units::ExactValue::checked_add fn(&self, rhs: &Self) -> core::result::Result<Self, fforest_core::units::UnitsError>
fn fforest_core::units::ExactValue::checked_sub fn(&self, rhs: &Self) -> core::result::Result<Self, fforest_core::units::UnitsError>
fn fforest_core::units::ExactValue::cmp_value fn(&self, rhs: &Self) -> core::result::Result<core::cmp::Ordering, fforest_core::units::UnitsError>
fn fforest_core::units::ExactValue::eq_value fn(&self, rhs: &Self) -> core::result::Result<bool, fforest_core::units::UnitsError>
fn fforest_core::units::ExactValue::into_parts fn(self) -> (fforest_core::units::exact::ExactQty, fforest_core::units::BasisSet)
fn fforest_core::units::ExactValue::rescale_exact fn(&self, scale: u8) -> core::result::Result<Self, fforest_core::units::UnitsError>
fn fforest_core::units::ExactValue::round_to fn(&self, rounding: &fforest_core::money::Rounding) -> core::result::Result<(Self, fforest_core::money::RoundingRecord), fforest_core::units::UnitsError>
fn fforest_core::units::ExactValue::unit_definition fn(&self) -> &fforest_core::units::unit_registry::UnitRow
fn fforest_core::units::ExactValue::value const fn(&self) -> fforest_core::units::exact::ExactQty
fn fforest_core::units::FamilyKind::as_str const fn(self) -> &'static str
fn fforest_core::units::FlipMargin::bound const fn(&self) -> &fforest_core::units::evidence::FlipBound
fn fforest_core::units::FlipMargin::decision const fn(&self) -> fforest_core::ids::Digest32
fn fforest_core::units::FlipMargin::margin const fn(&self) -> fforest_core::units::exact::ExactQty
fn fforest_core::units::FlipMargin::new const fn(decision: fforest_core::ids::Digest32, margin: fforest_core::units::exact::ExactQty, bound: fforest_core::units::evidence::FlipBound) -> Self
fn fforest_core::units::FlipMargin::p const fn(&self) -> fforest_core::units::evidence::NotStated
fn fforest_core::units::ImportedQty::checked_add fn(&self, rhs: &Self, reg: &fforest_core::units::unit_registry::UnitRegistry) -> core::result::Result<fforest_core::units::qty::QtyValue, fforest_core::refusal::Refusal>
fn fforest_core::units::ImportedQty::checked_sub fn(&self, rhs: &Self, reg: &fforest_core::units::unit_registry::UnitRegistry) -> core::result::Result<fforest_core::units::qty::QtyValue, fforest_core::refusal::Refusal>
fn fforest_core::units::ImportedQty::compare fn(&self, rhs: &Self, reg: &fforest_core::units::unit_registry::UnitRegistry) -> core::result::Result<core::cmp::Ordering, fforest_core::refusal::Refusal>
fn fforest_core::units::ImportedQty::convert fn(&self, reg: &fforest_core::units::unit_registry::UnitRegistry, constant: &str, scale: u8, rounding: core::option::Option<&fforest_core::money::Rounding>) -> core::result::Result<fforest_core::units::exact::ExactConversion, fforest_core::refusal::Refusal>
fn fforest_core::units::ImportedQty::registered fn(value: fforest_core::units::qty::QtyValue) -> Self
fn fforest_core::units::ImportedQty::to_exact fn(&self, reg: &fforest_core::units::unit_registry::UnitRegistry, rounding: core::option::Option<&fforest_core::money::Rounding>) -> core::result::Result<(fforest_core::units::bound::ExactValue, fforest_core::money::RoundingRecord), fforest_core::refusal::Refusal>
fn fforest_core::units::ImportedQty::to_typed fn<D: fforest_core::units::qty::Dim, B: fforest_core::units::qty::Basis>(&self, reg: &fforest_core::units::unit_registry::UnitRegistry) -> core::result::Result<fforest_core::units::qty::Qty<D, B>, fforest_core::refusal::Refusal>
fn fforest_core::units::ImportedQty::unregistered fn(value: fforest_core::units::import::Unregistered) -> Self
fn fforest_core::units::Interval::contains impl<T: core::cmp::PartialOrd> fforest_core::units::Interval<T> :: fn(&self, v: &T) -> bool
fn fforest_core::units::Interval::hi impl<T> fforest_core::units::Interval<T> :: const fn(&self) -> &T
fn fforest_core::units::Interval::into_endpoints impl<T> fforest_core::units::Interval<T> :: fn(self) -> (T, T)
fn fforest_core::units::Interval::lo impl<T> fforest_core::units::Interval<T> :: const fn(&self) -> &T
fn fforest_core::units::Interval::new impl<T: core::cmp::PartialOrd> fforest_core::units::Interval<T> :: fn(lo: T, hi: T) -> core::result::Result<Self, fforest_core::units::UnitsError>
fn fforest_core::units::Interval::new_exact impl fforest_core::units::Interval<fforest_core::units::exact::ExactQty> :: fn(lo: fforest_core::units::exact::ExactQty, hi: fforest_core::units::exact::ExactQty) -> core::result::Result<Self, fforest_core::units::UnitsError>
fn fforest_core::units::LogScaleBoardFeet::bases impl<R: fforest_core::units::qty::LogRule> fforest_core::units::boardfeet::LogScaleBoardFeet<R> :: fn(&self) -> fforest_core::units::BasisSet
fn fforest_core::units::LogScaleBoardFeet::checked_add impl<R: fforest_core::units::qty::LogRule> fforest_core::units::boardfeet::LogScaleBoardFeet<R> :: fn(&self, other: &Self) -> core::result::Result<Self, fforest_core::units::boardfeet::BoardFeetError>
fn fforest_core::units::LogScaleBoardFeet::from_exact impl<R: fforest_core::units::qty::LogRule> fforest_core::units::boardfeet::LogScaleBoardFeet<R> :: fn(v: fforest_core::units::exact::ExactQty, bases: &fforest_core::units::BasisSet, registry: &fforest_core::units::unit_registry::UnitRegistry) -> core::result::Result<Self, fforest_core::units::boardfeet::BoardFeetError>
fn fforest_core::units::LogScaleBoardFeet::from_p8 impl<R: fforest_core::units::qty::LogRule> fforest_core::units::boardfeet::LogScaleBoardFeet<R> :: fn(bytes: &[u8], registry: &fforest_core::units::unit_registry::UnitRegistry) -> core::result::Result<Self, fforest_core::units::boardfeet::BoardFeetError>
fn fforest_core::units::LogScaleBoardFeet::is_pinned impl<R: fforest_core::units::qty::LogRule> fforest_core::units::boardfeet::LogScaleBoardFeet<R> :: fn(&self) -> bool
fn fforest_core::units::LogScaleBoardFeet::merch impl<R: fforest_core::units::qty::LogRule> fforest_core::units::boardfeet::LogScaleBoardFeet<R> :: fn(&self) -> &fforest_core::units::MerchSpecId
fn fforest_core::units::LogScaleBoardFeet::new impl<R: fforest_core::units::qty::LogRule> fforest_core::units::boardfeet::LogScaleBoardFeet<R> :: fn(v: fforest_core::units::exact::ExactQty, rule: fforest_core::units::RuleEditionId, merch: fforest_core::units::MerchSpecId, registry: &fforest_core::units::unit_registry::UnitRegistry) -> core::result::Result<Self, fforest_core::units::boardfeet::BoardFeetError>
fn fforest_core::units::LogScaleBoardFeet::p8_bytes impl<R: fforest_core::units::qty::LogRule> fforest_core::units::boardfeet::LogScaleBoardFeet<R> :: fn(&self) -> alloc::vec::Vec<u8>
fn fforest_core::units::LogScaleBoardFeet::rule impl<R: fforest_core::units::qty::LogRule> fforest_core::units::boardfeet::LogScaleBoardFeet<R> :: fn(&self) -> &fforest_core::units::RuleEditionId
fn fforest_core::units::LogScaleBoardFeet::to_physical impl<R: fforest_core::units::qty::LogRule> fforest_core::units::boardfeet::LogScaleBoardFeet<R> :: fn(&self, _registry: &fforest_core::units::unit_registry::UnitRegistry) -> core::result::Result<fforest_core::units::boardfeet::SolidVolume, fforest_core::units::boardfeet::BoardFeetError>
fn fforest_core::units::LogScaleBoardFeet::value impl<R: fforest_core::units::qty::LogRule> fforest_core::units::boardfeet::LogScaleBoardFeet<R> :: const fn(&self) -> fforest_core::units::exact::ExactQty
fn fforest_core::units::LumberBoardFeet::actual fn(v: fforest_core::units::exact::ExactQty, registry: &fforest_core::units::unit_registry::UnitRegistry) -> core::result::Result<Self, fforest_core::units::boardfeet::BoardFeetError>
fn fforest_core::units::LumberBoardFeet::actual_piece_ratio fn(thickness: fforest_core::units::exact::ExactQty, width: fforest_core::units::exact::ExactQty, length: fforest_core::units::exact::ExactQty, registry: &fforest_core::units::unit_registry::UnitRegistry) -> core::result::Result<fforest_core::units::ratio::Ratio, fforest_core::units::boardfeet::BoardFeetError>
fn fforest_core::units::LumberBoardFeet::basis fn(&self) -> &fforest_core::units::boardfeet::DimensionBasis
fn fforest_core::units::LumberBoardFeet::from_p8 fn(bytes: &[u8], registry: &fforest_core::units::unit_registry::UnitRegistry) -> core::result::Result<Self, fforest_core::units::boardfeet::BoardFeetError>
fn fforest_core::units::LumberBoardFeet::from_piece_actual fn(thickness: fforest_core::units::exact::ExactQty, width: fforest_core::units::exact::ExactQty, length: fforest_core::units::exact::ExactQty, registry: &fforest_core::units::unit_registry::UnitRegistry) -> core::result::Result<Self, fforest_core::units::boardfeet::BoardFeetError>
fn fforest_core::units::LumberBoardFeet::nominal fn(v: fforest_core::units::exact::ExactQty, thickness: fforest_core::units::exact::ExactQty, width: fforest_core::units::exact::ExactQty, sale_rule: fforest_core::units::RuleEditionId, registry: &fforest_core::units::unit_registry::UnitRegistry) -> core::result::Result<Self, fforest_core::units::boardfeet::BoardFeetError>
fn fforest_core::units::LumberBoardFeet::p8_bytes fn(&self) -> alloc::vec::Vec<u8>
fn fforest_core::units::LumberBoardFeet::solid_volume fn(&self) -> core::result::Result<fforest_core::units::boardfeet::SolidVolume, fforest_core::units::boardfeet::BoardFeetError>
fn fforest_core::units::LumberBoardFeet::value const fn(&self) -> fforest_core::units::exact::ExactQty
fn fforest_core::units::MappingIndex::get fn(&self, from: &fforest_core::units::measurand::MeasurandId, to: &fforest_core::units::measurand::MeasurandId) -> core::option::Option<fforest_core::ids::CardRef>
fn fforest_core::units::MappingIndex::is_empty fn(&self) -> bool
fn fforest_core::units::MappingIndex::len fn(&self) -> usize
fn fforest_core::units::MappingIndex::new fn() -> Self
fn fforest_core::units::MappingIndex::register fn(&mut self, key: fforest_core::units::measurand::MappingKey) -> core::result::Result<(), fforest_core::refusal::Refusal>
fn fforest_core::units::MeasurandId::differs_only_in_method fn(&self, other: &Self) -> bool
fn fforest_core::units::MeasurandId::new fn(kind: fforest_core::units::QuantityKind, method: fforest_core::ids::MethodEditionId, bases: fforest_core::units::BasisSet) -> core::result::Result<Self, fforest_core::canonical::Error>
fn fforest_core::units::MeasurandId::validate fn(&self) -> core::result::Result<(), fforest_core::canonical::Error>
fn fforest_core::units::MeasurandMapping::card fn(&self) -> &fforest_core::units::cards::ConversionCard
fn fforest_core::units::MeasurandMapping::card_ref fn(&self) -> fforest_core::ids::CardRef
fn fforest_core::units::MeasurandMapping::new fn(card: fforest_core::units::cards::ConversionCard) -> core::result::Result<Self, fforest_core::refusal::Refusal>
fn fforest_core::units::MeasurandMapping::register fn(&self, index: &mut fforest_core::units::measurand::MappingIndex) -> core::result::Result<(), fforest_core::refusal::Refusal>
fn fforest_core::units::MeasuredQty::fraction fn(&self) -> &fforest_core::money::wide::WideFrac
fn fforest_core::units::MeasuredQty::from_exact fn(value: fforest_core::units::exact::ExactQty, measurand: fforest_core::units::measurand::MeasurandId, registry: &fforest_core::units::unit_registry::UnitRegistry, work: &mut fforest_core::money::wide::WorkBudget) -> core::result::Result<Self, fforest_core::units::application::CardApplyError>
fn fforest_core::units::MeasuredQty::from_f64 fn(value: f64, unit: fforest_core::units::MeasUnit, measurand: fforest_core::units::measurand::MeasurandId, registry: &fforest_core::units::unit_registry::UnitRegistry, work: &mut fforest_core::money::wide::WorkBudget) -> core::result::Result<Self, fforest_core::units::application::CardApplyError>
fn fforest_core::units::MeasuredQty::from_fraction fn(value: fforest_core::money::wide::WideFrac, unit: fforest_core::units::MeasUnit, measurand: fforest_core::units::measurand::MeasurandId, registry: &fforest_core::units::unit_registry::UnitRegistry) -> core::result::Result<Self, fforest_core::units::application::CardApplyError>
fn fforest_core::units::MeasuredQty::from_ratio fn(value: fforest_core::units::ratio::Ratio, unit: fforest_core::units::MeasUnit, measurand: fforest_core::units::measurand::MeasurandId, registry: &fforest_core::units::unit_registry::UnitRegistry) -> core::result::Result<Self, fforest_core::units::application::CardApplyError>
fn fforest_core::units::MeasuredQty::has_binary64_origin fn(&self) -> bool
fn fforest_core::units::MeasuredQty::measurand fn(&self) -> &fforest_core::units::measurand::MeasurandId
fn fforest_core::units::MeasuredQty::ratio fn(&self) -> core::result::Result<fforest_core::units::ratio::Ratio, fforest_core::units::application::CardApplyError>
fn fforest_core::units::MeasuredQty::to_exact fn(&self, scale: u8, rounding: core::option::Option<&fforest_core::money::Rounding>, registry: &fforest_core::units::unit_registry::UnitRegistry, work: &mut fforest_core::money::wide::WorkBudget) -> core::result::Result<(fforest_core::units::bound::ExactValue, core::option::Option<fforest_core::money::RoundingRecord>), fforest_core::units::application::CardApplyError>
fn fforest_core::units::MeasuredQty::unit fn(&self) -> fforest_core::units::MeasUnit
fn fforest_core::units::MeasuredQty::unit_definition fn(&self) -> &fforest_core::units::unit_registry::UnitRow
fn fforest_core::units::MemCardBook::cards fn(&self) -> impl core::iter::traits::iterator::Iterator<Item = &fforest_core::units::cards::ConversionCard>
fn fforest_core::units::MemCardBook::insert fn(&mut self, card: fforest_core::units::cards::ConversionCard) -> core::option::Option<fforest_core::units::cards::ConversionCard>
fn fforest_core::units::MemCardBook::new fn() -> Self
fn fforest_core::units::MissingDecl::as_str const fn(self) -> &'static str
fn fforest_core::units::Qty::checked_add impl<D: fforest_core::units::qty::Dim, B: fforest_core::units::qty::Basis, R: Arithmetic> fforest_core::units::qty::Qty<D, B, R> :: fn(self, rhs: Self) -> core::result::Result<Self, fforest_core::units::UnitsError>
fn fforest_core::units::Qty::checked_sub impl<D: fforest_core::units::qty::Dim, B: fforest_core::units::qty::Basis, R: Arithmetic> fforest_core::units::qty::Qty<D, B, R> :: fn(self, rhs: Self) -> core::result::Result<Self, fforest_core::units::UnitsError>
fn fforest_core::units::Qty::from_exact impl<D: fforest_core::units::qty::Dim, B: fforest_core::units::qty::Basis> fforest_core::units::qty::Qty<D, B, fforest_core::units::exact::ExactQty> :: fn(value: fforest_core::units::exact::ExactQty, registry: &fforest_core::units::unit_registry::UnitRegistry) -> core::result::Result<Self, fforest_core::units::UnitsError>
fn fforest_core::units::Qty::from_value impl<D: fforest_core::units::qty::Dim, B: fforest_core::units::qty::Basis> fforest_core::units::qty::Qty<D, B, f64> :: fn(value: &fforest_core::units::qty::QtyValue, registry: &fforest_core::units::unit_registry::UnitRegistry) -> core::result::Result<Self, fforest_core::units::UnitsError>
fn fforest_core::units::Qty::new impl<D: fforest_core::units::qty::Dim, B: fforest_core::units::qty::Basis, R: fforest_core::units::qty::SiRepr + Arithmetic> fforest_core::units::qty::Qty<D, B, R> :: fn(v: R) -> core::result::Result<Self, fforest_core::units::UnitsError>
fn fforest_core::units::Qty::spec impl<D: fforest_core::units::qty::Dim, B: fforest_core::units::qty::Basis, R: fforest_core::units::qty::Repr> fforest_core::units::qty::Qty<D, B, R> :: fn(unit: fforest_core::units::MeasUnit, registry: &fforest_core::units::unit_registry::UnitRegistry) -> core::result::Result<fforest_core::units::qty::QtySpec, fforest_core::units::UnitsError>
fn fforest_core::units::Qty::to_value impl<D: fforest_core::units::qty::Dim, B: fforest_core::units::qty::Basis> fforest_core::units::qty::Qty<D, B, f64> :: fn(&self, unit: fforest_core::units::MeasUnit, registry: &fforest_core::units::unit_registry::UnitRegistry) -> core::result::Result<fforest_core::units::qty::QtyValue, fforest_core::units::UnitsError>
fn fforest_core::units::Qty::value impl<D: fforest_core::units::qty::Dim, B: fforest_core::units::qty::Basis, R: fforest_core::units::qty::Repr> fforest_core::units::qty::Qty<D, B, R> :: const fn(&self) -> R
fn fforest_core::units::Qty::value_spec impl<D: fforest_core::units::qty::Dim, B: fforest_core::units::qty::Basis, R: Arithmetic> fforest_core::units::qty::Qty<D, B, R> :: fn(&self, unit: fforest_core::units::MeasUnit, registry: &fforest_core::units::unit_registry::UnitRegistry) -> core::result::Result<fforest_core::units::qty::QtySpec, fforest_core::units::UnitsError>
fn fforest_core::units::QtyValue::checked_add fn(&self, rhs: &Self, registry: &fforest_core::units::unit_registry::UnitRegistry) -> core::result::Result<Self, fforest_core::units::UnitsError>
fn fforest_core::units::QtyValue::checked_add_in fn(&self, rhs: &Self, registry: &fforest_core::units::unit_registry::UnitRegistry) -> core::result::Result<Self, fforest_core::units::UnitsError>
fn fforest_core::units::QtyValue::checked_sub fn(&self, rhs: &Self, registry: &fforest_core::units::unit_registry::UnitRegistry) -> core::result::Result<Self, fforest_core::units::UnitsError>
fn fforest_core::units::QtyValue::checked_sub_in fn(&self, rhs: &Self, registry: &fforest_core::units::unit_registry::UnitRegistry) -> core::result::Result<Self, fforest_core::units::UnitsError>
fn fforest_core::units::QtyValue::to_typed fn<D: fforest_core::units::qty::Dim, B: fforest_core::units::qty::Basis>(&self, registry: &fforest_core::units::unit_registry::UnitRegistry) -> core::result::Result<fforest_core::units::qty::Qty<D, B>, fforest_core::units::UnitsError>
fn fforest_core::units::QuantityKind::as_str const fn(self) -> &'static str
fn fforest_core::units::Ratio::as_f64 fn(self) -> f64
fn fforest_core::units::Ratio::checked_add fn(self, rhs: Self) -> core::option::Option<Self>
fn fforest_core::units::Ratio::checked_div fn(self, rhs: Self) -> core::option::Option<Self>
fn fforest_core::units::Ratio::checked_mul fn(self, rhs: Self) -> core::option::Option<Self>
fn fforest_core::units::Ratio::checked_neg fn(self) -> core::option::Option<Self>
fn fforest_core::units::Ratio::checked_sub fn(self, rhs: Self) -> core::option::Option<Self>
fn fforest_core::units::Ratio::den const fn(self) -> u64
fn fforest_core::units::Ratio::from_parts fn(num: i64, den: u64) -> core::result::Result<Self, fforest_core::units::UnitsError>
fn fforest_core::units::Ratio::new fn(num: i64, den: i64) -> core::result::Result<Self, fforest_core::units::UnitsError>
fn fforest_core::units::Ratio::num const fn(self) -> i64
fn fforest_core::units::RuleEditionRow::is_pinned const fn(&self) -> bool
fn fforest_core::units::SolidVolume::value const fn(&self) -> fforest_core::units::exact::ExactQty
fn fforest_core::units::UnitRegistry::bind_exact fn(&self, value: fforest_core::units::exact::ExactQty, bases: fforest_core::units::BasisSet) -> core::result::Result<fforest_core::units::bound::ExactValue, fforest_core::units::UnitsError>
fn fforest_core::units::UnitRegistry::constant fn(&self, id: &str) -> core::option::Option<&fforest_core::units::unit_registry::ConstantRow>
fn fforest_core::units::UnitRegistry::constants fn(&self) -> impl core::iter::traits::iterator::Iterator<Item = &fforest_core::units::unit_registry::ConstantRow>
fn fforest_core::units::UnitRegistry::convert_exact fn(&self, value: fforest_core::units::exact::ExactQty, bases: &fforest_core::units::BasisSet, constant: &str, scale: u8, rounding: core::option::Option<&fforest_core::money::Rounding>) -> core::result::Result<fforest_core::units::exact::ExactConversion, fforest_core::units::UnitsError>
fn fforest_core::units::UnitRegistry::embedded fn() -> core::result::Result<Self, fforest_core::units::unit_registry::UnitsRegistryError>
fn fforest_core::units::UnitRegistry::exact_from_f64 fn(&self, value: f64, unit: fforest_core::units::MeasUnit, bases: fforest_core::units::BasisSet, rounding: core::option::Option<&fforest_core::money::Rounding>) -> core::result::Result<(fforest_core::units::bound::ExactValue, fforest_core::money::RoundingRecord), fforest_core::units::UnitsError>
fn fforest_core::units::UnitRegistry::invert_exact fn(&self, value: fforest_core::units::exact::ExactQty, bases: &fforest_core::units::BasisSet, constant: &str, scale: u8, rounding: core::option::Option<&fforest_core::money::Rounding>) -> core::result::Result<fforest_core::units::exact::ExactConversion, fforest_core::units::UnitsError>
fn fforest_core::units::UnitRegistry::merch_spec fn(&self, id: &fforest_core::units::MerchSpecId) -> core::option::Option<&fforest_core::units::unit_registry::MerchSpecRow>
fn fforest_core::units::UnitRegistry::merch_specs fn(&self) -> impl core::iter::traits::iterator::Iterator<Item = &fforest_core::units::unit_registry::MerchSpecRow>
fn fforest_core::units::UnitRegistry::parse fn(bytes: &[u8]) -> core::result::Result<Self, fforest_core::units::unit_registry::UnitsRegistryError>
fn fforest_core::units::UnitRegistry::row fn(&self, id: fforest_core::units::MeasUnit) -> core::option::Option<&fforest_core::units::unit_registry::UnitRow>
fn fforest_core::units::UnitRegistry::rule_edition fn(&self, id: &fforest_core::units::RuleEditionId) -> core::option::Option<&fforest_core::units::unit_registry::RuleEditionRow>
fn fforest_core::units::UnitRegistry::rule_editions fn(&self) -> impl core::iter::traits::iterator::Iterator<Item = &fforest_core::units::unit_registry::RuleEditionRow>
fn fforest_core::units::UnitRegistry::units fn(&self) -> impl core::iter::traits::iterator::Iterator<Item = &fforest_core::units::unit_registry::UnitRow>
fn fforest_core::units::UnitRegistry::validate_exact fn(&self, value: &fforest_core::units::exact::ExactQty, bases: &fforest_core::units::BasisSet) -> core::result::Result<(), fforest_core::units::UnitsError>
fn fforest_core::units::UnitRegistry::validate_log_scale_basis fn(&self, bases: &fforest_core::units::BasisSet) -> core::result::Result<(), fforest_core::units::UnitsError>
fn fforest_core::units::UnitRegistry::validate_value fn(&self, value: &fforest_core::units::qty::QtyValue) -> core::result::Result<(), fforest_core::units::UnitsError>
fn fforest_core::units::UnitsError::code const fn(&self) -> core::option::Option<fforest_core::refusal::RefusalCode>
fn fforest_core::units::Unregistered::new fn(raw: impl core::convert::Into<alloc::string::String>, missing: impl core::iter::traits::collect::IntoIterator<Item = fforest_core::units::import::MissingDecl>) -> Self
fn fforest_core::units::Unregistered::refusal fn(&self, op: &str) -> fforest_core::refusal::Refusal
fn fforest_core::units::Unregistered::undeclared_foot fn(raw: impl core::convert::Into<alloc::string::String>) -> Self
fn fforest_core::units::Unregistered::view fn(&self) -> (&fforest_core::data_contract::Untrusted<alloc::string::String>, &alloc::collections::btree::set::BTreeSet<fforest_core::units::import::MissingDecl>)
fn fforest_core::units::ValidityBox::axes fn(&self) -> &[(fforest_core::units::validity::AxisKey, fforest_core::units::validity::AxisBound)]
fn fforest_core::units::ValidityBox::check fn(&self, point: &fforest_core::units::validity::BoxPoint) -> core::result::Result<(), fforest_core::units::validity::AxisFailure>
fn fforest_core::units::ValidityBox::intersection fn(&self, other: &Self) -> core::result::Result<core::option::Option<Self>, fforest_core::units::validity::BoxError>
fn fforest_core::units::ValidityBox::new fn(axes: alloc::vec::Vec<(fforest_core::units::validity::AxisKey, fforest_core::units::validity::AxisBound)>) -> core::result::Result<Self, fforest_core::units::validity::BoxError>
fn fforest_core::units::apply_card fn(card: &fforest_core::units::cards::ConversionCard, q: &fforest_core::units::application::MeasuredQty, binding: &fforest_core::units::application::CardBinding, book: &dyn fforest_core::units::application::CardBook, work: &mut fforest_core::money::wide::WorkBudget) -> core::result::Result<fforest_core::units::application::CardEvaluation, fforest_core::units::application::CardApplyError>
fn fforest_core::units::apply_card_interval fn(card: &fforest_core::units::cards::ConversionCard, lower: &fforest_core::units::application::MeasuredQty, upper: &fforest_core::units::application::MeasuredQty, binding: &fforest_core::units::application::CardBinding, book: &dyn fforest_core::units::application::CardBook, registry: &fforest_core::units::unit_registry::UnitRegistry, work: &mut fforest_core::money::wide::WorkBudget) -> core::result::Result<fforest_core::units::application_interval::CardIntervalEvaluation, fforest_core::units::application::CardApplyError>
fn fforest_core::units::check_edition_mix fn(a: &fforest_core::units::measurand::MeasurandId, b: &fforest_core::units::measurand::MeasurandId, index: &fforest_core::units::measurand::MappingIndex) -> core::result::Result<fforest_core::units::measurand::EditionMix, fforest_core::refusal::Refusal>
fn fforest_core::units::check_registered fn(book: &dyn fforest_core::units::application::CardBook, id: &fforest_core::ids::CardId, card: &fforest_core::units::cards::ConversionCard) -> core::result::Result<(), fforest_core::refusal::Refusal>
fn fforest_core::units::logrule::render fn<R: fforest_core::units::qty::LogRule>(edition: &fforest_core::units::RuleEditionId, _merch: &fforest_core::units::MerchSpecId, _log: &fforest_core::units::logrule::LogDims, reg: &fforest_core::units::unit_registry::UnitRegistry) -> core::result::Result<fforest_core::units::boardfeet::LogScaleBoardFeet<R>, fforest_core::refusal::Refusal>
fn fforest_core::units::logrule::renderer_status fn(edition: &fforest_core::units::RuleEditionId, reg: &fforest_core::units::unit_registry::UnitRegistry) -> fforest_core::units::logrule::RendererStatus
fn fforest_core::units::moisture::MoistureRepr::is_negative fn(self) -> bool
fn fforest_core::units::moisture::MoistureRepr::scale_mass_fraction fn(self, numerator: u64, denominator: u64) -> core::result::Result<Self, fforest_core::units::UnitsError>
fn fforest_core::units::moisture::dry_from_wet fn(mc_wb: fforest_core::units::ratio::Ratio) -> core::result::Result<fforest_core::units::ratio::Ratio, fforest_core::units::UnitsError>
fn fforest_core::units::moisture::oven_dry_from_green fn<R: fforest_core::units::moisture::MoistureRepr + super::qty::Arithmetic>(green: fforest_core::units::qty::Qty<fforest_core::units::qty::Mass, fforest_core::units::qty::MassGreen, R>, mc_wb: fforest_core::units::ratio::Ratio) -> core::result::Result<fforest_core::units::qty::Qty<fforest_core::units::qty::Mass, fforest_core::units::qty::MassOvenDry, R>, fforest_core::units::UnitsError>
fn fforest_core::units::moisture::wet_from_dry fn(mc_db: fforest_core::units::ratio::Ratio) -> core::result::Result<fforest_core::units::ratio::Ratio, fforest_core::units::UnitsError>
fn fforest_core::units::render_log_rule fn<R: fforest_core::units::qty::LogRule>(edition: &fforest_core::units::RuleEditionId, _merch: &fforest_core::units::MerchSpecId, _log: &fforest_core::units::logrule::LogDims, reg: &fforest_core::units::unit_registry::UnitRegistry) -> core::result::Result<fforest_core::units::boardfeet::LogScaleBoardFeet<R>, fforest_core::refusal::Refusal>
fn fforest_core::units::renderer_status fn(edition: &fforest_core::units::RuleEditionId, reg: &fforest_core::units::unit_registry::UnitRegistry) -> fforest_core::units::logrule::RendererStatus
mod fforest_core::assurance mod assurance
mod fforest_core::assurance::crossings mod crossings
mod fforest_core::authz mod authz
mod fforest_core::authz::eligibility mod eligibility
mod fforest_core::authz::m1_subset mod m1_subset
mod fforest_core::authz::ratify mod ratify
mod fforest_core::canonical mod canonical
mod fforest_core::card_conventions mod card_conventions
mod fforest_core::cas mod cas
mod fforest_core::claim mod claim
mod fforest_core::claim::track mod track
mod fforest_core::data_contract mod data_contract
mod fforest_core::data_contract::exchange mod exchange
mod fforest_core::data_contract::fia_baseline mod fia_baseline
mod fforest_core::data_contract::fia_due mod fia_due
mod fforest_core::data_contract::licence_check mod licence_check
mod fforest_core::data_contract::notice_bundle mod notice_bundle
mod fforest_core::data_contract::obs_guard mod obs_guard
mod fforest_core::data_contract::provenance mod provenance
mod fforest_core::data_contract::resolver mod resolver
mod fforest_core::evidence_outcome mod evidence_outcome
mod fforest_core::ids mod ids
mod fforest_core::kernelctl mod kernelctl
mod fforest_core::lift mod lift
mod fforest_core::lift::det mod det
mod fforest_core::lift::eft mod eft
mod fforest_core::lift::hash mod hash
mod fforest_core::lift::philox mod philox
mod fforest_core::lift::qmc mod qmc
mod fforest_core::math mod math
mod fforest_core::money mod money
mod fforest_core::money::discount mod discount
mod fforest_core::money::fa_laws mod fa_laws
mod fforest_core::money::fx mod fx
mod fforest_core::money::post mod post
mod fforest_core::money::wide mod wide
mod fforest_core::rand mod rand
mod fforest_core::refusal mod refusal
mod fforest_core::registry mod registry
mod fforest_core::sha256 mod sha256
mod fforest_core::snapshot mod snapshot
mod fforest_core::time mod time
mod fforest_core::time::calendar mod calendar
mod fforest_core::time::temporal mod temporal
mod fforest_core::time::tzif mod tzif
mod fforest_core::units mod units
mod fforest_core::units::logrule mod logrule
mod fforest_core::units::moisture mod moisture
struct fforest_core::assurance::AdvVerdict struct { pub outcome: fforest_core::assurance::AdvVerdictOutcome, pub observed: fforest_core::canonical::Value }
struct fforest_core::assurance::AdversarialCase struct { pub key: alloc::string::String, pub domain: fforest_core::ids::Digest32, pub assumptions: alloc::vec::Vec<alloc::string::String>, pub failure_mode: alloc::string::String, pub generator: fforest_core::ids::Digest32, pub input: fforest_core::ids::Digest32, pub minimized: fforest_core::ids::Digest32, pub expected: fforest_core::ids::Digest32, pub verdict: fforest_core::ids::Digest32, pub reviewer: fforest_core::ids::Principal }
struct fforest_core::assurance::CardPin struct { pub fsim_rev: alloc::string::String, pub files: alloc::vec::Vec<fforest_core::assurance::CardPinFile> }
struct fforest_core::assurance::CardPinFile struct { pub path: alloc::string::String, pub git_blob_hex: alloc::string::String, pub digest: fforest_core::ids::Digest32, pub rows: alloc::vec::Vec<u32> }
struct fforest_core::assurance::CrossingError struct { pub code: u16, pub locator: alloc::string::String, pub detail: alloc::string::String }
struct fforest_core::assurance::CrossingRow struct { pub crossing: alloc::string::String, pub from: fforest_core::assurance::crossings::ClosureId, pub to: fforest_core::assurance::crossings::ClosureId, pub formats: alloc::vec::Vec<alloc::string::String>, pub owner: alloc::string::String }
struct fforest_core::assurance::GateAddendum struct { pub prior: fforest_core::ids::GateRecordId, pub study: fforest_core::ids::Digest32, pub new_evidence: fforest_core::ids::Digest32, pub checked_at: fforest_core::authz::ratify::AnchoredTime, pub verdict: fforest_core::assurance::Verdict, pub assessment: fforest_core::ids::Digest32, pub approved_by: fforest_core::ids::Principal }
struct fforest_core::assurance::GateDef struct { pub id: fforest_core::ids::GateId, pub claim: fforest_core::assurance::ClaimType, pub owner: fforest_core::ids::SectionRef, pub runs: alloc::vec::Vec<fforest_core::assurance::GateRun>, pub threshold: alloc::string::String, pub alias_of: core::option::Option<fforest_core::ids::GateId>, pub arms: alloc::vec::Vec<fforest_core::ids::KillId>, pub alpha: core::option::Option<fforest_core::units::ratio::Ratio>, pub operating_curve: alloc::vec::Vec<(alloc::string::String, fforest_core::units::ratio::Ratio)> }
struct fforest_core::assurance::GateMeasurementRecord struct { pub gate: fforest_core::ids::GateId, pub definition: fforest_core::ids::Digest32, pub scope: alloc::string::String, pub milestone: fforest_core::ids::Milestone, pub run: u32, pub alpha_run: core::option::Option<fforest_core::units::ratio::Ratio>, pub command: alloc::vec::Vec<alloc::string::String>, pub exit_code: i32, pub inputs: alloc::vec::Vec<fforest_core::ids::Digest32>, pub outputs: fforest_core::ids::Digest32, pub commit: fforest_core::assurance::GitObjectId, pub tree: fforest_core::assurance::GitObjectId, pub xtask_sha256: fforest_core::ids::Sha256, pub cargo_lock_sha256: fforest_core::ids::Sha256, pub host: fforest_core::ids::HostId, pub measurements: fforest_core::ids::Digest32, pub n: u64, pub n_eff: core::option::Option<fforest_core::units::ratio::Ratio>, pub synthetic: bool, pub verdict: fforest_core::assurance::Verdict, pub applicability_evidence: core::option::Option<fforest_core::ids::Digest32>, pub dispositions: alloc::vec::Vec<(fforest_core::ids::KillId, fforest_core::ids::Digest32)>, pub bead: fforest_core::ids::BeadId }
struct fforest_core::assurance::GateRun struct { pub milestone: fforest_core::ids::Milestone, pub scope: alloc::string::String, pub applicability: core::option::Option<alloc::string::String> }
struct fforest_core::assurance::OracleCaptureRecord struct { pub oracle: fforest_core::ids::OracleId, pub tool_sha256: core::option::Option<fforest_core::ids::Sha256>, pub version: alloc::string::String, pub platform: alloc::string::String, pub inputs: fforest_core::ids::Digest32, pub outputs: fforest_core::ids::Digest32, pub command: alloc::string::String, pub captured_by: fforest_core::ids::Principal, pub reviewed_by: core::option::Option<fforest_core::ids::Principal>, pub captured_at: fforest_core::time::ForestTime, pub licence: fforest_core::data_contract::LicenceSet, pub bead: fforest_core::ids::BeadId }
struct fforest_core::assurance::crossings::CrossingError struct { pub code: u16, pub locator: alloc::string::String, pub detail: alloc::string::String }
struct fforest_core::assurance::crossings::CrossingRow struct { pub crossing: alloc::string::String, pub from: fforest_core::assurance::crossings::ClosureId, pub to: fforest_core::assurance::crossings::ClosureId, pub formats: alloc::vec::Vec<alloc::string::String>, pub owner: alloc::string::String }
struct fforest_core::authz::AnchoredTime struct { pub at: fforest_core::time::ForestTime, pub witness: core::option::Option<fforest_core::ids::Digest32> }
struct fforest_core::authz::ClassCommitment struct { .. }
struct fforest_core::authz::EligibilityDecision struct { pub kind: fforest_core::authz::eligibility::RealEligibility, pub scope: fforest_core::ids::Digest32, pub world: fforest_core::ids::context::WorldKind, pub basis: fforest_core::ids::Digest32, pub approved_by: fforest_core::ids::Principal, pub expires_at: fforest_core::authz::ratify::AnchoredTime, pub verdict: fforest_core::authz::eligibility::EligibilityVerdict }
struct fforest_core::authz::EligibilityScope struct { pub tenant: fforest_core::ids::TenantId, pub purpose: alloc::string::String, pub subject: fforest_core::authz::eligibility::EligibilitySubject }
struct fforest_core::authz::EligibilityUse struct<'a> { pub kind: fforest_core::authz::eligibility::RealEligibility, pub scope: fforest_core::ids::Digest32, pub world: &'a fforest_core::ids::context::WorldKind, pub implicit_real: bool, pub effect: bool, pub now: fforest_core::authz::ratify::AnchoredTime, pub rights_current: bool, pub revoked: bool, pub deployment_open: bool, pub decision_grade: bool, pub within_tolerance: core::option::Option<bool>, pub evidence_synthetic: bool, pub signer_verified: core::option::Option<bool>, pub approver_authorized: core::option::Option<bool> }
struct fforest_core::authz::HumanRoot struct { .. }
struct fforest_core::authz::Label struct { pub tier: fforest_core::authz::LabelTier, pub tenants: alloc::collections::btree::set::BTreeSet<fforest_core::ids::TenantId>, pub funds: alloc::collections::btree::set::BTreeSet<fforest_core::ids::FundId>, pub walls: alloc::collections::btree::set::BTreeSet<fforest_core::ids::WallId>, pub ndas: alloc::collections::btree::set::BTreeSet<fforest_core::ids::NdaId>, pub licences: fforest_core::data_contract::LicenceSet, pub ocap: alloc::collections::btree::set::BTreeSet<fforest_core::authz::OcapEntry>, pub basket_sides: alloc::collections::btree::set::BTreeSet<(fforest_core::ids::BasketId, fforest_core::authz::BasketSide)>, pub statutory: alloc::collections::btree::set::BTreeSet<fforest_core::authz::StatutoryFlag> }
struct fforest_core::authz::LicenceSet struct { pub tiers: alloc::collections::btree::set::BTreeSet<fforest_core::data_contract::LicenceTierKey>, pub sources: alloc::collections::btree::map::BTreeMap<alloc::string::String, fforest_core::data_contract::SourceObligation> }
struct fforest_core::authz::NoticeEntry struct { pub source_id: alloc::string::String, pub licence_id: alloc::string::String, pub text: alloc::string::String, pub change_note: core::option::Option<alloc::string::String> }
struct fforest_core::authz::OcapEntry struct { pub nation: fforest_core::ids::NationId, pub agreement: core::option::Option<fforest_core::ids::Digest32>, pub mode: fforest_core::authz::PossessionMode, pub scope: fforest_core::authz::SubjectScope, pub rights: alloc::collections::btree::set::BTreeSet<alloc::string::String> }
struct fforest_core::authz::PlanDigest struct(pub fforest_core::ids::Digest32);
struct fforest_core::authz::PlanLineRef struct { pub plan: fforest_core::authz::ratify::PlanDigest, pub version: u32, pub line: fforest_core::ids::PlanLineId }
struct fforest_core::authz::Ratification struct { pub plan: fforest_core::authz::ratify::PlanDigest, pub version: u32, pub roots: alloc::vec::Vec<fforest_core::authz::ratify::HumanRoot>, pub at: fforest_core::authz::ratify::AnchoredTime }
struct fforest_core::authz::Signature struct(pub [u8; 64]);
struct fforest_core::authz::SourceObligation struct { pub terms_sha256: fforest_core::ids::Sha256, pub terms_version: alloc::string::String, pub tier: fforest_core::data_contract::LicenceTierKey, pub uses: alloc::collections::btree::set::BTreeSet<fforest_core::data_contract::AllowedUse>, pub isolation: core::option::Option<(fforest_core::data_contract::IsolationBoundary, usize)>, pub notice: core::option::Option<fforest_core::data_contract::NoticeEntry>, pub entitlement: core::option::Option<fforest_core::ids::Digest32>, pub lineage: alloc::vec::Vec<alloc::string::String> }
struct fforest_core::authz::SubjectScope struct { pub units: alloc::vec::Vec<fforest_core::ids::UnitId>, pub tracts: alloc::vec::Vec<fforest_core::ids::TractId>, pub basket: core::option::Option<fforest_core::ids::BasketId> }
struct fforest_core::authz::TruthCommitment struct { .. }
struct fforest_core::authz::Untrusted struct<T>(pub T);
struct fforest_core::authz::eligibility::EligibilityDecision struct { pub kind: fforest_core::authz::eligibility::RealEligibility, pub scope: fforest_core::ids::Digest32, pub world: fforest_core::ids::context::WorldKind, pub basis: fforest_core::ids::Digest32, pub approved_by: fforest_core::ids::Principal, pub expires_at: fforest_core::authz::ratify::AnchoredTime, pub verdict: fforest_core::authz::eligibility::EligibilityVerdict }
struct fforest_core::authz::eligibility::EligibilityScope struct { pub tenant: fforest_core::ids::TenantId, pub purpose: alloc::string::String, pub subject: fforest_core::authz::eligibility::EligibilitySubject }
struct fforest_core::authz::eligibility::EligibilityUse struct<'a> { pub kind: fforest_core::authz::eligibility::RealEligibility, pub scope: fforest_core::ids::Digest32, pub world: &'a fforest_core::ids::context::WorldKind, pub implicit_real: bool, pub effect: bool, pub now: fforest_core::authz::ratify::AnchoredTime, pub rights_current: bool, pub revoked: bool, pub deployment_open: bool, pub decision_grade: bool, pub within_tolerance: core::option::Option<bool>, pub evidence_synthetic: bool, pub signer_verified: core::option::Option<bool>, pub approver_authorized: core::option::Option<bool> }
struct fforest_core::authz::m1_subset::EffectStateView struct { pub occurrence: fforest_core::ids::OccurrenceId, pub state: fforest_core::authz::m1_subset::EffectState, pub attested_by: fforest_core::ids::ServiceId }
struct fforest_core::authz::m1_subset::MandateView struct { pub id: fforest_core::ids::MandateId, pub remaining_budget: fforest_core::ids::ClaimRef, pub pending_exposure: fforest_core::ids::ClaimRef, pub expires: fforest_core::authz::ratify::AnchoredTime }
struct fforest_core::authz::m1_subset::PlanInvalidated struct { pub changed: alloc::vec::Vec<fforest_core::refusal::StaleRef>, pub fresh_plan: core::option::Option<fforest_core::ids::PlanDigest> }
struct fforest_core::authz::ratify::AnchoredTime struct { pub at: fforest_core::time::ForestTime, pub witness: core::option::Option<fforest_core::ids::Digest32> }
struct fforest_core::authz::ratify::HumanRoot struct { .. }
struct fforest_core::authz::ratify::PlanDigest struct(pub fforest_core::ids::Digest32);
struct fforest_core::authz::ratify::PlanLineRef struct { pub plan: fforest_core::authz::ratify::PlanDigest, pub version: u32, pub line: fforest_core::ids::PlanLineId }
struct fforest_core::authz::ratify::Ratification struct { pub plan: fforest_core::authz::ratify::PlanDigest, pub version: u32, pub roots: alloc::vec::Vec<fforest_core::authz::ratify::HumanRoot>, pub at: fforest_core::authz::ratify::AnchoredTime }
struct fforest_core::authz::ratify::Signature struct(pub [u8; 64]);
struct fforest_core::canonical::Error struct { pub at: usize, pub message: alloc::string::String }
struct fforest_core::card_conventions::CardBasisUnmapped struct { pub pack: alloc::string::String, pub axis: alloc::string::String }
struct fforest_core::card_conventions::CardConventionRow struct { pub pack: alloc::string::String, pub axis: alloc::string::String, pub basis: alloc::string::String, pub citation: alloc::string::String }
struct fforest_core::cas::BuildPlan struct { pub object: fforest_core::cas::CasObject, pub nodes: alloc::vec::Vec<fforest_core::cas::EncodedNode> }
struct fforest_core::cas::Builder struct { .. }
struct fforest_core::cas::CasObject struct { pub root: fforest_core::ids::Digest32, pub len: u64, pub chunks: alloc::vec::Vec<fforest_core::ids::Digest32> }
struct fforest_core::cas::EncodedNode struct { pub digest: fforest_core::ids::Digest32, pub bytes: alloc::vec::Vec<u8> }
struct fforest_core::cas::Node struct { .. }
struct fforest_core::cas::VerifiedTree struct { pub object: fforest_core::cas::CasObject, pub objects: alloc::collections::btree::set::BTreeSet<fforest_core::ids::Digest32> }
struct fforest_core::claim::TrackRecord struct { pub kind: alloc::string::String, pub subject: alloc::string::String, pub track: fforest_core::claim::track::Track }
struct fforest_core::claim::track::TrackRecord struct { pub kind: alloc::string::String, pub subject: alloc::string::String, pub track: fforest_core::claim::track::Track }
struct fforest_core::data_contract::AdmittedInput struct { pub synthetic: bool, pub mvc_tier: core::option::Option<fforest_core::data_contract::lane::MvcTier>, pub licences: fforest_core::data_contract::LicenceSet, pub confidentiality: fforest_core::authz::Label, pub notice_bundle: core::option::Option<fforest_core::data_contract::lane::NoticeBundle>, pub notice_digest: core::option::Option<fforest_core::ids::Sha256>, pub coverage_gaps: alloc::vec::Vec<fforest_core::data_contract::provenance::GapMaskRef> }
struct fforest_core::data_contract::AnalogFringe struct { pub kind: fforest_core::units::cards::ProductClass, pub haul_cell: fforest_core::ids::CellId, pub remainder: fforest_core::units::exact::ExactQty, pub facilities: u32, pub cap: fforest_core::units::exact::ExactQty }
struct fforest_core::data_contract::AnalogMillEvent struct { pub node: alloc::string::String, pub kind: fforest_core::data_contract::exchange::MillEventKind, pub at: fforest_core::time::ForestTime, pub document: fforest_core::time::CivilDate, pub available: fforest_core::time::ForestTime, pub revision: fforest_core::data_contract::exchange::MillEventRevision, pub supersedes: core::option::Option<fforest_core::ids::Digest32>, pub shifts: core::option::Option<u8>, pub end: core::option::Option<fforest_core::time::ForestTime>, pub evidence: fforest_core::ids::Digest32 }
struct fforest_core::data_contract::AnalogMillNode struct { pub id: alloc::string::String, pub kind: fforest_core::units::cards::ProductClass, pub haul_cell: fforest_core::ids::CellId, pub facility_group: alloc::string::String, pub receipts: fforest_core::units::exact::ExactQty, pub receipt_year: u16, pub receipt_class: fforest_core::units::evidence::EvidenceClass, pub capacity: core::option::Option<fforest_core::units::exact::ExactQty>, pub capacity_class: fforest_core::units::evidence::EvidenceClass, pub opened_at: core::option::Option<fforest_core::time::ForestTime>, pub residue_outlets: alloc::vec::Vec<alloc::string::String> }
struct fforest_core::data_contract::AnalogMillUniverse struct { pub version: u16, pub id: alloc::string::String, pub wedge: alloc::string::String, pub as_of: fforest_core::time::ForestTime, pub nodes: alloc::vec::Vec<fforest_core::data_contract::exchange::AnalogMillNode>, pub fringe: alloc::vec::Vec<fforest_core::data_contract::exchange::AnalogFringe>, pub out_of_radius: alloc::vec::Vec<(fforest_core::units::cards::ProductClass, fforest_core::units::exact::ExactQty)>, pub events: alloc::vec::Vec<fforest_core::data_contract::exchange::AnalogMillEvent>, pub sources: fforest_core::data_contract::LicenceSet, pub label: fforest_core::authz::Label }
struct fforest_core::data_contract::CallerClearance struct { pub max_tier: fforest_core::authz::LabelTier, pub tenants: alloc::collections::btree::set::BTreeSet<fforest_core::ids::TenantId>, pub funds: alloc::collections::btree::set::BTreeSet<fforest_core::ids::FundId>, pub walls: alloc::collections::btree::set::BTreeSet<fforest_core::ids::WallId>, pub ndas: alloc::collections::btree::set::BTreeSet<fforest_core::ids::NdaId> }
struct fforest_core::data_contract::CaptureCosts struct { pub implementation: fforest_core::money::amount::Money, pub transaction: fforest_core::money::amount::Money, pub working_capital: fforest_core::money::amount::Money, pub financing: fforest_core::money::amount::Money, pub inventory_exposure: fforest_core::money::amount::Money, pub counterparty_risk: fforest_core::money::amount::Money }
struct fforest_core::data_contract::CauseProtocol struct { pub cause_code: fforest_core::units::known::Known<u16>, pub status_edition: alloc::string::String }
struct fforest_core::data_contract::CoverageMask struct { pub source_id: alloc::string::String, pub product_id: core::option::Option<alloc::string::String>, pub crs: alloc::string::String, pub covered: alloc::vec::Vec<alloc::string::String> }
struct fforest_core::data_contract::DataLaneProvenance struct { pub synthetic: bool, pub mvc_tier: core::option::Option<fforest_core::data_contract::lane::MvcTier>, pub license_ceiling: core::option::Option<fforest_core::data_contract::LicenceTierKey>, pub confidentiality_join: fforest_core::authz::Label, pub notice_digest: core::option::Option<fforest_core::ids::Sha256>, pub coverage_gaps: alloc::vec::Vec<fforest_core::ids::Digest32> }
struct fforest_core::data_contract::DataSourceRecord struct { pub source_id: alloc::string::String, pub canonical_url: alloc::string::String, pub retrieved: fforest_core::time::evidence::RecordTime, pub content_sha256: fforest_core::ids::Sha256, pub terms_url: alloc::string::String, pub terms_sha256: fforest_core::ids::Sha256, pub vintage_tag: alloc::string::String, pub products: alloc::vec::Vec<fforest_core::data_contract::resolver::ProductRecord>, pub coverage_mask_ref: core::option::Option<fforest_core::ids::Digest32>, pub licence: fforest_core::data_contract::LicenceTier, pub confidentiality: fforest_core::authz::Label, pub mvc_tier: fforest_core::data_contract::lane::MvcTier, pub dialect_id: alloc::string::String }
struct fforest_core::data_contract::EcoUnitCode struct(pub alloc::string::String);
struct fforest_core::data_contract::EmittedRow struct { pub row: u64, pub state: fforest_core::data_contract::RowState, pub cells: alloc::vec::Vec<fforest_core::data_contract::lane::EmittedCell> }
struct fforest_core::data_contract::Entitlement struct { pub tenant: alloc::string::String, pub contract_sha256: fforest_core::ids::Sha256, pub from: fforest_core::time::CivilDate, pub until: core::option::Option<fforest_core::time::CivilDate>, pub uses: alloc::collections::btree::set::BTreeSet<fforest_core::data_contract::AllowedUse> }
struct fforest_core::data_contract::ExportBundle struct { pub policy: fforest_core::data_contract::lane::ProductPolicy, pub as_of: fforest_core::time::ForestTime, pub members: alloc::vec::Vec<fforest_core::data_contract::licence_check::ExportMember>, pub raw_source_digests: alloc::collections::btree::map::BTreeMap<alloc::string::String, fforest_core::ids::Sha256> }
struct fforest_core::data_contract::ExportMember struct { pub name: alloc::string::String, pub kind: fforest_core::data_contract::licence_check::ExportKind, pub source_ids: alloc::vec::Vec<alloc::string::String>, pub bytes: alloc::vec::Vec<u8> }
struct fforest_core::data_contract::ExportReceipt struct { pub corpus_id: alloc::string::String, pub as_of: fforest_core::time::ForestTime, pub notice_digest: core::option::Option<fforest_core::ids::Sha256>, pub member_digests: alloc::vec::Vec<(alloc::string::String, fforest_core::ids::Sha256)> }
struct fforest_core::data_contract::FiaEpochEntry struct { pub id: fforest_core::ids::Digest32, pub lineage: fforest_core::ids::Digest32, pub county: fforest_core::ids::Fips, pub prev_meas_year: u16, pub meas_year: u16, pub water_mm_y: fforest_core::units::known::Known<fforest_core::units::qty::QtyValue> }
struct fforest_core::data_contract::FiaHoldoutManifest struct { pub snapshot_sha256: fforest_core::ids::Sha256, pub snapshots: alloc::vec::Vec<fforest_core::data_contract::fia::FiaSnapshotRef>, pub train_as_of: fforest_core::time::ForestTime, pub volume_edition: alloc::string::String, pub holdout_evalids: alloc::vec::Vec<(fforest_core::data_contract::fia::StateCode, fforest_core::data_contract::fia::EvalType, u32)>, pub entries: alloc::vec::Vec<fforest_core::data_contract::fia::FiaEpochEntry>, pub manifest_digest: fforest_core::ids::Digest32 }
struct fforest_core::data_contract::FiaPairCond struct { pub cond_id: u8, pub condprop: fforest_core::units::ratio::Ratio, pub slope_pct: fforest_core::units::known::Known<u16>, pub aspect_deg: fforest_core::units::known::Known<u16>, pub si_ft: fforest_core::units::known::Known<fforest_core::units::qty::QtyValue>, pub stdage_y: fforest_core::units::known::Known<u16>, pub siteclcd: fforest_core::units::known::Known<u8>, pub fortypcd: u16, pub stdorgcd: u8, pub trtcd: [u8; 3], pub site_trees: alloc::vec::Vec<fforest_core::data_contract::fia::FiaSiteTree> }
struct fforest_core::data_contract::FiaPairCorpus struct { pub snapshot_sha256: fforest_core::ids::Sha256, pub snapshots: alloc::vec::Vec<fforest_core::data_contract::fia::FiaSnapshotRef>, pub as_of: fforest_core::time::ForestTime, pub volume_edition: alloc::string::String, pub evalids: alloc::vec::Vec<(fforest_core::data_contract::fia::StateCode, fforest_core::data_contract::fia::EvalType, u32)>, pub holdout: fforest_core::ids::Digest32, pub pairs: alloc::vec::Vec<fforest_core::data_contract::fia::FiaPairRow> }
struct fforest_core::data_contract::FiaPairRow struct { pub id: fforest_core::ids::Digest32, pub lineage: fforest_core::ids::Digest32, pub county: fforest_core::ids::Fips, pub prev_meas_year: u16, pub meas_year: u16, pub remper_y: fforest_core::units::ratio::Ratio, pub water_mm_y: fforest_core::units::known::Known<fforest_core::units::qty::QtyValue>, pub site: fforest_core::units::known::Known<fforest_core::ids::CardRef>, pub eco_unit: fforest_core::units::known::Known<fforest_core::data_contract::EcoUnitCode>, pub conds: alloc::vec::Vec<fforest_core::data_contract::fia::FiaPairCond>, pub stems: alloc::vec::Vec<fforest_core::data_contract::fia::FiaPairTree> }
struct fforest_core::data_contract::FiaPairTree struct { pub species: fforest_core::data_contract::fia::SpeciesCode, pub cond_id: u8, pub prev_dbh: core::option::Option<fforest_core::units::qty::QtyValue>, pub dbh: fforest_core::units::known::Known<fforest_core::units::qty::QtyValue>, pub prev_ht: fforest_core::units::known::Known<fforest_core::units::qty::QtyValue>, pub ht: fforest_core::units::known::Known<fforest_core::units::qty::QtyValue>, pub prev_cr_pct: fforest_core::units::known::Known<u8>, pub tpa: fforest_core::units::qty::QtyValue, pub condition_ba: fforest_core::units::qty::QtyValue, pub status: fforest_core::data_contract::fia::FiaTreeStatus, pub at_risk_y: fforest_core::units::Interval<fforest_core::units::ratio::Ratio>, pub censoring: fforest_core::data_contract::fia::CensoringRecord, pub cause: fforest_core::data_contract::fia::CauseProtocol, pub meas_protocol: fforest_core::data_contract::fia::StemMeasurementProtocol }
struct fforest_core::data_contract::FiaRotationPin struct { pub statecd: u8, pub target_y: u16, pub prev: (u16, u8, u8), pub target: (u8, u8), pub field_day_lo: fforest_core::time::ForestTime, pub frame: fforest_core::ids::SnapshotId, pub evidence: alloc::vec::Vec<fforest_core::snapshot::DocRef> }
struct fforest_core::data_contract::FiaSiteTree struct { pub species: fforest_core::data_contract::fia::SpeciesCode, pub dbh: fforest_core::units::qty::QtyValue, pub ht: fforest_core::units::qty::QtyValue, pub age_at_dbh_y: u16 }
struct fforest_core::data_contract::FiaSlot struct { pub slot: fforest_core::ids::Digest32, pub statecd: u8, pub prev_invyr: u16, pub prev_cycle: u8, pub prev_subcycle: u8 }
struct fforest_core::data_contract::FiaSlotOutcome struct { pub slot: fforest_core::ids::Digest32, pub status: core::option::Option<u8>, pub measured: core::option::Option<fforest_core::time::ForestTime>, pub ambiguous: bool, pub duplicate: bool }
struct fforest_core::data_contract::FiaSnapshotRef struct { pub state: fforest_core::data_contract::fia::StateCode, pub source: fforest_core::ids::SourceId, pub release: alloc::string::String, pub content_sha256: fforest_core::ids::Sha256 }
struct fforest_core::data_contract::FvsSnEcoUnit struct(pub alloc::string::String);
struct fforest_core::data_contract::GapMaskRef struct { pub digest: fforest_core::ids::Digest32, pub label: fforest_core::authz::Label }
struct fforest_core::data_contract::IncomeStream struct { pub right: fforest_core::data_contract::rights::RightKind, pub class: fforest_core::data_contract::rights::IncomeClass, pub terms: fforest_core::ids::ClaimRef, pub inputs: alloc::vec::Vec<fforest_core::ids::ClaimRef>, pub instrument: core::option::Option<fforest_core::snapshot::DocRef> }
struct fforest_core::data_contract::IngestLeafResult struct { pub leaf: alloc::string::String, pub staged: alloc::vec::Vec<(alloc::string::String, fforest_core::ids::Digest32)>, pub refusal: core::option::Option<fforest_core::refusal::Refusal> }
struct fforest_core::data_contract::LandbaseProvenance struct { pub landbase_id: alloc::string::String, pub synthetic: bool, pub transferred: bool }
struct fforest_core::data_contract::LicenceSet struct { pub tiers: alloc::collections::btree::set::BTreeSet<fforest_core::data_contract::LicenceTierKey>, pub sources: alloc::collections::btree::map::BTreeMap<alloc::string::String, fforest_core::data_contract::SourceObligation> }
struct fforest_core::data_contract::MillRankKey struct { pub rank_key: fforest_core::rand::PhiloxKey, pub haul_cells: alloc::vec::Vec<fforest_core::ids::CellId> }
struct fforest_core::data_contract::MirrorReceipt struct { pub source_id: alloc::string::String, pub tool: alloc::string::String, pub argv: alloc::vec::Vec<alloc::string::String>, pub http_status: u16, pub headers_sha256: fforest_core::ids::Sha256, pub body_bytes: u64, pub content_sha256: fforest_core::ids::Sha256, pub terms_sha256: fforest_core::ids::Sha256, pub members: alloc::vec::Vec<(alloc::string::String, fforest_core::ids::Sha256)>, pub retrieved: fforest_core::time::evidence::RecordTime }
struct fforest_core::data_contract::NativeSupport struct { pub cell_m: f64, pub positional_rmse_m: core::option::Option<f64> }
struct fforest_core::data_contract::NoticeBundle struct { pub entries: alloc::vec::Vec<fforest_core::data_contract::lane::NoticeLine>, pub notice_txt: fforest_core::ids::Sha256 }
struct fforest_core::data_contract::NoticeEntry struct { pub source_id: alloc::string::String, pub licence_id: alloc::string::String, pub text: alloc::string::String, pub change_note: core::option::Option<alloc::string::String> }
struct fforest_core::data_contract::NoticeLine struct { pub entry: fforest_core::data_contract::NoticeEntry, pub licence_url: alloc::string::String, pub terms_sha256: fforest_core::ids::Sha256 }
struct fforest_core::data_contract::ObjectiveUnit struct { pub mandate: fforest_core::data_contract::objective::MandateKind, pub horizon: fforest_core::units::Interval<fforest_core::time::ForestTime>, pub basis: fforest_core::money::basis::MoneyBasis, pub denominator: fforest_core::data_contract::objective::ObjectiveDenominator }
struct fforest_core::data_contract::ObjectiveValue struct { pub amount: fforest_core::data_contract::objective::ObjectiveAmount, pub unit: fforest_core::data_contract::objective::ObjectiveUnit }
struct fforest_core::data_contract::ObservationClaim struct<'a> { pub measurand: &'a fforest_core::units::measurand::MeasurandId, pub single_pixel_stand_truth: bool, pub evalid: core::option::Option<&'a fforest_core::ids::EvalId>, pub multiple_evalids: bool }
struct fforest_core::data_contract::OutcomeProductRecord struct { pub product_id: alloc::string::String, pub source_key: alloc::string::String, pub method: fforest_core::data_contract::resolver::EvidenceMethod, pub measurand: fforest_core::units::measurand::MeasurandId, pub evalid: core::option::Option<fforest_core::ids::EvalId> }
struct fforest_core::data_contract::PackedDamage struct(pub u32);
struct fforest_core::data_contract::PlanLineStaleNotice struct { pub unit: fforest_core::ids::UnitId, pub requirement: fforest_core::ids::RequirementId, pub event: fforest_core::ids::EventId, pub unit_epoch: u64, pub at: fforest_core::time::ForestTime }
struct fforest_core::data_contract::PresaleManifest struct { pub source_id: alloc::string::String, pub package: alloc::string::String, pub sale_date: alloc::string::String, pub snapshot: fforest_core::ids::SnapshotId, pub text_sha256: core::option::Option<fforest_core::ids::Sha256>, pub patterns_sha256: fforest_core::ids::Sha256, pub breakdowns: alloc::vec::Vec<alloc::string::String>, pub qualifying: bool, pub review: bool, pub reason: core::option::Option<alloc::string::String> }
struct fforest_core::data_contract::ProductRecord struct { pub product_id: alloc::string::String, pub fields: alloc::vec::Vec<alloc::string::String>, pub method: fforest_core::data_contract::resolver::EvidenceMethod, pub error_model: core::option::Option<fforest_core::ids::Digest32>, pub lineage: alloc::collections::btree::set::BTreeSet<alloc::string::String>, pub native: core::option::Option<fforest_core::data_contract::resolver::NativeSupport> }
struct fforest_core::data_contract::PromoteReceipt struct { pub format_id: alloc::string::String, pub digest: fforest_core::ids::Digest32, pub staged_path: alloc::string::String, pub promoted_path: alloc::string::String, pub checks: alloc::vec::Vec<alloc::string::String> }
struct fforest_core::data_contract::QoeCheckReport struct { pub entity: fforest_core::ids::EntityId, pub period: fforest_core::time::PeriodId, pub rules_version: fforest_core::units::RuleEditionId, pub basis: fforest_core::money::basis::MoneyBasisId, pub window: fforest_core::units::Interval<fforest_core::time::ForestTime>, pub classes: [alloc::vec::Vec<fforest_core::data_contract::qoe::QoeFlag>; 9], pub pack: fforest_core::ids::Digest32 }
struct fforest_core::data_contract::QoeFlag struct { pub class: u8, pub kind: fforest_core::data_contract::qoe::QoeFindingKind, pub basis: fforest_core::data_contract::qoe::ValuationBasis, pub metric: fforest_core::ids::ClaimRef, pub threshold: fforest_core::ids::ClaimRef, pub rules_version: fforest_core::units::RuleEditionId }
struct fforest_core::data_contract::QuarantineReport struct { pub source_id: alloc::string::String, pub dialect_id: alloc::string::String, pub vendor: alloc::string::String, pub version: alloc::string::String, pub input_sha256: fforest_core::ids::Sha256, pub max_bytes: u64, pub max_rows: u64, pub rows_read: u64, pub rows_emitted: u64, pub rows_redacted: u64, pub rows_not_observable: u64, pub rows_dropped: u64, pub notices: alloc::vec::Vec<fforest_core::data_contract::NoticeEntry>, pub pii_tokens_detected: u64, pub cas_digest: fforest_core::ids::Digest32, pub stderr_digest: core::option::Option<fforest_core::ids::Digest32>, pub transferred: bool }
struct fforest_core::data_contract::ResolverSourceSpec struct { pub source_key: alloc::string::String, pub stream_id: alloc::string::String, pub region_domain: alloc::string::String, pub cluster_unit: alloc::string::String, pub unit_basis: alloc::string::String, pub outcome_vintage_rule: fforest_core::data_contract::resolver::OutcomeVintageRule, pub expected_lag_days: (u32, u32), pub cadence: fforest_core::data_contract::resolver::Cadence, pub prior_rho: core::option::Option<(f64, f64)> }
struct fforest_core::data_contract::RightsBundle struct { pub parcel: fforest_core::ids::ParcelId, pub as_of: fforest_core::time::ForestTime, pub rights: alloc::vec::Vec<(fforest_core::data_contract::rights::RightKind, fforest_core::ids::FootprintRef, fforest_core::time::TimeInterval, core::option::Option<fforest_core::snapshot::DocRef>)> }
struct fforest_core::data_contract::RiskBudget struct { pub alpha: fforest_core::units::ratio::Ratio, pub max_loss: fforest_core::data_contract::objective::ObjectiveValue, pub cohort_ref_shares: core::option::Option<fforest_core::units::exact::ExactQty> }
struct fforest_core::data_contract::SourceObligation struct { pub terms_sha256: fforest_core::ids::Sha256, pub terms_version: alloc::string::String, pub tier: fforest_core::data_contract::LicenceTierKey, pub uses: alloc::collections::btree::set::BTreeSet<fforest_core::data_contract::AllowedUse>, pub isolation: core::option::Option<(fforest_core::data_contract::IsolationBoundary, usize)>, pub notice: core::option::Option<fforest_core::data_contract::NoticeEntry>, pub entitlement: core::option::Option<fforest_core::ids::Digest32>, pub lineage: alloc::vec::Vec<alloc::string::String> }
struct fforest_core::data_contract::SourceRow struct { pub key: alloc::string::String, pub publisher: alloc::string::String, pub canonical_url: alloc::string::String, pub terms_url: alloc::string::String, pub licence: fforest_core::data_contract::LicenceTier, pub confidentiality: fforest_core::authz::Label, pub products: alloc::vec::Vec<fforest_core::data_contract::resolver::ProductRecord>, pub mvc_tier: core::option::Option<fforest_core::data_contract::lane::MvcTier>, pub dialect_id: core::option::Option<alloc::string::String>, pub proxy_for: alloc::vec::Vec<alloc::string::String>, pub gotchas: alloc::vec::Vec<alloc::string::String> }
struct fforest_core::data_contract::SpeciesCode struct(pub u16);
struct fforest_core::data_contract::StateCode struct(pub [u8; 2]);
struct fforest_core::data_contract::StemMeasurementProtocol struct { pub dbh_protocol: fforest_core::data_contract::fia::DbhProtocol, pub uphill_leaning_rule: alloc::string::String, pub bark_basis: alloc::string::String, pub age_ref: alloc::string::String, pub measured: bool }
struct fforest_core::data_contract::TermsEntry struct { pub licence_url: alloc::string::String, pub terms_sha256: core::option::Option<fforest_core::ids::Sha256>, pub change_note_required: bool }
struct fforest_core::data_contract::TermsIndex struct { pub entries: alloc::collections::btree::map::BTreeMap<alloc::string::String, fforest_core::data_contract::notice_bundle::TermsEntry> }
struct fforest_core::data_contract::TerrainThresholds struct { pub region: alloc::string::String, pub edition: alloc::string::String, pub max_slope_permille: [u16; 3] }
struct fforest_core::data_contract::TombstoneLine struct { pub seq: u64, pub prev: core::option::Option<fforest_core::ids::Digest32>, pub target: fforest_core::data_contract::exchange::TombstoneTarget, pub cause: fforest_core::data_contract::exchange::TombstoneCause, pub evidence_sha256: fforest_core::ids::Sha256, pub at: alloc::string::String }
struct fforest_core::data_contract::TreeMapStandPrior struct { pub stand: fforest_core::ids::StandId, pub vintage: fforest_core::time::temporal::VintageRef, pub mix: alloc::vec::Vec<(u32, u32)>, pub lists: alloc::vec::Vec<(u32, alloc::vec::Vec<(fforest_core::data_contract::fia::SpeciesCode, u8, f32)>)> }
struct fforest_core::data_contract::Untrusted struct<T>(pub T);
struct fforest_core::data_contract::ValidationCorpusManifest struct { pub corpus_id: alloc::string::String, pub tier: fforest_core::data_contract::lane::MvcTier, pub synthetic: bool, pub sources: alloc::vec::Vec<fforest_core::data_contract::lane::DataSourceRecord>, pub licences: fforest_core::data_contract::LicenceSet, pub notice_bundle_sha256: core::option::Option<fforest_core::ids::Sha256>, pub compiled_landbase_digests: alloc::vec::Vec<fforest_core::ids::Digest32>, pub analog_mill_universe: core::option::Option<fforest_core::ids::Digest32>, pub terrain_thresholds: core::option::Option<fforest_core::data_contract::TerrainThresholds>, pub pair_corpora: alloc::vec::Vec<fforest_core::ids::Digest32> }
struct fforest_core::data_contract::ValueBridge struct { .. }
struct fforest_core::data_contract::ValueBridgeInput struct { pub baseline: fforest_core::ids::Digest32, pub mechanism: fforest_core::data_contract::capture::CaptureMechanism, pub physical: fforest_core::ids::ClaimRef, pub total_surplus: fforest_core::money::amount::Money, pub owner_allocation: fforest_core::money::amount::Money, pub owner_cash: fforest_core::money::amount::Money, pub costs_and_risk: fforest_core::data_contract::capture::CaptureCosts, pub net_after_costs_and_risk: fforest_core::money::amount::Money, pub party_splits: alloc::vec::Vec<(fforest_core::data_contract::capture::CaptureParty, fforest_core::money::amount::Money)>, pub capture_evidence: fforest_core::units::evidence::EvidenceClass }
struct fforest_core::data_contract::exchange::AnalogFringe struct { pub kind: fforest_core::units::cards::ProductClass, pub haul_cell: fforest_core::ids::CellId, pub remainder: fforest_core::units::exact::ExactQty, pub facilities: u32, pub cap: fforest_core::units::exact::ExactQty }
struct fforest_core::data_contract::exchange::AnalogMillEvent struct { pub node: alloc::string::String, pub kind: fforest_core::data_contract::exchange::MillEventKind, pub at: fforest_core::time::ForestTime, pub document: fforest_core::time::CivilDate, pub available: fforest_core::time::ForestTime, pub revision: fforest_core::data_contract::exchange::MillEventRevision, pub supersedes: core::option::Option<fforest_core::ids::Digest32>, pub shifts: core::option::Option<u8>, pub end: core::option::Option<fforest_core::time::ForestTime>, pub evidence: fforest_core::ids::Digest32 }
struct fforest_core::data_contract::exchange::AnalogMillNode struct { pub id: alloc::string::String, pub kind: fforest_core::units::cards::ProductClass, pub haul_cell: fforest_core::ids::CellId, pub facility_group: alloc::string::String, pub receipts: fforest_core::units::exact::ExactQty, pub receipt_year: u16, pub receipt_class: fforest_core::units::evidence::EvidenceClass, pub capacity: core::option::Option<fforest_core::units::exact::ExactQty>, pub capacity_class: fforest_core::units::evidence::EvidenceClass, pub opened_at: core::option::Option<fforest_core::time::ForestTime>, pub residue_outlets: alloc::vec::Vec<alloc::string::String> }
struct fforest_core::data_contract::exchange::AnalogMillUniverse struct { pub version: u16, pub id: alloc::string::String, pub wedge: alloc::string::String, pub as_of: fforest_core::time::ForestTime, pub nodes: alloc::vec::Vec<fforest_core::data_contract::exchange::AnalogMillNode>, pub fringe: alloc::vec::Vec<fforest_core::data_contract::exchange::AnalogFringe>, pub out_of_radius: alloc::vec::Vec<(fforest_core::units::cards::ProductClass, fforest_core::units::exact::ExactQty)>, pub events: alloc::vec::Vec<fforest_core::data_contract::exchange::AnalogMillEvent>, pub sources: fforest_core::data_contract::LicenceSet, pub label: fforest_core::authz::Label }
struct fforest_core::data_contract::exchange::PresaleManifest struct { pub source_id: alloc::string::String, pub package: alloc::string::String, pub sale_date: alloc::string::String, pub snapshot: fforest_core::ids::SnapshotId, pub text_sha256: core::option::Option<fforest_core::ids::Sha256>, pub patterns_sha256: fforest_core::ids::Sha256, pub breakdowns: alloc::vec::Vec<alloc::string::String>, pub qualifying: bool, pub review: bool, pub reason: core::option::Option<alloc::string::String> }
struct fforest_core::data_contract::exchange::PromoteReceipt struct { pub format_id: alloc::string::String, pub digest: fforest_core::ids::Digest32, pub staged_path: alloc::string::String, pub promoted_path: alloc::string::String, pub checks: alloc::vec::Vec<alloc::string::String> }
struct fforest_core::data_contract::exchange::TombstoneLine struct { pub seq: u64, pub prev: core::option::Option<fforest_core::ids::Digest32>, pub target: fforest_core::data_contract::exchange::TombstoneTarget, pub cause: fforest_core::data_contract::exchange::TombstoneCause, pub evidence_sha256: fforest_core::ids::Sha256, pub at: alloc::string::String }
struct fforest_core::data_contract::fia_baseline::Baseline struct { .. }
struct fforest_core::data_contract::fia_baseline::PreviousCondition struct { pub row: fforest_core::data_contract::fia::FiaPairCond, pub sampled: alloc::collections::btree::map::BTreeMap<fforest_core::data_contract::fia_baseline::PlotBasis, fforest_core::units::ratio::Ratio> }
struct fforest_core::data_contract::fia_baseline::PreviousVisit struct { pub year: u16, pub eco: fforest_core::units::known::Known<fforest_core::data_contract::EcoUnitCode>, pub conditions: alloc::vec::Vec<fforest_core::data_contract::fia_baseline::PreviousCondition>, pub previous_by_current: alloc::collections::btree::map::BTreeMap<u8, core::option::Option<u8>>, pub initial_basis: alloc::vec::Vec<core::option::Option<fforest_core::data_contract::fia_baseline::PlotBasis>> }
struct fforest_core::data_contract::fia_baseline::Publication struct { pub state: fforest_core::data_contract::fia::StateCode, pub kind: fforest_core::data_contract::fia::EvalType, pub id: u32, pub published: fforest_core::time::ForestTime }
struct fforest_core::data_contract::fia_due::FiaRotationPin struct { pub statecd: u8, pub target_y: u16, pub prev: (u16, u8, u8), pub target: (u8, u8), pub field_day_lo: fforest_core::time::ForestTime, pub frame: fforest_core::ids::SnapshotId, pub evidence: alloc::vec::Vec<fforest_core::snapshot::DocRef> }
struct fforest_core::data_contract::fia_due::FiaSlot struct { pub slot: fforest_core::ids::Digest32, pub statecd: u8, pub prev_invyr: u16, pub prev_cycle: u8, pub prev_subcycle: u8 }
struct fforest_core::data_contract::fia_due::FiaSlotOutcome struct { pub slot: fforest_core::ids::Digest32, pub status: core::option::Option<u8>, pub measured: core::option::Option<fforest_core::time::ForestTime>, pub ambiguous: bool, pub duplicate: bool }
struct fforest_core::data_contract::licence_check::ExportBundle struct { pub policy: fforest_core::data_contract::lane::ProductPolicy, pub as_of: fforest_core::time::ForestTime, pub members: alloc::vec::Vec<fforest_core::data_contract::licence_check::ExportMember>, pub raw_source_digests: alloc::collections::btree::map::BTreeMap<alloc::string::String, fforest_core::ids::Sha256> }
struct fforest_core::data_contract::licence_check::ExportMember struct { pub name: alloc::string::String, pub kind: fforest_core::data_contract::licence_check::ExportKind, pub source_ids: alloc::vec::Vec<alloc::string::String>, pub bytes: alloc::vec::Vec<u8> }
struct fforest_core::data_contract::licence_check::ExportReceipt struct { pub corpus_id: alloc::string::String, pub as_of: fforest_core::time::ForestTime, pub notice_digest: core::option::Option<fforest_core::ids::Sha256>, pub member_digests: alloc::vec::Vec<(alloc::string::String, fforest_core::ids::Sha256)> }
struct fforest_core::data_contract::notice_bundle::TermsEntry struct { pub licence_url: alloc::string::String, pub terms_sha256: core::option::Option<fforest_core::ids::Sha256>, pub change_note_required: bool }
struct fforest_core::data_contract::notice_bundle::TermsIndex struct { pub entries: alloc::collections::btree::map::BTreeMap<alloc::string::String, fforest_core::data_contract::notice_bundle::TermsEntry> }
struct fforest_core::data_contract::obs_guard::LandbaseProvenance struct { pub landbase_id: alloc::string::String, pub synthetic: bool, pub transferred: bool }
struct fforest_core::data_contract::obs_guard::ObservationClaim struct<'a> { pub measurand: &'a fforest_core::units::measurand::MeasurandId, pub single_pixel_stand_truth: bool, pub evalid: core::option::Option<&'a fforest_core::ids::EvalId>, pub multiple_evalids: bool }
struct fforest_core::data_contract::provenance::AdmittedInput struct { pub synthetic: bool, pub mvc_tier: core::option::Option<fforest_core::data_contract::lane::MvcTier>, pub licences: fforest_core::data_contract::LicenceSet, pub confidentiality: fforest_core::authz::Label, pub notice_bundle: core::option::Option<fforest_core::data_contract::lane::NoticeBundle>, pub notice_digest: core::option::Option<fforest_core::ids::Sha256>, pub coverage_gaps: alloc::vec::Vec<fforest_core::data_contract::provenance::GapMaskRef> }
struct fforest_core::data_contract::provenance::CallerClearance struct { pub max_tier: fforest_core::authz::LabelTier, pub tenants: alloc::collections::btree::set::BTreeSet<fforest_core::ids::TenantId>, pub funds: alloc::collections::btree::set::BTreeSet<fforest_core::ids::FundId>, pub walls: alloc::collections::btree::set::BTreeSet<fforest_core::ids::WallId>, pub ndas: alloc::collections::btree::set::BTreeSet<fforest_core::ids::NdaId> }
struct fforest_core::data_contract::provenance::GapMaskRef struct { pub digest: fforest_core::ids::Digest32, pub label: fforest_core::authz::Label }
struct fforest_core::data_contract::resolver::NativeSupport struct { pub cell_m: f64, pub positional_rmse_m: core::option::Option<f64> }
struct fforest_core::data_contract::resolver::OutcomeProductRecord struct { pub product_id: alloc::string::String, pub source_key: alloc::string::String, pub method: fforest_core::data_contract::resolver::EvidenceMethod, pub measurand: fforest_core::units::measurand::MeasurandId, pub evalid: core::option::Option<fforest_core::ids::EvalId> }
struct fforest_core::data_contract::resolver::ProductRecord struct { pub product_id: alloc::string::String, pub fields: alloc::vec::Vec<alloc::string::String>, pub method: fforest_core::data_contract::resolver::EvidenceMethod, pub error_model: core::option::Option<fforest_core::ids::Digest32>, pub lineage: alloc::collections::btree::set::BTreeSet<alloc::string::String>, pub native: core::option::Option<fforest_core::data_contract::resolver::NativeSupport> }
struct fforest_core::data_contract::resolver::ResolverSourceSpec struct { pub source_key: alloc::string::String, pub stream_id: alloc::string::String, pub region_domain: alloc::string::String, pub cluster_unit: alloc::string::String, pub unit_basis: alloc::string::String, pub outcome_vintage_rule: fforest_core::data_contract::resolver::OutcomeVintageRule, pub expected_lag_days: (u32, u32), pub cadence: fforest_core::data_contract::resolver::Cadence, pub prior_rho: core::option::Option<(f64, f64)> }
struct fforest_core::evidence_outcome::BandEvidence struct { pub interval: fforest_core::units::Interval<fforest_core::units::ratio::Ratio>, pub band: fforest_core::units::Interval<fforest_core::units::ratio::Ratio>, pub controls_usable: bool, pub mechanism_valid: bool, pub data_available: bool }
struct fforest_core::evidence_outcome::KillAssessment struct { pub kill: fforest_core::ids::KillId, pub outcome: fforest_core::evidence_outcome::EvidenceOutcome, pub support: fforest_core::ids::Digest32, pub material_band: core::option::Option<fforest_core::ids::Digest32>, pub additional_evidence_cost: core::option::Option<fforest_core::money::amount::Money>, pub research_option_value: core::option::Option<fforest_core::money::amount::Money>, pub disposition: fforest_core::ids::Digest32, pub reentry: core::option::Option<fforest_core::ids::Digest32> }
struct fforest_core::evidence_outcome::ParseEvidenceOutcomeError struct(pub alloc::string::String);
struct fforest_core::ids::AccessEventId struct(pub fforest_core::ids::Digest32);
struct fforest_core::ids::AccountId struct(pub alloc::string::String);
struct fforest_core::ids::ActionClassId struct(pub alloc::string::String);
struct fforest_core::ids::AgentId struct(pub alloc::string::String);
struct fforest_core::ids::AnalysisRegionId struct(pub alloc::string::String);
struct fforest_core::ids::Anchor struct(_);
struct fforest_core::ids::AnchorPoint struct { .. }
struct fforest_core::ids::AnchorRef struct(_);
struct fforest_core::ids::AoaId struct(pub fforest_core::ids::Digest32);
struct fforest_core::ids::AssetRef struct(pub alloc::string::String);
struct fforest_core::ids::BaselineId struct(pub alloc::string::String);
struct fforest_core::ids::BasketId struct(pub alloc::string::String);
struct fforest_core::ids::BeadId struct(pub alloc::string::String);
struct fforest_core::ids::BenchmarkCaseId struct(pub fforest_core::ids::Digest32);
struct fforest_core::ids::BlockId struct(pub alloc::string::String);
struct fforest_core::ids::BoundRef struct(pub fforest_core::ids::Digest32);
struct fforest_core::ids::BoundaryId struct(pub alloc::string::String);
struct fforest_core::ids::BranchRef struct(pub fforest_core::ids::Digest32);
struct fforest_core::ids::BranchSpec struct { pub world: fforest_core::ids::WorldId, pub at: fforest_core::time::ForestTime, pub intervention: fforest_core::ids::InterventionId, pub draw: fforest_core::ids::DrawKey }
struct fforest_core::ids::BuildDigest struct(pub fforest_core::ids::Digest32);
struct fforest_core::ids::BuildId struct(pub fforest_core::ids::Digest32);
struct fforest_core::ids::BundleId struct(pub fforest_core::ids::Digest32);
struct fforest_core::ids::CalibRecordId struct(pub fforest_core::ids::Digest32);
struct fforest_core::ids::CampaignId struct(pub fforest_core::ids::Digest32);
struct fforest_core::ids::CanonicalTermsDigest struct(pub fforest_core::ids::Digest32);
struct fforest_core::ids::CapacityPathId struct(pub fforest_core::ids::Digest32);
struct fforest_core::ids::CardId struct(pub alloc::string::String);
struct fforest_core::ids::CardRef struct(pub fforest_core::ids::Digest32);
struct fforest_core::ids::CaseId struct(pub fforest_core::ids::Digest32);
struct fforest_core::ids::CashPathRef struct(pub fforest_core::ids::Digest32);
struct fforest_core::ids::CellId struct { pub tile: fforest_core::ids::TileId, pub row: u16, pub col: u16 }
struct fforest_core::ids::CertRef struct(pub fforest_core::ids::Digest32);
struct fforest_core::ids::CharterId struct(pub fforest_core::ids::Digest32);
struct fforest_core::ids::ClaimId struct(pub fforest_core::ids::Digest32);
struct fforest_core::ids::ClaimRef struct { pub id: fforest_core::ids::ClaimId, pub assessment: core::option::Option<fforest_core::ids::Digest32> }
struct fforest_core::ids::ClassCommitment struct { .. }
struct fforest_core::ids::ClimateDrawRef struct(pub fforest_core::ids::Digest32);
struct fforest_core::ids::ClusterId struct(pub alloc::string::String);
struct fforest_core::ids::CodeClassId struct(pub alloc::string::String);
struct fforest_core::ids::CodeId struct(pub alloc::string::String);
struct fforest_core::ids::ColumnRef struct(pub alloc::string::String);
struct fforest_core::ids::ConditionId struct(pub alloc::string::String);
struct fforest_core::ids::ContinuationDigest struct(pub fforest_core::ids::Digest32);
struct fforest_core::ids::ContractId struct(pub alloc::string::String);
struct fforest_core::ids::ContractorId struct(pub alloc::string::String);
struct fforest_core::ids::ControllerDigest struct(pub fforest_core::ids::Digest32);
struct fforest_core::ids::CorpusId struct(pub fforest_core::ids::Digest32);
struct fforest_core::ids::CorridorRef struct(pub fforest_core::ids::Digest32);
struct fforest_core::ids::CoverClassId struct(pub alloc::string::String);
struct fforest_core::ids::CoverageRef struct(pub fforest_core::ids::Digest32);
struct fforest_core::ids::CurveRef struct(pub fforest_core::ids::Digest32);
struct fforest_core::ids::DecisionCardRef struct(pub fforest_core::ids::Digest32);
struct fforest_core::ids::Digest32 struct(pub [u8; 32]);
struct fforest_core::ids::DisturbancePathId struct(pub fforest_core::ids::Digest32);
struct fforest_core::ids::DrawId struct(pub fforest_core::ids::Digest32);
struct fforest_core::ids::DrawKey struct(pub fforest_core::ids::Digest32);
struct fforest_core::ids::EdgeId struct(pub alloc::string::String);
struct fforest_core::ids::EffectDigest struct(pub fforest_core::ids::Digest32);
struct fforest_core::ids::EnergyRef struct(pub alloc::string::String);
struct fforest_core::ids::EntityGraphRef struct(pub fforest_core::ids::Digest32);
struct fforest_core::ids::EntityId struct(pub alloc::string::String);
struct fforest_core::ids::EstimatorId struct(pub alloc::string::String);
struct fforest_core::ids::EvalId struct(pub alloc::string::String);
struct fforest_core::ids::EvaluatorId struct(pub fforest_core::ids::Digest32);
struct fforest_core::ids::EventId struct(pub fforest_core::ids::Digest32);
struct fforest_core::ids::EventRef struct(pub fforest_core::ids::Digest32);
struct fforest_core::ids::EvidenceCutId struct(pub fforest_core::ids::Digest32);
struct fforest_core::ids::EvidenceRef struct { pub digest: fforest_core::ids::Digest32 }
struct fforest_core::ids::ExposureRef struct(pub fforest_core::ids::Digest32);
struct fforest_core::ids::ExternalOpeningId struct(pub alloc::string::String);
struct fforest_core::ids::FamilyDigest struct(pub fforest_core::ids::Digest32);
struct fforest_core::ids::FilerId struct(pub alloc::string::String);
struct fforest_core::ids::Fips struct(_);
struct fforest_core::ids::FootprintRef struct { pub landbase: fforest_core::ids::LandbaseId, pub atoms: fforest_core::ids::Digest32, pub granularity: fforest_core::ids::FootprintGranularity }
struct fforest_core::ids::ForecastId struct(pub fforest_core::ids::Digest32);
struct fforest_core::ids::ForecastRef struct(pub fforest_core::ids::Digest32);
struct fforest_core::ids::FormatId struct(pub alloc::string::String);
struct fforest_core::ids::FundId struct(pub alloc::string::String);
struct fforest_core::ids::GateId struct(pub alloc::string::String);
struct fforest_core::ids::GateRecordRef struct(pub fforest_core::ids::Digest32);
struct fforest_core::ids::GateRef struct(pub alloc::string::String);
struct fforest_core::ids::GradeId struct(pub alloc::string::String);
struct fforest_core::ids::GridId struct(pub alloc::string::String);
struct fforest_core::ids::GrowthFamilyId struct(pub fforest_core::ids::Digest32);
struct fforest_core::ids::HostId struct(pub alloc::string::String);
struct fforest_core::ids::HumanActId struct(pub fforest_core::ids::Digest32);
struct fforest_core::ids::HumanId struct(pub alloc::string::String);
struct fforest_core::ids::IdRegistryError struct { pub message: alloc::string::String }
struct fforest_core::ids::IdRow struct { pub type_name: alloc::string::String, pub storage: fforest_core::ids::IdStorage, pub grammar: fforest_core::ids::IdGrammar, pub prefix: core::option::Option<alloc::string::String>, pub explain: core::option::Option<fforest_core::ids::VerbId> }
struct fforest_core::ids::InputManifestDigest struct(pub fforest_core::ids::Digest32);
struct fforest_core::ids::InstitutionId struct(pub alloc::string::String);
struct fforest_core::ids::InterpreterDigest struct(pub fforest_core::ids::Digest32);
struct fforest_core::ids::InterventionId struct(pub fforest_core::ids::Digest32);
struct fforest_core::ids::JobId struct(pub alloc::string::String);
struct fforest_core::ids::JustificationId struct(pub fforest_core::ids::Digest32);
struct fforest_core::ids::KernelId struct(pub alloc::string::String);
struct fforest_core::ids::KernelRef struct(pub alloc::string::String);
struct fforest_core::ids::KeyId struct(pub fforest_core::ids::Digest32);
struct fforest_core::ids::KillId struct(pub alloc::string::String);
struct fforest_core::ids::KillSwitchRef struct(pub alloc::string::String);
struct fforest_core::ids::LandbaseId struct(pub fforest_core::ids::Digest32);
struct fforest_core::ids::LaneId struct(pub alloc::string::String);
struct fforest_core::ids::LedgerCell struct(_);
struct fforest_core::ids::LoadId struct(pub alloc::string::String);
struct fforest_core::ids::LossRef struct(pub fforest_core::ids::Digest32);
struct fforest_core::ids::LotId struct(pub fforest_core::ids::Digest32);
struct fforest_core::ids::MandateId struct(pub fforest_core::ids::Digest32);
struct fforest_core::ids::MarketEventRef struct(pub fforest_core::ids::Digest32);
struct fforest_core::ids::MarketNodeId struct(pub alloc::string::String);
struct fforest_core::ids::MeasurementId struct(pub alloc::string::String);
struct fforest_core::ids::MemberId struct(pub alloc::string::String);
struct fforest_core::ids::MethodEditionId struct(pub alloc::string::String);
struct fforest_core::ids::MetricRef struct(pub alloc::string::String);
struct fforest_core::ids::MetricsRef struct(pub fforest_core::ids::Digest32);
struct fforest_core::ids::MixRuleId struct(pub alloc::string::String);
struct fforest_core::ids::ModelId struct(pub alloc::string::String);
struct fforest_core::ids::ModellingDecisionRef struct(pub fforest_core::ids::Digest32);
struct fforest_core::ids::MonitorRef struct(pub fforest_core::ids::Digest32);
struct fforest_core::ids::NationId struct(pub alloc::string::String);
struct fforest_core::ids::NdaId struct(pub fforest_core::ids::Digest32);
struct fforest_core::ids::NodeId struct(pub alloc::string::String);
struct fforest_core::ids::NodeRef struct(pub alloc::string::String);
struct fforest_core::ids::ObligationId struct(pub fforest_core::ids::Digest32);
struct fforest_core::ids::ObligationRef struct(pub fforest_core::ids::Digest32);
struct fforest_core::ids::ObsModelRef struct(pub fforest_core::ids::Digest32);
struct fforest_core::ids::OccurrenceId struct(pub fforest_core::ids::Digest32);
struct fforest_core::ids::OutletRef struct(pub alloc::string::String);
struct fforest_core::ids::OwnershipId struct(pub alloc::string::String);
struct fforest_core::ids::ParamVecRef struct(pub fforest_core::ids::Digest32);
struct fforest_core::ids::ParcelId struct(pub alloc::string::String);
struct fforest_core::ids::ParsedId struct { pub prefix: alloc::string::String, pub type_name: alloc::string::String, pub storage: fforest_core::ids::IdStorage, pub body: alloc::string::String }
struct fforest_core::ids::PartyId struct(pub alloc::string::String);
struct fforest_core::ids::PermitId struct(pub alloc::string::String);
struct fforest_core::ids::PersonId struct(pub alloc::string::String);
struct fforest_core::ids::PlanDigest struct(pub fforest_core::ids::Digest32);
struct fforest_core::ids::PlanLineId struct(pub alloc::string::String);
struct fforest_core::ids::PlotId struct(pub alloc::string::String);
struct fforest_core::ids::PolicyDigest struct(pub fforest_core::ids::Digest32);
struct fforest_core::ids::PolicyRef struct(pub fforest_core::ids::Digest32);
struct fforest_core::ids::PortfolioId struct(pub alloc::string::String);
struct fforest_core::ids::PrincipalId struct(pub fforest_core::ids::Digest32);
struct fforest_core::ids::PriorSetRef struct(pub fforest_core::ids::Digest32);
struct fforest_core::ids::ProductEnvelopeRef struct(pub fforest_core::ids::Digest32);
struct fforest_core::ids::ProjectId struct(pub alloc::string::String);
struct fforest_core::ids::ProjectionPolicyId struct(pub fforest_core::ids::Digest32);
struct fforest_core::ids::ProvenanceRef struct(pub fforest_core::ids::Digest32);
struct fforest_core::ids::QtpId struct(pub alloc::string::String);
struct fforest_core::ids::QuantityId struct(pub alloc::string::String);
struct fforest_core::ids::QuestionId struct(pub fforest_core::ids::Digest32);
struct fforest_core::ids::QuoteBookId struct(pub fforest_core::ids::Digest32);
struct fforest_core::ids::RampRef struct(pub fforest_core::ids::Digest32);
struct fforest_core::ids::RatePathId struct(pub fforest_core::ids::Digest32);
struct fforest_core::ids::RealizationIdx struct(pub u32);
struct fforest_core::ids::RealizationSetId struct(pub fforest_core::ids::Digest32);
struct fforest_core::ids::RealizationSpaceId struct(pub fforest_core::ids::Digest32);
struct fforest_core::ids::ReceiptRef struct(pub fforest_core::ids::Digest32);
struct fforest_core::ids::RecipientRef struct(pub alloc::string::String);
struct fforest_core::ids::RecourseRef struct(pub fforest_core::ids::Digest32);
struct fforest_core::ids::RefClassId struct(pub alloc::string::String);
struct fforest_core::ids::RefClassRef struct(pub alloc::string::String);
struct fforest_core::ids::RefusalRef struct(pub fforest_core::ids::Digest32);
struct fforest_core::ids::RegimeColumnRef struct(pub fforest_core::ids::Digest32);
struct fforest_core::ids::RegimeContrastRef struct(pub fforest_core::ids::Digest32);
struct fforest_core::ids::RegimeId struct(pub fforest_core::ids::Digest32);
struct fforest_core::ids::RegimePathId struct(pub fforest_core::ids::Digest32);
struct fforest_core::ids::RegionId struct(pub alloc::string::String);
struct fforest_core::ids::RegionRef struct(pub alloc::string::String);
struct fforest_core::ids::RegistryRef struct(pub alloc::string::String);
struct fforest_core::ids::ReleaseId struct(pub alloc::string::String);
struct fforest_core::ids::RequirementId struct(pub fforest_core::ids::Digest32);
struct fforest_core::ids::RequirementRef struct(pub fforest_core::ids::Digest32);
struct fforest_core::ids::ReservationId struct(pub alloc::string::String);
struct fforest_core::ids::ResolverId struct(pub alloc::string::String);
struct fforest_core::ids::RightsBundleRef struct(pub fforest_core::ids::Digest32);
struct fforest_core::ids::RoleId struct(pub alloc::string::String);
struct fforest_core::ids::RoundingSiteId struct(pub alloc::string::String);
struct fforest_core::ids::RowRef struct(pub fforest_core::ids::Digest32);
struct fforest_core::ids::RuleId struct(pub alloc::string::String);
struct fforest_core::ids::SaleId struct(pub alloc::string::String);
struct fforest_core::ids::ScaleTicketRef struct(pub alloc::string::String);
struct fforest_core::ids::ScenarioDrawId struct(pub fforest_core::ids::Digest32);
struct fforest_core::ids::ScenarioFamilyRef struct(pub fforest_core::ids::Digest32);
struct fforest_core::ids::ScenarioIndexRef struct(pub fforest_core::ids::Digest32);
struct fforest_core::ids::ScenarioPathRef struct(pub fforest_core::ids::Digest32);
struct fforest_core::ids::ScheduleId struct(pub alloc::string::String);
struct fforest_core::ids::SchemaId struct(pub alloc::string::String);
struct fforest_core::ids::SectionId struct(pub alloc::string::String);
struct fforest_core::ids::SectionRef struct(pub alloc::string::String);
struct fforest_core::ids::SeedPlanId struct(pub fforest_core::ids::Digest32);
struct fforest_core::ids::SemVer struct { pub major: u16, pub minor: u16, pub patch: u16 }
struct fforest_core::ids::SemanticsDigest struct(pub fforest_core::ids::Digest32);
struct fforest_core::ids::SeriesId struct(pub alloc::string::String);
struct fforest_core::ids::ServiceId struct(pub alloc::string::String);
struct fforest_core::ids::SessionId struct(pub alloc::string::String);
struct fforest_core::ids::Sha256 struct(pub [u8; 32]);
struct fforest_core::ids::SignatureActId struct(pub alloc::string::String);
struct fforest_core::ids::SlateDigest struct(pub fforest_core::ids::Digest32);
struct fforest_core::ids::SmzId struct(pub alloc::string::String);
struct fforest_core::ids::Snapshot struct { .. }
struct fforest_core::ids::SnapshotDigest struct(pub fforest_core::ids::Digest32);
struct fforest_core::ids::SnapshotId struct(pub fforest_core::ids::Digest32);
struct fforest_core::ids::SoilComponentId struct(pub alloc::string::String);
struct fforest_core::ids::SourceId struct(pub alloc::string::String);
struct fforest_core::ids::SourceRef struct(pub fforest_core::ids::Digest32);
struct fforest_core::ids::SpecHash struct(pub fforest_core::ids::Digest32);
struct fforest_core::ids::SpecId struct(pub fforest_core::ids::Digest32);
struct fforest_core::ids::SpeciesId struct(pub alloc::string::String);
struct fforest_core::ids::StageId struct(pub alloc::string::String);
struct fforest_core::ids::StandId struct(pub alloc::string::String);
struct fforest_core::ids::StandSliceRef struct(pub fforest_core::ids::Digest32);
struct fforest_core::ids::StateId struct(pub alloc::string::String);
struct fforest_core::ids::StreamId struct(pub alloc::string::String);
struct fforest_core::ids::StudyId struct(pub fforest_core::ids::Digest32);
struct fforest_core::ids::SubjectRef struct(pub fforest_core::ids::Digest32);
struct fforest_core::ids::SupportRef struct(pub fforest_core::ids::Digest32);
struct fforest_core::ids::SurfaceRef struct(pub fforest_core::ids::Digest32);
struct fforest_core::ids::SurveyId struct(pub alloc::string::String);
struct fforest_core::ids::TallyRef struct(pub fforest_core::ids::Digest32);
struct fforest_core::ids::TaskContractDigest struct(pub fforest_core::ids::Digest32);
struct fforest_core::ids::TaxRuleId struct(pub alloc::string::String);
struct fforest_core::ids::TenantId struct(pub alloc::string::String);
struct fforest_core::ids::TerrainClassId struct(pub alloc::string::String);
struct fforest_core::ids::TileId struct { pub y: i32, pub x: i32 }
struct fforest_core::ids::TornadoRef struct(pub fforest_core::ids::Digest32);
struct fforest_core::ids::TractId struct(pub alloc::string::String);
struct fforest_core::ids::TrancheId struct(pub alloc::string::String);
struct fforest_core::ids::TransferId struct(pub alloc::string::String);
struct fforest_core::ids::TruthCommitment struct { .. }
struct fforest_core::ids::TypedId struct(pub alloc::string::String);
struct fforest_core::ids::UnitColumnRef struct(pub fforest_core::ids::Digest32);
struct fforest_core::ids::UnitId struct(pub u32);
struct fforest_core::ids::UntrustedRef struct(pub fforest_core::ids::Digest32);
struct fforest_core::ids::Url struct(_);
struct fforest_core::ids::UuTermRef struct(pub fforest_core::ids::Digest32);
struct fforest_core::ids::ValueChangeRef struct(pub fforest_core::ids::Digest32);
struct fforest_core::ids::VerbId struct(pub alloc::string::String);
struct fforest_core::ids::VintageSplitId struct(pub fforest_core::ids::Digest32);
struct fforest_core::ids::WallId struct(pub alloc::string::String);
struct fforest_core::ids::WcModelRef struct(pub fforest_core::ids::Digest32);
struct fforest_core::ids::WeightsDigest struct(pub fforest_core::ids::Digest32);
struct fforest_core::ids::WitnessDigest struct(pub fforest_core::ids::Digest32);
struct fforest_core::ids::WorldId struct(pub fforest_core::ids::Digest32);
struct fforest_core::kernelctl::KernelCtl struct<'a> { pub seed: fforest_core::rand::PhiloxKey, pub now: fforest_core::time::ForestTime, pub budget: fforest_core::kernelctl::WorkBudget, pub determinism: fforest_core::kernelctl::DeterminismClass, pub cancel: &'a dyn fforest_core::kernelctl::CancelProbe }
struct fforest_core::kernelctl::NeverCancel struct;
struct fforest_core::kernelctl::WorkBudget struct { pub stand_years: u64, pub solver_iters: u64 }
struct fforest_core::kernelctl::WorkMeter struct<'a> { .. }
struct fforest_core::lift::hash::Blake3 struct { .. }
struct fforest_core::lift::hash::ContentHash struct(pub [u8; 32]);
struct fforest_core::lift::hash::DomainHasher struct { .. }
struct fforest_core::lift::qmc::Sobol struct { .. }
struct fforest_core::math::RationalBounds struct { pub lower: fforest_core::money::wide::WideFrac, pub upper: fforest_core::money::wide::WideFrac }
struct fforest_core::money::DatedCash struct { pub amount: fforest_core::money::amount::Money, pub settlement_at: fforest_core::time::ForestTime }
struct fforest_core::money::DiscountOutcome struct { pub amount: fforest_core::money::amount::Money, pub record: fforest_core::money::discount::DiscountRecord }
struct fforest_core::money::DiscountRecord struct { pub inputs: fforest_core::ids::Digest32, pub compounding: fforest_core::money::discount::Compounding, pub method: fforest_core::ids::MethodEditionId, pub work_limit: u64, pub work_used: u64, pub bounds: fforest_core::money::discount::DiscountBounds, pub rounding: fforest_core::money::Rounding, pub mantissa: i128 }
struct fforest_core::money::DiscoveryEstimate struct(_);
struct fforest_core::money::FaUnitRef struct { pub code: alloc::string::String, pub version: u16 }
struct fforest_core::money::FaUnitScales struct { .. }
struct fforest_core::money::FxClaim struct { pub pair: (fforest_core::money::amount::FaUnitRef, fforest_core::money::amount::FaUnitRef), pub rate: fforest_core::units::exact::ExactQty, pub rate_type: fforest_core::money::fx::FxRateTypeId, pub date: fforest_core::time::ForestTime, pub source: fforest_core::snapshot::DocRef }
struct fforest_core::money::FxRateTypeId struct(pub alloc::string::String);
struct fforest_core::money::Money struct { pub unit: fforest_core::money::amount::FaUnitRef, pub basis: fforest_core::money::basis::MoneyBasisId, pub mantissa: i128 }
struct fforest_core::money::MoneyBasis struct { pub level: fforest_core::money::basis::PriceLevel, pub tax: fforest_core::money::basis::TaxBasis, pub financing: fforest_core::money::basis::Financing }
struct fforest_core::money::MoneyBasisBook struct { .. }
struct fforest_core::money::MoneyBasisId struct(pub fforest_core::ids::Digest32);
struct fforest_core::money::MoneyError struct { pub refusal: fforest_core::refusal::Refusal, pub detail: alloc::string::String }
struct fforest_core::money::MoneyRoundingRecord struct { pub rounding: fforest_core::money::Rounding, pub input: alloc::vec::Vec<u8>, pub output: fforest_core::money::amount::Money }
struct fforest_core::money::RateClaim struct { pub value: fforest_core::units::ratio::Ratio, pub basis: fforest_core::money::basis::MoneyBasisId, pub valuation_at: fforest_core::time::ForestTime, pub compounding: fforest_core::money::discount::Compounding, pub day_count: fforest_core::time::day_count::DayCount, pub source: fforest_core::money::discount::RateSource }
struct fforest_core::money::Rounding struct { pub rule: fforest_core::money::RoundingRule, pub scale: u8, pub site: fforest_core::ids::RoundingSiteId }
struct fforest_core::money::RoundingRecord struct { pub site: fforest_core::ids::RoundingSiteId, pub rule: fforest_core::money::RoundingRule, pub scale: u8, pub input: fforest_core::money::RoundingInput, pub output: fforest_core::units::exact::ExactQty }
struct fforest_core::money::discount::DiscountError struct { pub error: fforest_core::money::MoneyError, pub last_bounds: core::option::Option<fforest_core::money::discount::DiscountBounds>, pub work_limit: u64, pub work_used: u64 }
struct fforest_core::money::discount::DiscountLeg struct { pub mantissa: i128, pub at: fforest_core::time::YearFraction }
struct fforest_core::money::discount::DiscountOutcome struct { pub amount: fforest_core::money::amount::Money, pub record: fforest_core::money::discount::DiscountRecord }
struct fforest_core::money::discount::DiscountRecord struct { pub inputs: fforest_core::ids::Digest32, pub compounding: fforest_core::money::discount::Compounding, pub method: fforest_core::ids::MethodEditionId, pub work_limit: u64, pub work_used: u64, pub bounds: fforest_core::money::discount::DiscountBounds, pub rounding: fforest_core::money::Rounding, pub mantissa: i128 }
struct fforest_core::money::discount::RateClaim struct { pub value: fforest_core::units::ratio::Ratio, pub basis: fforest_core::money::basis::MoneyBasisId, pub valuation_at: fforest_core::time::ForestTime, pub compounding: fforest_core::money::discount::Compounding, pub day_count: fforest_core::time::day_count::DayCount, pub source: fforest_core::money::discount::RateSource }
struct fforest_core::money::fa_laws::FaLawsCheck struct { pub laws_matched: usize, pub conversion_laws_half_even: usize, pub units_loaded: usize, pub digests_matched: usize }
struct fforest_core::money::fx::DiscoveryEstimate struct(_);
struct fforest_core::money::fx::FxClaim struct { pub pair: (fforest_core::money::amount::FaUnitRef, fforest_core::money::amount::FaUnitRef), pub rate: fforest_core::units::exact::ExactQty, pub rate_type: fforest_core::money::fx::FxRateTypeId, pub date: fforest_core::time::ForestTime, pub source: fforest_core::snapshot::DocRef }
struct fforest_core::money::fx::FxRateTypeId struct(pub alloc::string::String);
struct fforest_core::money::post::LegId struct(pub u32);
struct fforest_core::money::post::MandatedLine struct { pub id: fforest_core::money::post::LegId, pub amount: fforest_core::money::wide::WideFrac, pub rounding: core::option::Option<fforest_core::money::Rounding> }
struct fforest_core::money::post::MandatedPosting struct { pub total: fforest_core::money::amount::MoneyRoundingRecord, pub lines: alloc::collections::btree::map::BTreeMap<fforest_core::money::post::LegId, fforest_core::money::amount::MoneyRoundingRecord>, pub residual: fforest_core::money::amount::Money }
struct fforest_core::money::post::Posting struct { pub rounding: fforest_core::money::amount::MoneyRoundingRecord, pub legs: alloc::collections::btree::map::BTreeMap<fforest_core::money::post::LegId, fforest_core::money::amount::Money> }
struct fforest_core::money::wide::WideFrac struct { .. }
struct fforest_core::money::wide::WideInt struct { .. }
struct fforest_core::money::wide::WorkBudget struct { .. }
struct fforest_core::rand::DrawIdentity struct { pub space: fforest_core::ids::RealizationSpaceId, pub r: fforest_core::ids::RealizationIdx, pub family: alloc::string::String, pub member: alloc::string::String, pub entity: alloc::string::String, pub link: fforest_core::rand::DrawLink }
struct fforest_core::rand::PhiloxKey struct { pub seed: u64, pub kernel: u32, pub tile: u32 }
struct fforest_core::refusal::Arg struct(pub alloc::string::String);
struct fforest_core::refusal::ArgName struct(pub alloc::string::String);
struct fforest_core::refusal::CeilingId struct(pub alloc::string::String);
struct fforest_core::refusal::CommandRef struct { pub verb: fforest_core::ids::VerbId, pub argv: alloc::vec::Vec<fforest_core::refusal::Arg> }
struct fforest_core::refusal::ConservationContext struct { .. }
struct fforest_core::refusal::DocAnchor struct(pub alloc::string::String);
struct fforest_core::refusal::ExitCode struct(pub u8);
struct fforest_core::refusal::IdPrefix struct(pub alloc::string::String);
struct fforest_core::refusal::Locator struct(pub alloc::string::String);
struct fforest_core::refusal::Refusal struct { .. }
struct fforest_core::refusal::RefusalBuilder struct<'a> { .. }
struct fforest_core::refusal::RefusalCode struct(pub u16);
struct fforest_core::refusal::RefusalError struct { pub field: alloc::string::String, pub message: alloc::string::String }
struct fforest_core::refusal::RefusalRow struct { pub code: fforest_core::refusal::RefusalCode, pub name: alloc::string::String, pub exit: fforest_core::refusal::ExitCode, pub retryable: bool, pub retry_after_s: core::option::Option<u32>, pub owner: alloc::string::String, pub fix_cmd: core::option::Option<alloc::string::String>, pub docs: fforest_core::refusal::DocAnchor, pub what: alloc::string::String, pub fix_hint: alloc::string::String, pub alternatives: alloc::vec::Vec<alloc::string::String>, pub alt_exits: alloc::vec::Vec<fforest_core::refusal::ExitCode>, pub retired_by: alloc::vec::Vec<fforest_core::refusal::RefusalCode> }
struct fforest_core::refusal::StaleRef struct { pub id: fforest_core::ids::TypedId, pub expected: fforest_core::ids::Digest32, pub current: fforest_core::ids::Digest32 }
struct fforest_core::refusal::VerbSpec struct { pub name: fforest_core::ids::VerbId, pub milestone: fforest_core::refusal::commands::Milestone, pub kind: fforest_core::refusal::commands::VerbKind, pub args: alloc::vec::Vec<fforest_core::refusal::ArgName> }
struct fforest_core::refusal::VerbTable struct { .. }
struct fforest_core::registry::Document struct { pub root: fforest_core::registry::Table }
struct fforest_core::registry::SubsetViolation struct { pub code: u16, pub file: alloc::string::String, pub line: u32, pub construct: fforest_core::registry::Construct }
struct fforest_core::registry::Table struct { pub entries: alloc::vec::Vec<(alloc::string::String, fforest_core::registry::Value)> }
struct fforest_core::sha256::Sha256Hasher struct { .. }
struct fforest_core::snapshot::Snapshot struct { .. }
struct fforest_core::time::AsOf struct<'a, R> { pub records: alloc::vec::Vec<&'a R>, pub high_water: fforest_core::ids::Anchor }
struct fforest_core::time::CivilDate struct { .. }
struct fforest_core::time::DayOfYear struct { .. }
struct fforest_core::time::DayOffset struct(_);
struct fforest_core::time::Days struct(pub u32);
struct fforest_core::time::ForestTime struct(_);
struct fforest_core::time::GrowthCalendar struct { .. }
struct fforest_core::time::GrowthTicks struct { .. }
struct fforest_core::time::PeriodId struct { pub year: u16, pub kind: fforest_core::time::PeriodKind }
struct fforest_core::time::RecordRef struct { pub cell: fforest_core::ids::LedgerCell, pub seq: u64, pub at: fforest_core::time::evidence::RecordTime }
struct fforest_core::time::ReportingCalendar struct { .. }
struct fforest_core::time::ReportingPeriod struct { .. }
struct fforest_core::time::SeasonMask struct(pub u16);
struct fforest_core::time::SiteCalendar struct { pub zone: fforest_core::time::calendar::ZoneRulesRef, pub day_boundary: fforest_core::time::DayOffset }
struct fforest_core::time::TemporalStamp struct { pub valid: fforest_core::units::Interval<fforest_core::time::ForestTime>, pub collected: core::option::Option<fforest_core::time::ForestTime>, pub available: fforest_core::time::evidence::TimeBounds, pub recorded: fforest_core::time::temporal::RecordRef, pub vintage: core::option::Option<fforest_core::time::temporal::VintageRef> }
struct fforest_core::time::TimeBounds struct { pub lo: fforest_core::time::ForestTime, pub hi: fforest_core::time::ForestTime, pub evidence: fforest_core::time::evidence::TimeEvidence }
struct fforest_core::time::TimeEvidence struct { pub source: fforest_core::time::evidence::TimeSource, pub receipt: core::option::Option<fforest_core::ids::Digest32> }
struct fforest_core::time::TimeInterval struct { .. }
struct fforest_core::time::TzifZone struct { .. }
struct fforest_core::time::VintageRef struct { pub source: fforest_core::ids::SourceId, pub tag: alloc::string::String }
struct fforest_core::time::YearFraction struct { .. }
struct fforest_core::time::ZoneInstantInfo struct { pub utoff_secs: i32, pub is_dst: bool }
struct fforest_core::time::ZoneRules struct { .. }
struct fforest_core::time::ZoneRulesRef struct { pub tzdata_release: alloc::string::String, pub zone: alloc::string::String }
struct fforest_core::time::calendar::DayOfYear struct { .. }
struct fforest_core::time::calendar::GrowthCalendar struct { .. }
struct fforest_core::time::calendar::GrowthTicks struct { .. }
struct fforest_core::time::calendar::ReportingCalendar struct { .. }
struct fforest_core::time::calendar::ReportingPeriod struct { .. }
struct fforest_core::time::calendar::SiteCalendar struct { pub zone: fforest_core::time::calendar::ZoneRulesRef, pub day_boundary: fforest_core::time::DayOffset }
struct fforest_core::time::calendar::ZoneRules struct { .. }
struct fforest_core::time::calendar::ZoneRulesRef struct { pub tzdata_release: alloc::string::String, pub zone: alloc::string::String }
struct fforest_core::time::temporal::AsOf struct<'a, R> { pub records: alloc::vec::Vec<&'a R>, pub high_water: fforest_core::ids::Anchor }
struct fforest_core::time::temporal::RecordRef struct { pub cell: fforest_core::ids::LedgerCell, pub seq: u64, pub at: fforest_core::time::evidence::RecordTime }
struct fforest_core::time::temporal::TemporalStamp struct { pub valid: fforest_core::units::Interval<fforest_core::time::ForestTime>, pub collected: core::option::Option<fforest_core::time::ForestTime>, pub available: fforest_core::time::evidence::TimeBounds, pub recorded: fforest_core::time::temporal::RecordRef, pub vintage: core::option::Option<fforest_core::time::temporal::VintageRef> }
struct fforest_core::time::temporal::VintageRef struct { pub source: fforest_core::ids::SourceId, pub tag: alloc::string::String }
struct fforest_core::time::tzif::TzifZone struct { .. }
struct fforest_core::time::tzif::ZoneInstantInfo struct { pub utoff_secs: i32, pub is_dst: bool }
struct fforest_core::units::Area struct;
struct fforest_core::units::AxisFailure struct { pub axis: fforest_core::units::validity::AxisKey, pub kind: fforest_core::units::validity::AxisFailureKind }
struct fforest_core::units::Carbon struct;
struct fforest_core::units::CardBinding struct { .. }
struct fforest_core::units::CardEvaluation struct { .. }
struct fforest_core::units::CardIntervalEvaluation struct { .. }
struct fforest_core::units::CardIntervalExport struct { .. }
struct fforest_core::units::CardSupport struct { pub species_group: fforest_core::ids::CodeId, pub product: core::option::Option<fforest_core::units::cards::ProductClass>, pub region: fforest_core::ids::RegionId, pub diameter_class: core::option::Option<fforest_core::units::Interval<fforest_core::units::exact::ExactQty>>, pub season: fforest_core::time::SeasonMask, pub mill: core::option::Option<alloc::string::String> }
struct fforest_core::units::ConstantRow struct { pub id: alloc::string::String, pub from: fforest_core::units::MeasUnit, pub to: fforest_core::units::MeasUnit, pub factor: fforest_core::units::ratio::Ratio, pub rule_edition: core::option::Option<fforest_core::units::RuleEditionId> }
struct fforest_core::units::ConversionCard struct { .. }
struct fforest_core::units::Dimensionless struct;
struct fforest_core::units::Doyle struct;
struct fforest_core::units::ExactConversion struct { pub value: fforest_core::units::exact::ExactQty, pub bases: fforest_core::units::BasisSet, pub rounding: core::option::Option<fforest_core::money::RoundingRecord> }
struct fforest_core::units::ExactQty struct { pub mantissa: i128, pub scale: u8, pub unit: fforest_core::units::MeasUnit }
struct fforest_core::units::ExactValue struct { .. }
struct fforest_core::units::FlipMargin struct { .. }
struct fforest_core::units::InternationalQuarterInch struct;
struct fforest_core::units::Interval struct<T = f64> { .. }
struct fforest_core::units::Length struct;
struct fforest_core::units::LogDims struct { pub small_end_diameter_in: fforest_core::units::exact::ExactQty, pub length_ft: fforest_core::units::exact::ExactQty }
struct fforest_core::units::LogScaleBoardFeet struct<R: fforest_core::units::qty::LogRule> { .. }
struct fforest_core::units::LumberBoardFeet struct { .. }
struct fforest_core::units::MappingIndex struct(_);
struct fforest_core::units::MappingKey struct { pub from: fforest_core::units::measurand::MeasurandId, pub to: fforest_core::units::measurand::MeasurandId, pub card: fforest_core::ids::CardRef }
struct fforest_core::units::Mass struct;
struct fforest_core::units::MassGreen struct;
struct fforest_core::units::MassOvenDry struct;
struct fforest_core::units::MeasUnit struct(pub u32);
struct fforest_core::units::MeasurandId struct { pub kind: fforest_core::units::QuantityKind, pub method: fforest_core::ids::MethodEditionId, pub bases: fforest_core::units::BasisSet }
struct fforest_core::units::MeasurandMapping struct(_);
struct fforest_core::units::MeasuredQty struct { .. }
struct fforest_core::units::MemCardBook struct(_);
struct fforest_core::units::MerchSpecId struct(pub alloc::string::String);
struct fforest_core::units::MerchSpecRow struct { pub id: fforest_core::units::MerchSpecId, pub rule_edition: fforest_core::units::RuleEditionId, pub limits: alloc::vec::Vec<alloc::string::String>, pub deductions: alloc::vec::Vec<alloc::string::String> }
struct fforest_core::units::Moisture struct;
struct fforest_core::units::MoistureDry struct;
struct fforest_core::units::MoistureWet struct;
struct fforest_core::units::NotStated struct;
struct fforest_core::units::Qty struct<D: fforest_core::units::qty::Dim, B: fforest_core::units::qty::Basis, R: fforest_core::units::qty::Repr = f64> { .. }
struct fforest_core::units::QtySpec struct { pub unit: fforest_core::units::MeasUnit, pub bases: fforest_core::units::BasisSet, pub scale: core::option::Option<u8> }
struct fforest_core::units::QtyValue struct { pub v: f64, pub unit: fforest_core::units::MeasUnit, pub bases: fforest_core::units::BasisSet }
struct fforest_core::units::Ratio struct { .. }
struct fforest_core::units::RuleEditionId struct(pub alloc::string::String);
struct fforest_core::units::RuleEditionRow struct { pub id: fforest_core::units::RuleEditionId, pub family: alloc::string::String, pub source: alloc::string::String, pub sha256: core::option::Option<fforest_core::ids::Sha256> }
struct fforest_core::units::ScribnerDecimalC struct;
struct fforest_core::units::SolidVolume struct(_);
struct fforest_core::units::Unbased struct;
struct fforest_core::units::UnitRegistry struct { .. }
struct fforest_core::units::UnitRow struct { pub id: fforest_core::units::MeasUnit, pub dimension: fforest_core::units::QuantityKind, pub si: core::option::Option<fforest_core::units::ratio::Ratio>, pub bases: fforest_core::units::BasisSet }
struct fforest_core::units::UnitsRegistryError struct { pub row: alloc::string::String, pub field: alloc::string::String, pub reason: alloc::string::String, pub code: core::option::Option<fforest_core::refusal::RefusalCode> }
struct fforest_core::units::Unregistered struct { pub raw: fforest_core::data_contract::Untrusted<alloc::string::String>, pub missing: alloc::collections::btree::set::BTreeSet<fforest_core::units::import::MissingDecl> }
struct fforest_core::units::ValidityBox struct { .. }
struct fforest_core::units::VolSolid struct;
struct fforest_core::units::VolStacked struct;
struct fforest_core::units::Volume struct;
struct fforest_core::units::logrule::LogDims struct { pub small_end_diameter_in: fforest_core::units::exact::ExactQty, pub length_ft: fforest_core::units::exact::ExactQty }
trait fforest_core::canonical::Canonical trait: core::marker::Sized
trait fforest_core::kernelctl::CancelProbe trait
trait fforest_core::kernelctl::Kernel trait
trait fforest_core::time::Stamped trait
trait fforest_core::time::temporal::Stamped trait
trait fforest_core::units::Basis trait: fforest_core::units::qty::sealed::Basis
trait fforest_core::units::CardBook trait
trait fforest_core::units::Dim trait: fforest_core::units::qty::sealed::Dim
trait fforest_core::units::LogRule trait: fforest_core::units::qty::sealed::LogRule
trait fforest_core::units::Repr trait: fforest_core::units::qty::sealed::Repr + core::marker::Copy
trait fforest_core::units::SiRepr trait: fforest_core::units::qty::Repr<Admission = ()> + fforest_core::units::qty::sealed::SiRepr
trait fforest_core::units::moisture::MoistureRepr trait: fforest_core::units::qty::SiRepr
type fforest_core::data_contract::CvarLimit type = fforest_core::data_contract::objective::RiskBudget
type fforest_core::ids::GateRecordId type = fforest_core::ids::Digest32
type fforest_core::kernelctl::Kernel::Input type
type fforest_core::kernelctl::Kernel::Out type
type fforest_core::time::RecordTime type = fforest_core::time::evidence::TimeBounds
type fforest_core::units::BasisSet type = alloc::collections::btree::set::BTreeSet<fforest_core::units::BasisTag>
type fforest_core::units::BoxPoint type = alloc::collections::btree::map::BTreeMap<fforest_core::units::validity::AxisKey, fforest_core::units::validity::AxisValue>
type fforest_core::units::GreenTons type = fforest_core::units::qty::Qty<fforest_core::units::qty::Mass, fforest_core::units::qty::MassGreen>
type fforest_core::units::OvenDryTons type = fforest_core::units::qty::Qty<fforest_core::units::qty::Mass, fforest_core::units::qty::MassOvenDry>
```

### Research-track label (BD-600, ADR-TRACK-01, B3D-WP-18-03/-04)

Additive post-freeze S0 addition to `fforest-core::claim`:
- `Track { Qualified, UnqualifiedResearch }` (no `Default`; P-8 JSON and §30.6 TOML exact spellings
  `"Qualified"` and `"UnqualifiedResearch"`, frozen golden at `tests/golden/track.json`).
- `TrackRecord { kind, subject, track }` pinning the top-level `"track"` key (missing or unknown
  `"track"` fails decode naming `track`).
- `track_banner(Track) -> &'static str`: `"QUALIFIED"` for `Qualified` and
  `"UNQUALIFIED RESEARCH: no authority, not gate evidence for a qualified scope"` for
  `UnqualifiedResearch`.
- Pure predicates: `admit_as_gate_evidence(Track, bool)` (240 exit 8 when `UnqualifiedResearch`
  is offered to a non-research gate; research gates such as `GATE-SLICE-01` pass),
  `admit_as_authority_input(Track)` (316 exit 7 for `UnqualifiedResearch`), and
  `admit_realized(&WorldKind)` (114 exit 3 for `Sim` or `Replay`).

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

`claim::track` (BD-600, B3D-WP-18-03) refuses `FFOREST-REF-114` (exit 3) when `Sim` or `Replay`
is offered as realized, `FFOREST-REF-240` (exit 8) when `UnqualifiedResearch` is offered as gate
evidence to a non-research gate, and `FFOREST-REF-316` (exit 7) when `UnqualifiedResearch` is
offered as an authority input.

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

A `Track` value asserts nothing about model quality, calibration, or economic merit; only an
admitted gate record qualifies an output.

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
