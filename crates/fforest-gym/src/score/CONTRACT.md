# Supplied bounded comparison contract

Status: the fixed-n `bounded-mean-1` numerical kernel from §27.9, partial BD-730.
The numerical bounded/discounted modules depend only on S0 core. They perform no I/O, native floating
arithmetic, random sampling, ledger writes, proof authentication or promotion.
The separate [episode adapter](episode/CONTRACT.md) joins supplied physical
execution and market cash to a partial operating endpoint.

## Purpose, layer, closure and unlock

The `fforest-gym::score` module (K4, §31.5): the numerical kernel named in the status
above. Closure and unlock are the parent [fforest-gym contract](../../CONTRACT.md)'s.

## Ownership and exclusions

### Frozen design and trusted review

`check_bounded_mean` admits an immutable `BoundedMean` from a supplied
`BoundedMeanSpec`, an explicit `AlphaSpending` allocation and `ReviewedSupport`.
The statement binds the task, frozen candidate, comparator, condition, scorer,
generator, pre-admission history, freeze time, fixed cluster count, inclusive
whole-domain support, threshold and score coordinate. The coordinate retains
accounting-unit code/version/scale, economic money basis, total/per-acre/per-share
normalization, physical support, valuation time and the frozen valuation rule.
No currency, tax, area, ownership, share-count or valuation conversion is inferred.

The caller must have reviewed that complete support and conditional independence
statement for the eligible scorer and frozen cluster law, including all liabilities
and approximation enclosures. `ReviewedSupport` names that statement and its proof
artifact. The kernel requires the exact statement digest; a missing review or a
review of another candidate, scorer, support or history refuses 628. This is a
trusted caller admission boundary. A Rust caller can construct the review DTO;
the module does not load, authenticate or independently prove a referenced artifact.
The observed range, a fitted normal law and a Monte Carlo percentile are never
substituted for the whole-domain support proof.

## Public types and formats

### Discounted score export

`discounted_enclosure` converts a core `DiscountOutcome` proof enclosure into
score money. Discount records retain exact or outward rational values in major
currency units. The adapter decodes their canonical fractions, multiplies by
the admitted `10^scale`, floors the lower endpoint and ceilings the upper.
Negative values use the same outward directions. The displayed rounded amount
never replaces the enclosure, and a score endpoint outside i128 refuses rather
than saturating. Even an exactly discounted rational can need two adjacent minor
units to enclose it.

The adapter checks the registered money basis and scale, matching result/record
mantissas, ordered endpoints, valid rounding and the core invariant that both
endpoints prove the recorded displayed amount. It consumes the caller's bounded
exact work. These checks establish local record consistency, not authenticity
of the public DTO or its cash/rate inputs. An integrating driver computes the
valuation itself and retains its complete source bindings alongside the score.
Seven regressions cover signed exact and irrational values, all nine display
rounding rules, admitted scale extremes, malformed/mutated records, cancellation
of false precision between paired arms and work/range refusals.

### Checked finite-sample promotion procedure and PX-14 cross-check (BD-730)

`score::promotion` extends the K4 numerical kernel (std-only, zero `asupersync`,
zero filesystem/clock/OS-RNG paths) with the §27.9 pre-admission witness checks,
controller-side `alpha_i = alpha / [i(i+1)]` spending, outward minor-unit rounding
(`outward_money_bounds`), ADR-GYM-07 four-condition IUT evaluation
(`evaluate_promotion_iut`), descriptive-only `PairedT` benchmark (`PairedTReport`,
structurally incapable of yielding `Promote`), `mb-1` analytic support proof
(`mb1_support_proof`, planning span `400 $/ac`), `FMT-KA-1` manifest/row digest
and commit-order verification (`parse_ka_manifest`, `verify_ka_fixture_bytes`,
`check_ka_consumer_commit_order`), the five-law × seven-index PX-14 null battery
(`PX14_INDICES`), and the labelled 200 planted-null implementation diagnostic
(`run_200_null_diagnostic`). `tests/promotion_bounded.rs` and
`e2e/promotion_bounded.sh` cross-check `px14-rare` byte-for-byte against
`BD-735`'s frozen `KA-PROMO-RARE` case bytes.

## Invariants and guards

### Exact spending and outward bounds

The pure allocation retains a task-ledger identity, total `0 < alpha < 1` and
positive u64 index `i`. Its one-sided allowance is exactly
`alpha_i = alpha / (i(i+1))`, including `u64::MAX` without index overflow.
Only the durable task controller can allocate, consume or refund an index; this
module cannot make a copied allocation unique. The controller must retain spent
indices even when execution, admission or a tested premise fails.

For `n` fixed independent paired clusters with true contrasts supported on `[L,U]`,
the radius is an outward rational enclosure of
`(U-L) * sqrt(log(1/alpha_i)/(2n))`. Both logarithm and square root use the core
directed integer bounds at 16–256 bits. Their upper endpoints give a conservative
radius. The checked design retains both mathematical enclosures and exact work
accounting. A proved singleton support uses zero radius exactly. Exhausted work,
capacity or unsupported precision returns an error, never an approximate fallback.

Each cluster carries an enclosure for its raw candidate-minus-comparator score.
`pair_enclosures` computes `[candidate.lo - comparator.hi,
candidate.hi - comparator.lo]` after checking money coordinates. Thus candidate
105±4 and comparator 100±4 give `[-3,13]`; the apparent point gain 5 cannot discard
either arm's approximation error. The sample's exact lower and upper means are
computed without clipping, normalization, reweighting or empirical tail repair.
The reported bounds subtract/add the conservative radius from those means.

`ClearsThreshold` requires the lower bound to be strictly greater than the
threshold. `BelowThreshold` requires the upper bound to be strictly less. Equality
and all other overlaps remain `Inconclusive`. Under the reviewed premises, each
wrong bound side has probability at most `alpha_i`. These two sides together are
not a two-sided interval with coverage `1-alpha_i`; their union has the ordinary
bound `2*alpha_i`. None of these numerical decisions issues a promotion receipt.

### Original draw roster and F-4

`BoundedMean::evaluate_outcomes` accepts the original ordered draw identities
and one result for every ordinal. The caller retains the original draw roster
and supplies the cause of each end. The kernel checks time, design, identity,
score coordinates and completeness before it evaluates eligibility. It requires
an actual paired score for completed arms and for an executed fallback that
cites its trigger and receipt. Fully scored eligible draws feed the existing
bounded comparison and intersection-union rule.

An unsupported candidate yields Ineligible(612). A study fault on either arm
makes the request Inconclusive, including when both fault types occur.
The report binds every end and original ordinal and retains the full count.
Where every raw contribution is known, the report includes their exact mean
interval over that count. An unknown contribution leaves the diagnostic absent.
For KA-8, contributions −100 and +1, with the loss out of domain, retain
the diagnostic mean −49.5 and return Ineligible(612). A blocked roster exposes
no numerical report to the comparison rule. No draw is replaced.

Admission charges one logical iteration per draw. An eligible numerical
evaluation consumes another iteration per draw from the remaining budget.
The complete report's digest is the FMT-CAS-1 root of its canonical P-8 bytes.
The object carries `kind = FixedRosterReport`, `version = 1`, and the checked
design's allocation by reference.

### Comparing guarded forest episodes

For supplied experiments the driver freezes an ordered `EpisodeRoster` and uses
its digest as `BoundedMeanSpec.scorer` before support review. The coordinate
identifies the aggregate endpoint. Each row pins the original world/draw
identity, physical and model conditioning, source harvest rules and the exact
draw-specific terminal valuation rule. The driver supplies these commitments
and their interpretation. A reference pair can reproduce them with
`EpisodePair::draw`. Reconstructing a roster from observations alone gives
no evidence of advance commitment or independent sampling.

`BoundedMean::evaluate_episodes` accepts actual original or continued pairs in
draw order. For a continuation it checks the original policies and uses the
final report time. It derives both monetary endpoints from the guarded
contrast. Missing value or unmet duties on either arm retain the offending
ordinals and withhold the estimate across the full roster. An unguarded pair,
changed conditions or a duplicate or substituted draw refuses 612. A complete
roster uses the same outward bounds and support checks as `evaluate_outcomes`.
The adapter charges one additional solver iteration per draw and passes on the
remaining budget. Roster construction separately costs one iteration per draw.
The comparison binds the reviewed design, ordered pair digests, coverage
statuses and any numerical roster report in canonical bytes. Cluster keys, rosters
and comparison receipts use distinct `kind` values in FMT-CAPPROG-1.
`replay_episodes` rebuilds the entire assessment from the guarded pairs and
requires the exact retained bytes, including missing coverage. This operation
neither admits a sealed campaign nor issues a promotion.

### Comparing one policy against a frozen slate

`EpisodeSlate::freeze` takes an explicit ordered set of condition digests,
applicable baseline ids and policy digests, and the independently checked
designs for one aggregate endpoint. The correctly specified condition tests
all supplied BL-2 through BL-6 baselines against the minimum effect. Each
misspecification, sealed class and identifiability probe tests BL-2 against
the negative non-inferiority margin. BL-2 is mandatory. The task driver owns
the completeness and authenticity of the declarations, the meaning of each
condition and the applicability of the baseline set. Weighted discovery
refuses 615. Missing, duplicated or inconsistent required tests refuse 628.

All designs share the task, candidate, history, freeze time, allocation and
coordinate. Within a condition they use the same ordered roster, generator
and sample size. One identical roster cannot stand for two conditions.
`assess` accepts only actual guarded comparisons. Each baseline in a
condition must see the identical candidate operating history, including
any reference continuation. Operating digests bind execution, cash and
closing inventory independently of the paired evaluator's unused budget.
Unavailable valuations or unresolved obligations on any test withhold the
family decision and retain the affected design ids. Otherwise the full
intersection-union rule applies, including support failures. Assembly and
assessment each reserve one logical solver iteration per design.

The slate and assessment use distinct kinds in FMT-CAPPROG-1. Replaying
the underlying comparisons with `replay_episodes`, then the family with
`EpisodeSlate::replay`, checks every retained byte. The assessment follows
the frozen order regardless of report arrival order. This supplied numerical
test establishes no detector, eligibility, independent-sampling or sealed
promotion claim.

### Resources, records and reproducibility

The supported ceilings are 100,000 clusters, 1,024 required comparisons, 32-byte
accounting-unit names and 64MiB canonical records. Unit names are bounded before
public statement serialization or error construction. Evaluation reserves one
logical solver iteration per supplied cluster before sorting. Exact limb work
uses a separate bounded `WorkBudget`. Cancellation is checked before reservation,
for each row and at final publication. Bounds and decisions satisfy Exact
determinism; no weaker numerical lane is introduced.

P-8 statement, design and report bytes use `FFOREST-BOUNDED-MEAN-1` domains.
Valid reports retain the complete canonical ordinal-sorted cluster inputs,
checked design/proof, alpha allocation, units, raw means, outward bounds,
decision, logical evaluation time and arithmetic work. Reordering the input
slice preserves report identity. Changing frozen meaning or an admitted source
changes it. These are inspectable numerical receipts, not the authoritative
sealed `ComparisonRecord` format or a ledger publication.

`tests/bounded_comparison.rs` covers the exact telescoping spending schedule,
the independent high-precision radius known answer, both-arm approximation
uncertainty, full i128 support, strict singleton thresholds, all admission and
sample-premise failures, complete required-comparison binding, canonical replay,
every cancellation poll and resource exhaustion. Exact finite-law enumeration
checks null families with skew, rare events, zero inflation, mixtures and near
degeneracy. `examples/bounded_comparison_probe.rs` demonstrates the difference
between a point gain and a gain whose approximation enclosure crosses zero.

Sealed world generation, empirical calibration, authenticated proof review,
durable alpha allocation, eligible baseline production, complete owner-value scoring,
promotion and authority remain separate integration work. This slice does not
close the whole BD-730 acceptance gate.

## Refusals

### Cluster admission, failures and complete comparison families

Evaluation requires exactly the frozen number of clusters, dense ordinals
`0..n-1`, unique paired-cluster identities, the immutable design digest, availability
between freeze time and evaluation time, matching money coordinates, ordered
enclosures and complete containment inside proved support. A cluster is the
independent paired unit, not a tree, agent arm or correlated within-episode sample.

An observed breach returns `PremiseBreach` with no numerical bounds. The report
retains the opened allocation and the first canonical breach category; it claims
no complete audit of rejected input bytes. No offending row is clipped, dropped
or silently replaced. Resource and cancellation failures return no report and do
not modify the checked design or allocation.

`assess_required_comparisons` requires a nonempty, unique, complete supplied
roster, one report for every named design and a common task, candidate, frozen
history/time, allocation and coordinate. Every required comparison must clear
its own threshold. An adverse condition or comparator cannot be averaged away.
This is the intersection-union numerical rule, with no additional multiplicity
factor for that all-required claim. Completeness and applicability of the frozen
roster remain the task controller's obligation.

## No claims

Its reports are inspectable numerical receipts, not the sealed `ComparisonRecord` format or
a ledger publication. Sealed world generation, empirical calibration, authenticated proof review,
durable alpha allocation, eligible baseline production, complete owner-value scoring, promotion
and authority are not supplied, and the whole BD-730 acceptance gate is not closed (see Resources,
records and reproducibility).

## Stack, lifts and analogues

Depends only on S0 fforest-core; no franken-stack crate, lift or analogue row.

## Verbs and gates

Serves no CLI verb. tests/bounded_comparison.rs and examples/bounded_comparison_probe.rs
exercise it; the parent's GATE-GYM-* rows will measure it, and none is recorded.

## Split or retirement

Follows the parent fforest-gym contract.
