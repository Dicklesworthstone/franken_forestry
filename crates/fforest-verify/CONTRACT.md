# fforest-verify contract

Status: partial implementation (§0.4), including a useful finite-law portion of BD-273.
Determinism: exact bounded rational probabilities and rational scores; fixed-order IEEE-754
basic arithmetic for scalar projections. No platform transcendental functions are used: the lifted
`monitors::eproc` calls only L-02's deterministic `fforest_core::lift::det`.

## Purpose, layer, closure and unlock

Owns (§31.4 atlas): KAs, oracles, exploits, scores, e-proc, gates. Layer: K4 (`scores`, `monitors`, `forecast`) and T (`testpit`, `gates`, `t-layer` feature, default off) (§31.5). Closure: main. Unlocked at M0.

## Ownership and exclusions

`scores` owns checked finite-law, empirical-ensemble and explicit point-mass CRPS; exact binary
and multicategory Brier; two-quantile interval scores; randomized PIT; 50/80/95% central coverage;
registered-support normalization; attained best/worst missing-slot scores; and auction outcome
scoring. It depends only on S0 `fforest-core` and std. It reads no ledger, files, network, clock,
environment or random source.

`monitors::eproc` is the L-04 lift of FrankenSim's anytime-valid inference module (see Stack, lifts and
analogues). The forestry monitors built on it (`monitors::PairwiseRace`, BD-274; `monitors::DriftMonitor`,
BD-650), continuous distribution scores, the floored log diagnostic, the complete `ScoringRule` codec,
forecast admission, settlement receipts and the testpit/gate layers remain pending. This does not close
BD-273 or any milestone.

## Public types and formats

`FiniteLaw` admits explicit finite atoms with exact `Ratio` probabilities, equally weighted
ensembles, Dirac and Bernoulli laws. Admission validates every supplied location, removes
zero-weight locations, sorts and merges identical locations, and requires a total probability
of exactly one. `Atom` is an input DTO; admitted laws have private fields. One input roster is
limited to `MAX_ATOMS` (one million) before filtering or merging.

`ScoreDomain` retains both inclusive endpoints and their finite positive width. `ScoreBounds`
records attained minimum/maximum losses over that outcome domain. `IntervalForecast` retains
its two ordered finite quantiles and exact nominal level. `Coverage` reports central 50/80/95%
membership. Exact counterparts `crps_exact` and `interval_score_exact` accept rational scalar
projections; `brier` and the randomized finite-law PIT return exact `Ratio` values.

`crps_pair_bounds_exact` and `brier_pair_bounds` derive the attained signed
range and symmetric span for baseline loss minus candidate loss on a shared
outcome. The finite CRPS kernel evaluates the exact difference at the domain
endpoints and at both laws' atom locations in one sweep after sorting.
Its output is in raw score units. An identical pair has zero span.

`RaceRoster` freezes forecast IDs, positive weights and common or per-slot
spans for one update unit. Evaluation requires an explicit state for every
ID and returns the exact weighted raw difference and bounded race input.
Missing, void and redacted outcomes each contribute the worst normalized
difference. Counts retain the distinction. This arithmetic is upstream of
conditional-null review, e-process updates and ledger settlement.

`ForecastRaceUnit` binds both predictions, weights, and the score rule for
every forecast ID before resolution. A unit admits either binary Brier or
finite rational CRPS divided by the common frozen support width. The caller
can select a common unit span or a tight span derived separately for each pair.
One call scores raw outcomes and accounts for each slot in the race input.
The finite-law input budget is one million atoms across the whole unit.

`StatusSet` freezes an ordered, nonempty set of auction statuses. `StatusLaw` requires exactly
one probability per status in declaration order, summing exactly to one. `AuctionForecast`
retains the status law, conditional normalized-price law, `PriceNorm` and nonnegative price
weight. `PriceObservation` carries the observed price and positive matching normalizer.
`AuctionScore` preserves its exact status term, optional price term, weight and scalar total.
`ScoreOutcome` distinguishes `Scored`, unscored `Void`, and `Missing`.

The shared rational known answers are retained in `tests/golden/scores/crps_kat.json` for future
K1 parity without introducing a dependency from growth into verification. These input kernels
do not yet encode a frozen FMT-FCST-2 scoring rule.

## Invariants and guards

Finite CRPS integrates the constant-CDF segments in O(n) after one O(n log n) admission sort.
Every term is nonnegative, avoiding cancellation between two large expectations. Tail mass is
subtracted in exact rational arithmetic before conversion to binary64. Exact scalar paths never
silently approximate or saturate. Rational capacity exhaustion and non-finite scalar results
are errors. No approximate probability tolerance, renormalization or score clipping is allowed.

Range-normalized CRPS checks both the complete predictive support and the outcome against the
frozen domain. Supplying only its width cannot perform this check and is not an accepted API.
Normalization divides by that domain's width; input breaches return `OutsideSupport`.
Bounds use convexity: a median (clamped to the outcome domain) attains minimum CRPS and a domain
endpoint attains its maximum. Interval-score bounds similarly evaluate its minimizing interval
and the domain endpoints. These are scalar IEEE-754 calculations, not outward certified enclosures.

PIT is exactly F(y-) + v·(F(y)-F(y-)); the caller supplies the independently keyed v. Central
coverage uses the lower inverse CDF at the exact tail probabilities, with inclusive endpoints.
An interval score is proper for its two quantiles only. An incorrect point mass is scored and
penalized; it is never converted to a missing or excluded forecast.

Auction scoring adds multicategory Brier to the declared weight times conditional normalized-price
CRPS only for `AwardPriced`. An award at upset remains an award. `AwardUnpriced` and `NoAward` carry
only the status score. A status outside the frozen set or a `NotObservable` result returns `Void`;
an unpublished result returns `Missing`. Neither is score zero. A published `AwardPriced` without a
price is an input error, as is an unrelated status carrying a price or a mismatched normalizer.
Missing auction bounds enumerate all frozen statuses and require a price domain whenever its
positive-weight price term can occur. Skill is undefined when the common-roster baseline mean is zero.

## Refusals

Typed `ScoreError` distinguishes invalid laws/observations, non-finite inputs, arithmetic
exhaustion, atom limits, invalid levels, nonpositive domain width, out-of-support inputs,
normalizer mismatch and missing bounded-domain support. The future registrar/driver maps these
to its context-specific refusal envelope; this library neither creates a synthetic success nor
silently maps a missing outcome to zero.

## No claims

A computed proper score supplies no calibration, eligibility, evidence class, forecast registration,
authority, or probability that a policy is superior. The scalar law and observation coordinates
must already use the same admitted unit/basis; these projected numbers are not unadmitted
physical-quantity arithmetic APIs. A declared Dirac here does not supply the frozen premise or
degenerate-law record required by the eventual registrar. No normality, interpolation between
unlisted quantiles, continuous density, or independence between outcomes is inferred.

## Stack, lifts and analogues

Uses the existing `fforest_core::units::Ratio`; no third-party dependency. CRPS integrates the
definition directly. Independent test oracles use the quadratic expectation identity.

- L-04 `monitors::eproc` (BD-443): fs-eproc `lib.rs` → `monitors/eproc.rs`, `bernoulli.rs` →
  `monitors/eproc/bernoulli.rs` and `hardening.rs` → `monitors/eproc/hardening.rs` at the FF-SIM-00 pin, each
  the origin blob after its `registries/lifts.toml` patches, replayed by `xtask check-lifts` and never edited
  in place (INV-SCOPE-3): betting e-processes, `PairwiseRace`/`LossSpan`, the Gaussian and Bernoulli mixture
  confidence sequences, e-value arithmetic and e-BH, and the conformal hardening monitors, under their origin
  names (no rename transform, B3D-WP-08-06). Besides the four-line header, the patches change only path
  prefixes: the three `fs_math::det` references (lib.rs:32, bernoulli.rs:17, hardening.rs:221) become L-02's
  `fforest_core::lift::det`, and hardening.rs:23 `use crate::{…}` becomes `use super::{…}`. lib.rs:506–842,
  the inline `#[cfg(test)]` module that imports the dev-dependencies `fs_rand` and `fs_obs`, is excluded
  (`excluded_ranges = ["506–842"]`); bernoulli.rs's own tests are kept and run. lib.rs:27–28
  `#[cfg(feature = "conformal-hardening")] pub mod hardening;` is kept byte for byte, and this crate declares
  `conformal-hardening = []` in `default`, so the hardening monitors always build (B3D-WP-08-07).
  `monitors::eproc::VERSION` is fforest-verify's own version: lib.rs:35 `env!("CARGO_PKG_VERSION")` is kept
  byte-identical and now reads this crate's package version (B3D-WP-14-02). `monitors/mod.rs` is forestry's
  (`#[rustfmt::skip] pub mod eproc;`, no header). The lifted `eproc::PairwiseRace` and
  `eproc::hardening::DriftMonitor` stay as lifted bytes; the forestry monitors of the same names are built
  beside them, not on top of them.

The golden `monitors::eproc_golden::l04_paths_match_origin` (forestry's own) runs exactly 10³ registered
paths (250 betting e-processes, then 150 each of pairwise races, Gaussian and Bernoulli mixture CSs, drift
monitors and coverage claims; 1 to 300 observations each) and compares each path's BLAKE3 trace of per-step
outputs, plus the e-value arithmetic over the paths' ends, bitwise with `tests/golden/lift/L-04/origin.json`,
which `crates/xtask/golden_gen/` generated at the pin from `inputs.json` (SeedRoot domain
"GATE-LIFT-01/L-04/v1"). Because every e-value goes through L-02, it checks both lifts together; a
mismatch first needs L-02's golden checked. While FF-SIM-00 is not a retrievable P-10 pin the row stays
`candidate`; no GATE-LIFT-01 pass is asserted.

## Verbs and gates

`cargo test -p fforest-verify` exercises independent CRPS known answers and the quadratic oracle,
truth-minimizing probability grids, extreme probabilities, range breaches, exact PIT ties,
central coverage, interval penalties, missing-slot extrema and the distinct auction outcomes.
`cargo run -p fforest-verify --example scores_probe` demonstrates driver-projected scoring.
Registered forecast verbs, FMT-FCST-2 admission and gate evidence remain pending.

## Split or retirement

No split planned through M4 (§31.4).
