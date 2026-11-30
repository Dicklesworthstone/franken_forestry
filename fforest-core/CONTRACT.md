# fforest-core contract

Status: partial implementation (§0.4), not a frozen WP-01 API. Determinism: exact for time arithmetic.

## Purpose, layer, closure and unlock

Owns (§31.4 atlas) the shared pure contracts and numerical primitives for every forestry crate.
Layer: S0 core, std only (§31.5). Closure: main. Unlocked at M0.

## Ownership and exclusions

The registry reader and card-convention reader already exist. BD-031 now supplies exact timestamps,
Gregorian dates, half-open intervals and bounded-denominator year fractions.
Ledger I/O, system clocks, time zones, growth models, runtime admission and financial policy stay outside this crate.

## Public types and formats

The time module exposes ForestTime (signed i64 microseconds from the Unix epoch), CivilDate,
TimeInterval, YearFraction (reduced i128/u64 with denominator dividing L), YearBasis, Days,
DayOffset, SeasonMask, PeriodId and PeriodKind. Its textual codecs reject noncanonical integers
and fractions. Persisted P-8 integration belongs to BD-058.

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

## No claims

These primitives do not claim calibrated forestry predictions, economic value, an admitted runtime
or a completed milestone. BD-031 remains open until its full integration and gate requirements are met.

## Stack, lifts and analogues

The time implementation is dependency-free Rust. Three temporary u64 limbs keep exact intermediate
products; the persisted representation remains i128/u64. It introduces no new dependency or lift.

## Verbs and gates

No CLI verb is claimed yet. Tests cover all Gregorian dates from 1900 through 2200, 10,000 full-range
timestamp round trips, independent Python Fraction known answers for extreme rational arithmetic,
overflow, canonical encodings and denominator closure. Run the time tests with
cargo test -p fforest-core time. Gate records and the WP-01 freeze remain separate unfinished work.

## Split or retirement

At M2 the authz boundary moves to fforest-authz with its contract (§31.4).
