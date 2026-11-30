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
BD-058 now supplies the strict P-8 byte codec, scalar/container adapters and typed time adapters.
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
and exact-field helper support typed DTOs. Decoding verifies both canonical JSON and the typed
re-encoding, so narrowing a number or normalizing a field cannot silently change committed bytes.
Depth is bounded at 128 containers; callers own total byte limits at their I/O boundary.

## Invariants and guards

All civil days have exactly 86,400 seconds. Dates use the proleptic Gregorian calendar.
Intervals are nonempty and half-open; timestamp arithmetic never wraps or saturates.
Year-fraction arithmetic reduces exact wide intermediates before deciding whether a result fits i128.
No time operation reads a system clock, filesystem or environment.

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
Canonical-data errors use 218/exit 8; duplicate keys, nonfinite numbers, nonminimal escapes,
noncanonical ordering and alternate typed representations refuse.

## No claims

These primitives do not claim calibrated forestry predictions, economic value, an admitted runtime
or a completed milestone. BD-030/031 remain open until their full integration and gate requirements are met. World/label joins,
remaining DTOs, the source-pinned SHA/BLAKE3 corpus captures and the complete refusal envelope remain unfinished.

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
regression protects the content-ID spelling from Rust/ES2015 formatter differences. Run the time tests with
cargo test -p fforest-core time. Gate records and the WP-01 freeze remain separate unfinished work.

## Split or retirement

At M2 the authz boundary moves to fforest-authz with its contract (§31.4).
