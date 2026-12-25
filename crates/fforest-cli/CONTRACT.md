# fforest-cli contract

Status: partial M0 implementation (§0.4). Version: M0 command surface (57/59 M0 verbs wired; 18 M1/M2 rows locked above ceiling). Determinism: canonical leaf payloads and registry-generated dispatch.

## Purpose, layer, closure and unlock

Owns (§31.4 atlas) binary `fforest` and its registry-generated verbs. Layer: U surface (§31.5),
with no authority path. Closure: main. Unlocked at M0. This implements the first usable read-only
ledger adapters and the corresponding subset of BD-070/301; the complete owner beads remain open.

## Ownership and exclusions

Help needs neither a principal nor a store. Root and group lists show the registry kind for each
dispatched name. A kind describes the declared operation. Ingest can also retain results in a
writable store, and `data notice` writes files under `--out` even with kind `read`. See leaf help.

The dispatcher parses registry-defined leaves, flags, switches (`--dry-run`, `--basis`, `--card`,
`--verify-only`, `--perturb-check`, `--check-evalid`, `--check-gaps`, `--ownership`),
read pagination (`--limit`, `--cursor`), world bindings, and `runs_as` role gates
(`ledger:operator` and effective-UID `fforest-mirror` -> `330` pre-handler). Data-lane adapters
(`handlers::data`, `BD-108` + `BD-117`) run `data catalog` and `data resolver list` directly in `main`,
enforce mirror-role G-XCHG disk-crossing promotion (`data exchange promote`, reading `registries/crossings.toml`
through S0 `fforest-core::assurance`, verifying `FMT-CAS-1` roots via S0 `fforest-core::cas`, running
`fforest-ingest scan` through `fforest-runtime::run_subprocess`, and installing atomically with a P-8
`PromoteReceipt` written last) and revocation (`data exchange withdraw`, appending chained P-8
`FMT-DATATOMB-1` lines to `mirror/tombstones.ndjson` and moving entries to `withdrawn/`), and
delegate the eight ingest-backed leaves (`mirror`, `verify`, `license-check`, `notice`,
`quarantine`, `corpus build`, `corpus audit`, `resolver snapshot`) to the isolated `fforest-ingest`
helper binary through `fforest-runtime::run_subprocess`, storing and rechecking the single P-8
`IngestLeafResult` line without linking `ingest/` (B3D-WP-03-40, B3D-LEAD-15c-2, -3). Ledger adapters delegate to `fforest-ledger::verbs` for
read inspection, role-gated witness anchoring (`anchor`), and signature-verified HumanAct commits
(`act commit`), to `fforest-ledger::replay` for deterministic replay (`replay`), and to
`fforest-ledger::bundle` for offline `FMT-BUNDLE-1` verification (`bundle verify`), and
`fforest-ledger::forecast_registry::verbs` for M0 forecast registration, due listing, mirrored
resolution with `--dry-run`/`--confirm`, and read-time witness-joined ledger listing (`forecast *`;
BD-289), plus the six M1 forecast adapters (`lanes`, `monitor_show`, `investigate_open`,
`investigate_show`, `investigate_close`, `score`; BD-285, BD-770, locked above the M0 ceiling
until M1 unlock). Forecast registration retains canonical question bytes before
appending to the journal. On reopen, registration by ID, ledger and
resolution read those bytes. Registration by ID and by JSON both
refuse 218 on conflicting saved question bytes, including during
`--dry-run` and even when the legacy catalogue is valid. The CLI can read legacy
entries but does not rewrite the catalogue on registration.

Claim and units
adapters delegate to K0 `fforest-claim::{read,units_json,claim}` without fabricating claims or
bypassing `assess`, G-WORLD, G-AOA, G-EXEC, or G-UNIT-3. Substrate read adapters inspect committed
registries (`franken-stack.lock`, `registries/allowlist.toml`, `registries/lifts.toml`,
`crates/*/CONTRACT.md`, `docs/delivery/drift/`) via `fforest-core::registry` with zero dependency on
`xtask`. This crate does not execute effects, mint unverified acts, repair bytes, call
`std::process::Command` directly (delegating isolated helper execution strictly through
`fforest-runtime::run_subprocess`), or run background jobs. `substrate drift record` (`prepare`, xtask-only) and `substrate lift verify`
(git origin replay) remain locked.
No dependency on xtask or external parser/runtime libraries is introduced into the product closure.

## Public types and formats

Invocation holds parsed flags, positionals and the selected world. Output carries stdout bytes,
stderr diagnostics and a spine exit. Failure preserves registered refusal codes and operational
resource/I/O exits. generated::run provides an in-process entry point; generated::built_verbs
provides exactly the available leaf metadata used by dispatch and help.

Successful M0 leaves emit canonical P-8 JSON plus one newline. Failures use the S0 Refusal DTO
where a registered code applies. Budget/I/O failures carry a structural status with a null code;
they are not represented as corrupted data. This is the M0 leaf-payload contract, not FMT-ENV-1.
The display flags are validated, but M0 payloads remain canonical JSON without ANSI color.

The sole placement manifest is FMT-VERBPLACE-1 at src/verbs/placement.toml. xtask gen verbs derives
the manifest, parser, table and help from registries/verbs.toml, the active allowlist ceiling and
the actual handler adapters. Missing adapters remain locked and are omitted from available help.

## Invariants and guards

Every bound read requires --world or FFOREST_WORLD. An explicit flag wins over the environment;
Real always requires the explicit flag. Help does not read the store or require world metadata.
Malformed inherited UTF-8 cannot block help or override a valid explicit world selection.
Unknown, duplicate and conflicting flags refuse before dispatch. Sim uses a complete W- digest,
Replay a complete anchor digest, and tenant worlds a checked TenantId.

World discovery compares complete committed identities across all eight cells, including Sim
truth commitments and Replay as-of metadata. No synthetic truth or Replay metadata is invented
for an empty store. A selected cell limits the report, not the store-wide identity check.

Ledger verification traverses retained cross-cell citations and CAS dependencies without a writer
lock, fsync, repair or truncation. The requested CAS root is checked separately from its retained
children so a stale request cannot conceal committed-data damage. CAS get verifies the complete tree in the same traversal that collects the
requested bytes. The default verification budget is 64 MiB per root. With --length N and
optional --offset K (zero by default), a caller can raise --max-bytes to inspect a small
window of a larger object. The hex payload is limited to 64 MiB of source bytes per call.
A read ending past EOF returns the remaining bytes. At EOF it returns an empty window.
An offset past EOF is a usage error. The window response includes total len, offset,
returned_len and chunk_count. Whole-object reads retain the ordered chunks field. An empty store reports empty, never a fabricated successful nonempty history.

The generator supports the active M0 `read`/`explain`/`commit`/`admin` surface with optional
`--dry-run` (`dry_run = "available"`), commit confirmation digests bound to `--confirm`
(`confirm_digest_required = true` with `grant_flag = false`), read-only pagination
(`--limit`/`--cursor` on `Read`/`Explain` verbs with `pagination_supported = true`), switch flags
(`--basis`, `--card`, `--ownership`), and `ledger:operator` `runs_as` dispatch. It rejects adapters requiring
`plan`/`prepare`/`execute`, unknown M1/M2 roles, action classes, async jobs, non-read pagination,
batch input, unbound confirmation or `dry_run = "required"` protocols until those dispatch paths
exist. M0 missing-adapter leaves (`substrate drift record`, `substrate lift verify`) use 110;
registered rows above the active milestone ceiling (`M1`/`M2` `forecast` and `forest` rows including
`forest inventory voi`) are omitted from discovery and refuse `FFOREST-REF-322` (exit 2) via the
generated `LOCKED_ABOVE_CEILING` table. Full M1 discovery, async job execution and top-level
explanation by typed ID remain open.

### Forest inputs and persistence

The Sim adapter reads a sealed `forest/landbase.lb1` with `forest/landbase_id.txt`, the stored world
or `forest/world.json`, and `forest/stands/<id>.json` at the exact cut and growth-year boundary.
For single-list projections the stand supplies its class, opening metadata, calendar, horizon, climate, member,
validity, rates, counterfactual support and survival assumptions. Regime compilation selects every
supplied stand whose class key matches exactly, in stand order. Every member must match the selected
cut. It compiles and serializes all members before publishing any column, and preflights existing
column destinations for conflicts. A multi-stand reply contains individual `payload.columns` with
production, horizons, validity and obligations; a single member retains the single-column shape.
The aggregate validity share counts compiled stand boundaries and is not GIS-area-weighted.
Supply exactly one of `trees` or `cruise`. The latter assigns an active CruisePlot record
in that cut to this stand by `record` digest. An explicit P-8 `tally` must match the stored
TallyRef and design point count. Otherwise the adapter loads the points by the active
record's TallyRef before hashing the opening. Both forms give the same column identity.
Missing retained points refuse 217. Invalid or mismatched points refuse 218.
At least one point must have been visited. R1 uses
measured heights, zero cruiser bias and diameter error, and one natural `cohort_year`
no later than the opening year. The operator supplies the stand assignment and cohort.
R1 performs no posterior update. Inventory and saved production retain the record, tally digest,
design, assumptions and counts. Ownership refuses duplicate record assignments.
Inventory shows per-stand densities and volume. Ownership enumerates the sealed
LB-1 stand areas, lists absent openings and rejects mixed cuts or shared positive
stand faces (218). With no supplied opening it returns 217. Each supplied row
includes the GIS area, projection bound and evidence class. `target.ownership`
reports the landbase, cut time, mapped area, sum of bounds, covered and missing
area in cm² and nominal mapped acres. Its `measurements` are null on partial
coverage. A visited empty stand contributes its full area and zero trees.

For a stand-only Sim posterior, `forest inventory show` accepts a separate
document with `world`, `stand`, `cut`, `posterior` and optional `projection` settings. Select either a
single `record` or a nonempty `records` array in journal order. Every selected
record must be an active CruisePlot with a retained, digest-verified tally in
the selected journal cut. The supplied FMT-MEAS-1 text must have a complete,
unstressed row matching every design. It applies only to this Sim calculation. The prior pairs each of
64 strictly ordered coherent world draws with eight supplied tree lists.
The stand and model refer to the same landbase and as-of time. The site
index remains unknown. No sampled list enters the evidence journal.

Only the first update receives prior particles. Each later update carries
forward the previous lists, weights, cut and ordered observation digests.
Duplicate content refuses the whole read, even under distinct record IDs.
No growth is inferred between observations. The array form reports the
record, tally, observation cut, mean effective sample size before resampling
and number of draws resampled at each step in `posterior.observations`.
The top-level sample sizes and resampling count describe the final step.
`evidence_cut` identifies the verified journal prefix. The separate
`belief.cut` and `posterior.observation_cut` identify the set of observations
by content. The journal and step history preserve their order. A corrected
observation can change weights without changing the
physical projection digest. The envelope reports the model spec, frozen
set and effective sample size before resampling. Each `value` is the mean
across equally weighted draws using conditional particle weights. Quantiles
are marginal for each quantity and each product. No ownership aggregation,
valuation or single-list projection consumes these means.

### Conditional inventory through a supplied Sim regime

`forest growth project` accepts this same posterior document with explicit `projection` settings:
`meta`, `calendar`, `class_key`, `climate_class`, `member`,
`supports_counterfactual_covariates`, `rates`, `validity` and `survival`, using the supplied-opening
field types. The command requires the document's exact journal cut, cubic currency, a 1–200 year
horizon, and metadata at that cut on the calendar's opening boundary. The metadata's site claim
must match the prior, and every draw's diameter-growth member must match the supplied member.
These are common assumed Sim growth rates; draw parameter vectors are not interpreted as fitted
growth laws. Inventory and valuation reads continue to accept documents without these settings.

The read replays the same retained cruise sequence, then projects every original `(r, particle)`
tree list through the regime before reduction. It preserves conditional weights, including zero
mass paths for inspection. Each particle returns terminal quantities, cumulative removals, production,
column and state references, validity, events, unpriced cash quantities, obligations and balanced
step witnesses. Production is terminal stock plus committed removals exactly once. The common
assumptions, opening inventory, work charges and a content-derived receipt digest are included.
`production` contains equally weighted-world means and marginal 5th, 50th and 95th percentiles
computed from complete path totals; product percentiles must not be added to obtain a total.

The envelope validity share counts compiled particle boundaries, including zero-mass paths; it is
neither posterior probability nor GIS area. All paths must succeed before any result is returned.
Work is bounded at 102,400 stand-years and 2,000,000 solver units for this command; cancellation or
exhaustion exits 4 without a partial projection. Projection is read-only and stores no columns or
new evidence. It preserves the six false no-claim flags and does not enable another milestone.

The read-only `sim_posterior_value` helper used by the `forest_stand` example
passes the complete conditional inventory from this same calculation into
`stand_cash::value_posterior`. It requires one named Sim stand and quotes for
all supported products. The response preserves the cut, belief, assumptions,
volume report and no-claim flags alongside the per-acre mark.

`sim_posterior_pair` compiles two distinct retained cubic regimes using one
replay of the named stand, one horizon, one card set and the same projection
assumptions. Each regime has the single-projection work limits. Validity
counts boundaries across both. The `forest_stand --compare-posterior`
example passes both typed projections to `stand_cash::compare_posterior`.
It requires closing product quotes in `terminal_stock` and returns the
source envelope, supplied terms and paired results. The read creates no
columns or sale records. Physical projection remains unpriced.

The optional `--check-volume` argument prices a user-supplied immediate
binary measurement of one opening product under that comparison. The
report retains the exact same comparison and adds the checked opening
quantity per path and a `volume_check` summary. Example generation with
`--with-regimes --stocked` changes the two hypothetical opening densities
to 100 and 120 trees per acre. It preserves the growth validity limits.

With `--check-budget CENTS_AC` and two `--check-volume` arguments, the
example reports `volume_plan` and the two opening volumes in argument
order on each path. The two errors are independent conditional on the
opening. Each check is available once with immediate results. The
budget applies to the largest fee on any reachable outcome. The report
includes all eight policies, their expected fees and gains, the decisions
given each observable result, and all affordable maximizers before
rounding. Neither option changes the stored inventory.

The example's `--value` and `--compare-posterior` modes accept
`--cash-reserve CENTS_AC` as a separate analysis. The `cash_reserve`
object reports nominal Sim amounts per acre, with outflows due first
on each date. Saved comparisons show dated balances. Posterior
comparisons retain each positive-mass pair and add weighted shortages
and joint coverage. No balance is booked or written to the store.

For a posterior comparison, put `--cash-reserve CENTS_AC` before one
check or the budgeted pair to get `funded_volume_plan` alongside the
pre-fee cash report. Each outcome gives the total opening cents needed
for either prescription including its checks. An impossible outcome
has null requirements. An `unfunded` outcome rules out that policy.
`minimum_opening_cents` covers at least one choice on every reachable
outcome. The fee cap still applies separately. A single check has no
additional cap. An empty `best_policies` means no policy fits. Gains are
null without a funded comparison to skipping both checks.

`--settlement-feedback SETTLEMENTS.json CENTS_AC` runs that same
analysis twice on the same projections. The example accepts 1–4096
prior Sim observations tagged with the pinned FA revision and USD@v0.
Each unique ID supplies a nonzero signed FA amount and a positive
whole exposure. Pool thinning per acre, planting per tree and carry
per acre-year as expenses, and receipts by product per 100 ft³.
The report compares the aggregate forecast and settlement at that
exposure. Rates round once to cents with ties to even. Only existing,
explicit operating rates can change. Reuse `updated_terms` for a new
comparison. Posterior leaders use the displayed mean paired difference.
The caller chooses the samples. The example authenticates no source
and grants no accounting or calibration authority.

For `--compare-posterior` the same feedback option may precede one
check or a budgeted pair. `survey_change` reports both sets of optimal
purchase rules. Each former winner shows the additional opening cents
needed to keep that purchase while allowing a new treatment choice at
each result. An empty set means no funded policy. The rounded PV leaders
still describe the two prescriptions before buying information.

For a prepared sample use `--settlement-feedback PREPARED.json CENTS_AC
--settlement-source SNAPSHOT.json RULES.json CUTOFF_US` before any checks.
Verify the whole report against the supplied index and require its cutoff
at or before the shared cruise opening. Both rate comparisons reuse the
same matched physical projections. The source mode distinguishes this
replay from caller-selected rows. It does not authenticate the publisher.

Only `vol` includes `by_product`. It has one row per compiler product
in `PRODUCTS` order, including zeros. A row carries `product` and
`value` in ft³/ac. The complete ownership measurement also carries
`total` in ft³ on each product row. Repeating a selector repeats its
measurement without counting the stand twice. The `forest_stand`
example consumes this public inventory read and its evidence cut for
`--inventory-value`. Ownership pricing requires complete coverage.

Each supplied stand includes its opening `belief`. The read-only
`growth project` payload exposes the same unpriced `cash_events` as
`regime explain` for the same projection. The `forest_stand` example's
`--compare-ownership` projects both cubic regimes for every stand at the
inventory cut. It checks each opening against inventory and requires
the two production bases to agree before applying supplied terms.
Each reported column ID identifies the projected result. This read
does not persist columns. Missing coverage, a projection refusal or
an incompatible opening stops the comparison without partial results.

For one annual cap, insert `--settlement-feedback SETTLEMENTS.json`
before `--annual-cap-ft3`. The original property plan stays in
`harvest_plan`. Under `settlement_feedback`, the example repeats the
search using the updated operating rates and the original physical
constraints. The rate effect holds the old assignment fixed. The
replanning gain compares both assignments at the new rates. Both
are differences of rounded property PVs in cents. An infeasible set
gives a null effect. This mode makes no property funding assumption.

With `--annual-cap-ft3 N`, `harvest_plan` selects one of the two projections
per stand and enforces the shared limit at each annual boundary. Repeat
`--flow-ft3 YEAR PRODUCT MIN MAX` for additional product-specific bands.
Bounds are inclusive whole cubic feet. Year zero is the opening.
The report retains both uniform valuations and feasibility checks, the
unconstrained upper bound and flow checks, and the chosen columns and
checked flows when feasible. A limit error withholds the schedule.
Price sweeps and fixed-price scheduling are separate modes.

`--capacity-range-ft3 LOW HIGH` returns inclusive whole-ft³ intervals in
increasing order. Each entry retains the selected stands, column IDs and
ownership value or an explicit gap for an infeasible interval. The full
schedule at HIGH remains in `harvest_plan`.

With a fixed annual limit, insert one or more `--capacity-offer FT3 UPFRONT_CENTS`
after any flows and before `--property-funding FILE`. The funded report
adds `capacity_offers` with the free base first and upgrades ordered by
fee then limit. Each funded alternative gives net PV, minimum cash needed
after payment and a gain only if the base is feasible. A fee that would
break the reserve gives `below_floor_after_fee`. A failed schedule gives
`no_funded_schedule`. The selected alternative carries its stand choices
and post-fee cash or is null if all choices fail. Settlement feedback
reruns the same menu. The base plan, opening sweep and held-plan diagnostics
remain at the declared annual limit. These read-only estimates buy nothing.

When both offers and settlement feedback are present, the separate
`settlement_feedback.capacity_commitment` holds the original choice
of capacity and fee fixed. It is null without an initial funded choice.
The `held` schedule shows the impact of revised rates. The `replanned`
schedule uses the same paid offer or is null if no schedule works.
Report a forced repair separately from an optional change or a retained
schedule. Flexibility value compares the best revised menu outcome with
the best schedule at the locked offer, when both exist.

With offers and `--opening-range-cents`, add `capacity_offers.opening_range`
to each funded report. Its inclusive intervals show the selected capacity,
one-time fee, required opening including the fee, net PV and assignments.
A null selection indicates infeasibility. The single commitment comparison
continues to use the funding file's opening cash.

After the two regime IDs, `--price-range` varies the harvest price,
`--stock-price-range` varies the closing price and `--shared-price-range`
applies one price to both. Each takes a product and inclusive lower and
upper quotes in cents per CCF. The optional `price_range`,
`stock_price_range` or `shared_price_range` reports A minus B in cents for
the entire property at both ends of every band. The main comparison
retains the supplied quotes. Saved stand `--value` bands stay per acre.

For complete coverage, `value` is the sum of rate times stand area divided by
mapped area. `total` divides the same sum by the registered cm² per acre.
Quantities keep request order and carry both units. Areas and bounds add
exactly. The weighted display uses compensated binary64 arithmetic in stand
order. Represented trees may be fractional. This read makes no joint posterior,
legal area or calibrated claim.
Projection and compilation share a single-realization compiler. Product balances are in ft3/ac.
The persisted COL digest covers the world, opening digest, compiler column, step witnesses
and production summary. Each new witness includes the signed storage adjustment. K1 production
counts terminal standing stock once and adds removals across the horizon. The summary carries
the comparison basis, six product rows and the envelope reference. An optional stand field
`production_cards` maps GreenTons or BiomassCarbonStock to FMT-CONVCARD-1 content references
in the units registry. A missing selection leaves the cubic result and reports
`conversion_cards_required`. Explicit selections require unique IDs and full support for
every nonzero product. Invalid selections fail before persistence. A successful conversion
adds `production.converted` with its unit, coordinate definitions, scale, bound cards and
per-product totals. Explanation verifies the digest and requested world without consulting
the current cards or stand. A missing historical summary returns null.

Columns with a final harvest or a planting batch include `rotation` in the digest. Projection,
compilation and explanation return the same cut summaries and age-one planting records.
A harvest's removed trees per acre equal opening minus stored residual. Its `packing_tpa`
measures residual minus requested target and must not be charged again. For planting, stored
stock equals the dose less establishment loss plus packing. Date and step references bind
entries to the triggered actions. Historical columns and short runs lacking these records
return null. The reports carry no authority to market a harvest or assert legal discharge.

Explanation also exposes the saved regime ID, validity and unpriced cash events. For a
production column it verifies the inner compiler digest and agreement with the saved
opening, world, draw, horizon and currency. A rehashed wrapper alone cannot substitute
different activities. Explanation verifies every saved step digest, the sequence of
closing and opening balances and each step's volume conservation. It recomputes
the cubic summary from those balances before returning a production column.
The read-only `forest_stand --value` example reads two explanations
from the same Sim basis. It accepts explicit terms and reports both ledgers, DCF records
and the signed difference in per-acre cents. Optional `--price-range PRODUCT LOW_CENTS HIGH_CENTS`
before the column IDs adds inclusive quote bands, preserving the original ledgers.
Invalid or incomplete ranges return no report. No store format or verb unlock changes.

Supply either `terminal_cents_per_acre` for both column IDs or `terminal_stock`.
The latter requires `non_timber_cents_per_acre` and `cents_per_ccf` for every
product with standing volume. It uses only the final closing vector for each
column. Output shows each amount under `terminal_stock.columns` and the resolved
marks under `terms`. The ledger prices only removals at the top-level quotes.
Use `--stock-price-range PRODUCT LOW_CENTS HIGH_CENTS` with `terminal_stock`
to vary only a closing quote. With `--shared-price-range`, the selected
product must have an explicit quote in both schedules, even when the
volume is zero. All three options preserve the base values.

The standalone `episode_value` example takes a mode and a positive whole-cent
price per tonne. It runs the gym's synthetic guarded harvest and hold policies
and prints canonical JSON. Only the CLI reads the arguments. Missing payment
or an outstanding planting duty withholds the guarded difference. Malformed
input exits 2 with empty stdout. The example never opens a store. In `--impact` mode
the same measured harvest supplies the extra green tonnes for each §19.7 price response.
Each positive whole-cent quote settles the two measured invoices on the supplied schedule.
A zero quote gives `no_positive_quote` and a null comparison.

`--bid-floor BASE BASKET BPS MIN_GAIN FIRST:SECOND ...` takes the same base
and basket, a rate from 0 to 10,000 annual basis points, a positive u64
gain in whole-property cents and one to eight distinct ordered pairs of
payment days (1–730 or `open`). It searches positive u32 cents per tonne
for each schedule using the lower compliant paired difference, including
the ending forest. Equality meets the gain. The maximum required delivered
rate must survive all five §19.7 responses after HalfEven rounding. It
replays the proposed bid, the minimum and its predecessor across the entire
grid. The grid retains the original member and schedule order, paired
digests, invoices, payments and all misses. An unpaid invoice withholds
the joint price. An unreachable gain or market rate retains the relevant
price ceiling replay. Neither case discards the other schedules. This is
a deterministic supplied comparison without statistical or sealed admission.

In `--clear` mode the two asks span zero to the actual commercial cut. The two bids
span zero to the supplied mill tonnage. These linear curves are nondecreasing and
nonincreasing respectively. A single truck shift limits the domain. Output retains
the exact green tonnes and USD/tonne fractions alongside the world condition and
`calibration: none`. The example exports the quantity to green kilograms and the
contract rate to cents per tonne using HalfEven. A positive capacity bound replays
both price endpoints from the original cut. A zero shipment leaves the cut in custody
with no sale price or invoices. Only accepted deliveries enter measured invoicing.
Each invoice rounds separately. The two dates refer to the original lot order.
An incomplete comparison leaves `ranking_reversal` null. This supplied scenario
has no additional freight costs, dispatch authority or market calibration.

With `--mills`, `--receipt-pv` after the bids adds a second set of cases
that maximizes the present value of net receipts on the supplied dates.
The original nominal cases and bid digest are unchanged. All payments
need a day from 1 through 730. Optional `--debtors` follows this flag,
with up to three mills sharing nominal exposure ceilings. Without it
up to five outlets can compete. `--capture` remains a separate mode.
Each closure reruns physical allocation and measured settlement. Compare
unrounded annual ACT/365 fixed values using outward bounds. For equal
values prefer tonnes at higher nominal netbacks, then earlier mill names.
An unresolved order stops the comparison. The receipt gain bounds use
the net difference in replayed payments by date, excluding prior collections.
The guarded decision still requires complete operating and terminal value.

`--mills --funds OPENING_CENTS FLOOR_CENTS` replays the operating cash
lines from each of the two guarded arms with `dated_property_cash`.
Inputs are nonnegative whole-property USD cents. The owner inputs are
separate from the bid terms ID. Costs precede receipts at the same
instant. Neither terminal marks nor old buyer payments fund these arms.
`comparison.funding.funded_choice` returns the guarded winner only if its
minimum headroom is nonnegative. Otherwise it is null. This comparison
leaves physical allocation, buyer limits and the value ranking unchanged.

`--full-cut` includes the dated comparison and requires `--debtors`.
Each `full_cut.cases` entry uses the same closure and shift. Only whole
cuts qualify. `minimum_collection` minimizes total additional day-zero
principal and then maximizes discounted receipts. `highest_pv` reverses
these priorities. Remaining ties use nominal netback order and mill name.
Both plans show the required cents by debtor. Prior receipts move forward
at most once. Held funds keep their supplied release date. Neither enters
the new sale's score. Status is `feasible_now` or `needs_prior_collection`
according to the minimum. Both plans are null for `physical_shortfall`
or `buyer_limit`. All scenarios are read-only Sim comparisons.

`first_harvest` uses the smallest total additional day-zero principal
for which a complete sale gives a strictly positive guarded lower bound.
Within that budget the plan maximizes dated receipts. No win means null.
`one_cent_below` shows the next lower budget and its best plan if feasible.
The budget constrains the sum of extra collections. Each debtor can only
release its own room. The search relies on fixed expenses, forest and
delivery dates across complete sales. The paired scorer tests each choice.

In `--fleet` mode, the example shares one assumed day of whole-trip capacity
across both lots in ingress order. `haul` reports green tonnes, the truck
schedule and capacity digest, ingress and custody digests, and on-hand cut
cohorts. A split consumes only the quantity accepted for delivery. Only
delivered quantities generate invoices. Payment days refer to the original
lot positions. `comparison` uses the schedule valuation with unchanged costs.
Unvalued unsold wood withholds the guarded difference. The truck count for
full delivery is null if no complete trip fits. There is no dispatch authority.

An optional `--return DAY TRUCKS QUEUE_MINUTES PAID_DAY` on `--fleet`
adds a shift on day 2 through 729. Each shift uses its own whole trips.
The second draws from the first closing stock in original lot order.
Custody must extend the first snapshot and preserve the cut and all prior
exits. Both shifts invoice against that final custody at actual delivery,
due 60 days later. The return payment is `open` or an absolute day from
delivery through 730. It applies only to return invoices. The two-shift
result reports cumulative quantities in `haul` and individual balances
in `haul.shifts`. By default the wood retains its value. Costs stay fixed.

Append `--pine-degrade` to the return arguments to project the first
shift's remaining lots at pickup with the assumed §17.6 Southern pine
rules. The original cut determines age and season, including after a
split. This Sim fixture has one cut and one product. Each lot must have
one cohort and all valuations must agree. `comparison.cents_per_tonne`
retains the base quote. Only return invoices use the projected quote,
rounded once to whole cents per green tonne with ties to even.

`haul.shifts[1].degradation` reports the status, exact factor, unit
price, rounding and per-lot projections with rule and report digests.
An empty balance yields `no_stock`. The fixture has no salvage product.
For `missing_salvage_product` or `expired`, the return quote is null,
`eligible_tonnes` is zero and the entire capacity goes unused. Unsold
wood stays in custody with no new invoice or assigned terminal value.

Cut, assimilation, check and compile can write. With a fixed clock and head, assimilation previews
the same ordered record IDs and cut as a commit. The clock must advance past the selected cut
(110/exit 2). Prior validation and append use the same expected journal head. Each batch element
receives the single-item projection and oracle guards (706 and 709/exit 3).

Sim assimilation accepts a canonical array of points as `CruisePlot.tally`, including
in a replacement. It validates the design, point count and tally, then uses the ordinary
digest-only FMT-BELIEF-1 event. A commit publishes immutable canonical P-8 bytes to
`forest/tallies/<plain BLAKE3>.json` before journal append. A preview checks conflicts
without writing. A losing writer may leave unreferenced bytes. Only an active record in
the selected cut can supply a stand. Digest-only submissions still require no local tally.

Assimilation also accepts a canonical object with exactly `kind` equal to `Supersede`,
`replacement` holding one ordinary evidence item and `supersedes` holding a record digest.
The new Custom(501) record cites that committed growth record and stores only the replacement
body. Ordinary items and corrections share a single ordered batch. An absent growth target
refuses with 217/exit 6. A stale cut, an already superseded target or two corrections of
the same record refuse with 238/exit 6. No earlier record or body changes.

A cut file is usable only if it can be reconstructed from CELL-EVID. At the inclusive cut time
each visible Custom(501) body must resolve in CAS and decode as canonical FMT-BELIEF-1 Evidence.
The cut reports distinct `verified_event_bodies` separately from `event_count`. The latter includes
each record even when bytes repeat. Linked field payloads are outside this check.
A failed writer may leave unreferenced input bytes. The journal append does not
regenerate an ensemble or measure effective sample size. A sealed family member exposes only its
digest and sealed flag. Missing or malformed disclosure flags refuse the entire response.

## Refusals

110/exit 2 covers malformed commands, arguments, identifiers and missing binding. 217/exit 6
covers an absent requested CAS root or absent Sim/Replay metadata. 218/exit 8 covers malformed
retained bytes, missing retained children/citations, unsafe paths and inconsistent stored worlds.
308/exit 7 covers selected-world mismatch or implicit Real selection. Backend catalogue refusals
and exits are preserved. Resource limits exit 4, unavailable I/O exits 5, and stdout write failure
exits 5. Exit 1 is never emitted.

## No claims

Byte integrity does not establish semantic admission, authority, witness verification, complete
published history, calibrated forecasts or a completed milestone. The CLI has no session registry,
grants, FMT-ENV-1 action receipts, MCP server or M1 robot-docs command. A printed
anchor is a vector of inspected committed heads; it does not supply a witness or transaction
covering concurrent updates to every cell.

## Stack, lifts and analogues

The adapter uses fforest-core for canonical DTOs/identifiers/refusals/TOML registry reads,
fforest-claim for K0 claim/unit/conversion read semantics and NoClaimFlags, fforest-growth for K0/K1
card/law/ask/inventory/fit/growth semantics, fforest-market for K2/K3 regime legality/admission/search
semantics, fforest-landbase for K0 landbase bindings, and fforest-ledger for storage/CELL-EVID/CAS
operations. All parser and generation code is dependency-free Rust. Generated bytes
are checked against their authoritative inputs; no embedded path or clock affects generation.

## Verbs and gates

Available leaves (57/59 M0 verbs; 77 rows registered including 18 locked M1/M2 `forecast`/`forest` rows):
all ten M0 `ledger` verbs (`fforest ledger head`,
`fforest ledger verify`, `fforest ledger anchor`, `fforest ledger bundle verify`,
`fforest ledger cas get`, `fforest ledger cas verify`, `fforest ledger cert show`,
`fforest ledger replay`, `fforest ledger act digest`, `fforest ledger act commit`), all four M0
`forecast` verbs (`fforest forecast due`, `fforest forecast ledger`, `fforest forecast register`,
`fforest forecast resolve`), all nine M0 `forest` verbs (`fforest forest growth family show`,
`fforest forest growth project`, `fforest forest inventory assimilate`, `fforest forest inventory cut`,
`fforest forest inventory show`, `fforest forest regime check`, `fforest forest regime compile`,
`fforest forest regime explain`, `fforest forest regime treatments`), all six M0 `claim` verbs
(`fforest claim show`, `fforest claim absence`,
`fforest claim refclass list`, `fforest claim refclass show`, `fforest claim support show`,
`fforest claim support check`), all seven M0 `units` verbs (`fforest units show`,
`fforest units time show`, `fforest units calendar show`, `fforest units money show`,
`fforest units money rate show`, `fforest units cards`, `fforest units map`), all twelve M0 `data`
verbs (`fforest data catalog`, `fforest data corpus audit`, `fforest data corpus build`,
`fforest data exchange promote`, `fforest data exchange withdraw`, `fforest data license-check`,
`fforest data mirror`, `fforest data notice`, `fforest data quarantine`, `fforest data resolver list`,
`fforest data resolver snapshot`, `fforest data verify`), and nine M0
read-only `substrate` verbs (`fforest substrate ask list`, `fforest substrate card explain`,
`fforest substrate card show`, `fforest substrate card verify`, `fforest substrate status`,
`fforest substrate scope status`, `fforest substrate crate contract`,
`fforest substrate lift list`, `fforest substrate drift`). Two M0 verbs (`substrate drift record`,
`substrate lift verify`) remain locked (110); the six M1 `forecast` verbs (`fforest forecast lanes`,
`fforest forecast monitor show`, `fforest forecast investigate open`, `fforest forecast investigate show`,
`fforest forecast investigate close`, `fforest forecast score`), the eleven M1 `forest` verbs, and
M2 `forest inventory voi` are locked above ceiling (322). Leaf help supplies the exact syntax.

Integration tests and a parser unit test exercise the public dispatcher, canonical offline
ledger/CAS fixtures, all four complete world identities, transitive damage, stale roots, resource
limits, environment precedence and byte-for-byte store preservation. The top-level
tests/cli_world_environment.py harness checks three invalid-UTF-8 environment cases through the
actual binary, keeping process launch outside the product crate. Generator tests check
deterministic output and refusal to advertise unsupported protocols. Run cargo test -j 2 -p fforest-cli,
cargo test -j 2 -p xtask gen::tests, and cargo run -p xtask -- check-generated.
These checks do not claim closure of every BD-070/301 acceptance criterion or GATE-PARITY-01.

### Typed-ID explain engine (`BD-811`)

Layer-U `explain` resolves refusal codes (`FFOREST-REF-nnn` / `nnn`), typed IDs loaded dynamically
from `registries/ids.toml` with `>= 12`-hex abbreviation expansion, `CertRef` plan-cert-only guard,
milestone ceiling masking (`322`), and `DecodedId` replies for prefixed IDs without an explain verb.
Exercised via `fforest-cli --lib explain::tests`, `explain_probe`, and `e2e/explain.sh`.

### Teaching refusal renderer and async jobs (`BD-304`, `BD-810`)

Layer-U `refusal_render` renders structured refusal envelopes with runtime-held ID binding
(`INV-AUTH-8`), milestone-ceiling masking of locked commands, alias and `FFOREST_*` env-var stderr
hints, and untrusted-text confinement (`ADR-FIELD-02`). Verified via `refusal_render::tests`,
`refusal_snapshots` (11 golden snapshots), `refusal_render_probe`, and `e2e/refusals.sh`.

Layer-U `jobs` implements append-only NDJSON async job tracking (`--wait`, `--async`, list/status/
result/cancel), BLAKE3-verified CAS envelope replay (`FFOREST-REF-218` on tamper), 1 s stderr
progress heartbeats, sealer deadline-only timing non-disclosure, and checkpoint resume without
re-spend or re-send. Exercised via `jobs::tests`, `jobs_probe`, and `e2e/jobs.sh`.

### FMT-ENV-1 execution envelope (`BD-303`)

Layer-U `envelope` implements the §11.4 / §29.6 21-key `FMT-ENV-1` envelope with compile-time
constant `false` `NoClaimFlags` (`G-ENV-1`, `FFOREST-REF-233` quarantine on tampered true flag),
claim-only `Data` (`INV-ENV-2`), composed `Epistemic` (`EpistemicFold` + `DataLaneProvenance`),
`Page`/`Cursor`/`Omitted`, `CeilingGuard`, `wrap_p8`, TTY disclaimer rendering, and `GATE-ENV-01`
validation. Exercised via `envelope::tests`, `envelope_provenance`, `envelope_probe`, and
`e2e/envelope.sh`.

### Registry-templated `next_actions`, untrusted confinement, and dry-run/confirm discipline (`BD-305`, `BD-306`)

Layer-U `next_actions` renders typed-only suggestions (`TypedValue`, compile-fail rejecting raw
`String`) strictly from published `FMT-VERBS-1` templates with §28.11 clearance redaction (dropping
any unreadable action whole) and `--actionable` filtering (`ADR-SURF-04`). Layer-U `untrusted`
confines imported `Untrusted<String>` under `x-fforest-untrusted` stripped of C0/DEL/C1/bidi
controls and capped at 4,096 UTF-8 bytes on a char boundary, records raw and stripped digests in
`.fforest/untrusted_digests`, and refuses `FFOREST-REF-323` (exit 7) before handler execution when
imported text reaches argv (`INV-AUTH-8`, `ADR-FIELD-02`).

Layer-U `occurrence` and `dispatch` define `OccurrenceStore` + `FixtureOccurrenceStore` and a
process-argv-only (`&[OsString]`) dispatcher enforcing side-effect-free `--dry-run`, `--confirm`
plan invalidation (`FFOREST-REF-214`, exit 6, `Data::Plan(PlanInvalidated)` with `stale_refs ==
changed` and fresh dry-run suggestion), idempotent exact retries exiting `9` exclusively while
`EffectState::Unknown`, and changed-intent amendment in `Prepared` vs `FFOREST-REF-314` (exit 6)
from `Reserved` onward (`INV-SURF-6`). `data corpus build` exposes derived `--dry-run` through
`fforest-ingest` without writing manifest output or staging bytes when `--dry-run` is set.
Exercised via `next_actions::tests`, `untrusted::tests`, `occurrence::tests`, `dispatch::tests`,
`untrusted_probe`, `dry_run_probe`, `e2e/untrusted.sh`, and `e2e/dry_run.sh`.

### Provenance why and trace walker (`BD-311`)

Layer-U `claim_why` implements the shared lazy provenance DAG walker backing `claim why` and
`claim trace`: typed `C-<hex>` prefix resolution refusing wrong-kind IDs and absent IDs with
`FFOREST-REF-110` (exit 2, `brief stand` discovery fix on absent IDs), root world (`114`) and
clearance (`216`) guards, confidentiality-redacted ancestor truncation (`redacted: true`, parents
unwalked), wide >64-input `cas_edges` expansion, NL-2 weakest-input analysis ignoring `Audit`
edges, cheapest-move `next_actions` selection rendered strictly through `BD-305`, and budgeted
cursor pagination (`Data::Why`, `Data::Trace`). Exercised via `claim_why::tests`,
`claim_why_probe`, and `e2e/claim_why.sh`.

### Orientation surface and world binding (`BD-307`)

Layer-U `world` implements explicit world-binding resolution (`--world` > `FFOREST_WORLD` >
`FFOREST_SESSION`), refusing implicit `Real` bindings and disallowed world kinds with
`FFOREST-REF-308` (exit 7, `world show` fix) and unbound domain verbs with `FFOREST-REF-110`
(exit 2, `world list` fix), plus `WorldCatalogue` and paginated `world list` / `world show`.
Layer-U `orientation` implements bare invocation / `triage` (byte-identical, 1 s per-slice
deadline emitting `SliceState::Timeout`, `triage_slice_timeout` warning, `triage --focus <slice>`
next action, `status: degraded`, exit 4), `next` (canonical slice order and `--actionable`
filtering), and milestone-masked `capabilities` (omitting locked names while advertising
`FFOREST-REF-322` with `capabilities --json` fix). Exercised via `world::tests`,
`orientation::tests`, `orientation_probe`, and `e2e/orientation.sh`.

### Deterministic byte-budgeted briefs (`BD-310`)

Layer-U `brief` implements the six M1 `FMT-BRIEF-1` brief leaves (`stand`, `tract`, `basket`,
`portfolio`, `plan`, `sale`; `company` locked at `M4` refusing `FFOREST-REF-322` with
`capabilities --json` fix): strict `--budget-bytes` enforcement refusing `--budget-tokens` with
`FFOREST-REF-110`, wrong-kind subject ID refusal naming supplied and expected ID kinds with
`fix_cmd = null`, fixed 5-section class order (`claims`, `obligations`, `market`, `decisions`,
`next_actions`) sorted by minimum `FlipMargin` then canonical digest, greedy byte-budget clipping
recording `omitted` sections and drilldown `next_actions`, `FMT-BRIEF-1` CAS storage, and
re-authorized `--since` delta emission falling back to a full brief with `brief_base_unavailable`
warning whenever the base is absent or clearance-revoked (`ADR-SURF-05`, `OPEN-SURF-2`,
`INV-SURF-7`). Exercised via `brief::tests`, `brief_probe`, and `e2e/brief.sh`.

### Installation health diagnostics (`BD-309`)

Layer-U `doctor` implements the read-only 10-component installation health aggregator (`sealer`,
`separation`, `real`, `fa_bridge`, `mcp_sidecar`, `mirrors`, `pins`, `registries`,
`clock_anchor`, `rider`): fail-closed sealer and separation probes, `KILL-GYM-SEAL` and
ledger-scanned `KILL-GEO-1` fallback notices, single-source `DOCTOR_VOCABULARY` shared with
`robot-docs examples` and golden `tests/golden/doctor/vocabulary.ndjson`, `OPEN-SUB-RIDER` default
`pending` handling, unknown `--component` `FFOREST-REF-110` (exit 2) with edit-distance-1 repair
suggestions, and verified zero-write read-only execution. Exercised via `doctor::tests`,
`doctor_probe`, and `e2e/doctor.sh`.

### Self-describing documentation surface (`BD-308`)

Layer-U `robot_docs` renders all eight §29.5 `robot-docs` topics (`guide`, `schema`, `exit-codes`,
`refusals`, `flags`, `ceiling`, `autonomy`, `examples`) directly from registries, extracted
`schema_fences.txt`, and `DOCTOR_VOCABULARY` into validated `FMT-ENV-1` `Data::Doc` envelopes.
The `< 80`-line `guide` template is registered in `registries/noclaim_allowlist.toml` and linted
through `G-NOCLAIM-1` (`FFOREST-REF-491`); `schema` refuses unknown targets (`110/2` with
edit-distance-1 hint) and locked higher-milestone verbs (`322/2` without echoing the locked name).
All eight M1 `robot-docs` rows are registered in `registries/verbs.toml` (locked above M0 ceiling
via `placement.toml` / `LOCKED_ABOVE_CEILING` and projected as MCP resources under `core`).
Exercised via `robot_docs::tests`, `robot_docs_probe`, `xtask::gen::schema_fences::tests`, and
`e2e/robot_docs.sh`.

### Claim-ceiling registry loader and `G-CEIL-1` render guard (`BD-315`)

Layer-U `ceiling` decodes the generated `registries/claim_ceiling.toml` (§40.1 / §40.7) via the
§30.6 closed TOML subset (`FFOREST-REF-527` outside subset, `FFOREST-REF-218` exit 8 on duplicate
keys, invalid milestones, or invalid `requires` invariants), lists `Requires` rows by `GateId`
for closure projection, loads imported `CELL-EVID` `GateMeasurementRecord`s strictly at or below
the report anchor's `CELL-EVID` sequence via `fforest-ledger` (zero dependency on `fforest-verify`),
and enforces `G-CEIL-1` (`FFOREST-REF-492`, exit 3, `fix_cmd = robot-docs ceiling`) on missing
rows, `Denied`, missing/non-`Pass`/future-milestone gate records, wrong scope (exact match only),
and `fs1-value-nipf` presented as `robust-class-headroom` even after `GATE-VALUE-01` Pass, feeding
`ceiling_allows` into `EpistemicFold`. Exercised via `ceiling::tests`, `claim_ceiling_probe`,
`xtask::gen::claim_ceiling::tests`, and `e2e/claim_ceiling.sh`.

## Split or retirement

No split planned through M4 (§31.4).
