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
Ledger I/O, system clocks, time zones, growth models, runtime admission and financial policy stay outside this crate.

## Public types and formats

The time module exposes ForestTime (signed i64 microseconds from the Unix epoch), CivilDate,
TimeInterval, YearFraction (reduced i128/u64 with denominator dividing L), YearBasis, Days,
DayOffset, SeasonMask, PeriodId and PeriodKind. Its textual codecs reject noncanonical integers
and fractions. The canonical module implements their persisted P-8 representations.

FMT-IDS-1 binds CLI prefixes to distinct types. FMT-ANCHOR-1 stores a little-endian count followed by
(cell, sequence, 32-byte head) rows. Only ledger cells 1–8 construct; rows must be unique and ascending.
External Sha256 and internal Digest32 remain different Rust types. Landbase CellId is not LedgerCell.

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
store SI values. ExactQty is a raw decimal wire DTO; UnitRegistry::bind_exact and Qty::from_exact admit it
against a caller-provided registry before public arithmetic. ExactValue retains basis tags and the
unit definition; typed exact quantities retain their admitted definition as well. Reusing an ID with
a different definition does not make values compatible.

Money currently owns only the nine RoundingRule variants, explicit Rounding/RoundingRecord data and
the shared DayCount re-export. No valuation, currency model or owner policy is claimed.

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

The minimum timestamp is -290308-12-21T19:59:05.224192Z. The Dec 22 date printed in the
original §8.5/BD-031 example is one day late: floor(i64::MIN / 86,400,000,000) is
-106,751,992, the Gregorian epoch-day of Dec 21. The regression suite independently
counts leap years and checks this identity.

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

## No claims

These primitives do not claim calibrated forestry predictions, economic value, an admitted runtime
or a completed milestone. BD-030/031 remain open until their full integration and gate requirements are met. World/label joins,
remaining DTOs and rounding-history adapters, static claim checks, the source-pinned SHA/BLAKE3 corpus captures and the complete refusal envelope remain unfinished.

## Stack, lifts and analogues

The time implementation is dependency-free Rust. Three temporary u64 limbs keep exact intermediate
products; the persisted representation remains i128/u64.

L-01 reuses the exact BLAKE3 bytes already retained for L-08, with a separate provenance-header patch.
The FF-SIM-00 pin stays candidate under the existing P-10 rule; no origin-corpus certification or
GATE-LIFT-01 pass is asserted. Streaming SHA-256 is forestry-owned safe Rust and uses constant memory.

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
not a completed BD-034 gate or the later registered `fforest units` command surface.

## Split or retirement

At M2 the authz boundary moves to fforest-authz with its contract (§31.4).
