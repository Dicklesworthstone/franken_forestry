# fforest-growth contract

Status: partial implementation (§0.4), exact-input inventory, packed stands with slack/rebuild and v1 binary codec, FS-04/FS-05 fit-contract types, K0 flat growth-card DTOs, 14-axis mechanism-flux families and staged guarded stepping, supplied member advancement, physical harvests and age-one establishment (BD-150/151/155/164/181 partial), with INV-GROW-2 (701) and INV-GROW-4 (700/702) guards.
Version: inventory-transition-v1 local audit records; WorldTreeSlab v1 codec (`B3D-WP-05a-06`). Determinism: `BitwisePortable` (`lift::det`, `lift::hash`, `lift::philox`), exact bounded fractions, canonical cell/booking ordering and exact interpretation of finite IEEE-754 witness inputs.

## Purpose, layer, closure and unlock

Owns (§31.4 atlas): growth families, belief, card reader; modules state, families, inventory,
regen, fit and cards. Layer: K1 forest/hazard (§31.5). Closure: main. Unlocked at M0.
The implemented inventory and state slices depend only on fforest-core and std. They perform
no I/O, clock access, source authentication, randomness or ledger writes.

## Ownership and exclusions

Inventory implements a pure biological-capital roll-forward over explicit admitted stocks
and flows. State validates numerical per-product StepWitness conservation independently of
the exact inventory identity. The caller supplies biological quantities; the crate does not
invent coefficients or estimate growth.

Calibrated growth families, regeneration models, fitting, response
cards, assimilation, evidence-ledger integration and model-output quantization remain pending.
The cards boundary is still planned. This slice does not close BD-150/159/164/165.

### Stand tree lists (BD-150, ADR-GROW-12)

WorldTreeSlab takes an explicit roster keyed by realization, particle and StandId.
It stores records in nine fixed-width columns (27 bytes of payload per tree) with
u32 CSR offsets. StandView borrows one list. Its density calculation returns TPA,
basal area in ft²/ac (π/576 × DBH² × TPA for DBH in inches) and basal area of
strictly larger trees for each record. Empty listed stands are distinguishable from
absent lists. Heights use feet. Callers own stand identity, measurement protocol,
species and defect/damage cards, and all source validation.

Construction and add_records canonicalize lists and IDs. Staged cohort additions
merge in one second-buffer rebuild and swap only on success. The slab refuses duplicate
lists or IDs, absent destinations, invalid crown percentages, negative or nonfinite
tree measurements and u32 record-count overflow. Origin packs a 14-bit cohort and
a planted, natural or ingrowth tag. The local FFOREST-GROWTH-TREE-SLAB-1 digest
binds the roster, IDs and all packed record fields independently of insertion order.
This slice has no biological coefficients, per-stand slack optimization, calibrated
ingrowth timing or checkpoint format. It does not close BD-150.

### Stand competition and supplied species equations (partial BD-169)

The families module accepts caller-supplied, site-conditioned coefficients for each
live species. After a boundary cut, the annual cycle can bind the same model to the residual
stand. Log five-year inside-bark DDS and log annual mortality hazard each have their own
coefficients on log DBH (in), DBH², log crown fraction, relative height, stand BA and BA of
strictly larger trees (ft²/ac). Relative height uses the mean height of the 40 largest trees/ac
or all available trees. Cohorts tied at the cutoff share selection in proportion to their TPA.
Every species contributes to competition. Zero-density records keep their geometry.

Five-year height gain is the difference on the supplied Wykoff curve evaluated at opening
and projected DBH. The projection compounds the annual hazard directly for the requested
duration, preserving annual survivors when five-year mortality rounds to one. Each live
record requires a species row and must fall inside its supplied opening DBH and stand BA
ranges. Undefined selected predictors and unrepresentable increments refuse the binding.
The caller selects the site and folds its fixed covariates into the intercepts. The forest_cycle
example uses illustrative coefficients. FIA fitting, source/validity certification,
natural ingrowth, and calibrated biological claims remain open.

### Five-year member projections (ADR-GROW-07, BD-155)

BoundFiveYearTerms binds complete per-record inputs to one MemberId, WorldKind,
LandbaseId, growth calendar and opening time, list key and opening record digest.
Inputs are five-year inside-bark squared diameter growth in square inches, a
dimensionless inside/outside bark ratio, height increment in feet and five-year
mortality probability. The supplying member evaluates these after applicable
boundary treatments. The binding validates the roster, ranges and finite values.
The caller owns member/source admission and the site's actual growth-year dates.

A projection for Δt whole years uses τ = Δt/5, adds τ times the five-year
inside-bark diameter increment divided by bark ratio to outside-bark DBH, adds
τ times the height increment, and compounds survival over τ. Stable logarithmic
and increment forms preserve small losses and small diameter increments. The
full five-year endpoint needs no partial law. Requests for 1–4 years require
CompoundSurvivalLinearIncrements (PartialCycleUndeclared, plan refusal 702).
Inputs bound to another context or stale opening are rejected. Returned f64
values are physical estimates conditional on the supplied terms. Each new annual
opening needs freshly evaluated terms, including its density and competition.
Read-only projection does not insert ingrowth. BoundFiveYearTerms::advance computes its own
projection, stages f32 diameter, height and surviving-TPA storage, and commits the affected
list only after validating the complete replacement. It takes the caller's explicit closing
ForestTime and returns a closing context; growth-year dates are never inferred as 365-day spans.
Storage changes are reported separately from biological growth and mortality. Posting
volumes still requires an independent product witness and inventory reconciliation.
StandStepSummary reports opening, mortality and closing expected tree density (trees/ac),
and opening, gross growth, mortality and closing outside-bark basal area (ft²/ac).
Summation follows canonical record order with compensated accumulation. Growth applies
to opening TPA; mortality uses the projected DBH after growth. Each flow is computed
directly; closing balances opening + gross growth − mortality to floating-point
precision. Basal area measures stem cross-sectional area at breast height. Estimating
merchantable timber volume requires height, taper and product rules.

Run `cargo run -p fforest-growth --example stand_projection` for a synthetic one-year
stand projection with both TPA and basal-area flows. FVS-SN fitting, parity, volume
equations and gate completion remain pending.

### Budgeted stand projection batches (§12.4, §30.8, BD-041)

`projection_batch::project_batch` evaluates supplied `BoundFiveYearTerms` for distinct tree lists with one shared
`KernelCtl` work meter. It orders requests by the full (realization, particle, stand) key, rejects duplicate lists
and requires every opening `StepContext.from` to equal the caller's logical `now`. Invalid year counts are rejected
before biological work. Each admitted stand spends its requested 1–5 growth years before calling the existing
projection; solver iterations remain unused. Bound contexts, unchanged opening digests and declared partial-cycle
laws retain the original projection checks and errors.

Only the complete canonical vector is returned. A later projection error, exhausted shared budget or cancellation
discards all staged outputs, and the borrowed slab is never changed. Cancellation is polled at admission, before
each stand and immediately before publication, including an empty batch. One stand call is not interrupted between
tree records. Stop step counts denote charged stand requests; the work allowance bounds logical stand-years, not
elapsed time or memory. Success reports actual determinism, charged stand-years and remaining allowance.

The existing projection uses native square-root and transcendental functions. This adapter therefore admits
`DeterministicPerIsa` or weaker requirements and explicitly refuses `Exact` and `BitwisePortable`. It reports the
actual `DeterministicPerIsa` guarantee even when the caller permits `ThreadVariant`, without changing `KernelCtl`.
Terms already identify the member, so the seed is unused. The batch checks opening instants without inferring civil
growth-year dates, merging world contexts into a certificate, advancing slabs or implementing runtime checkpoints.
Portable math and cancellable per-record projection remain future work.

Public types: `StandProjectionRequest`, `ProjectionBatch`, `ProjectionBatchError`,
`PROJECTION_DETERMINISM` and `project_batch`.
`cargo test -p fforest-growth --test projection_batch` covers direct-project equality and known answers, canonical
ordering, aggregate exhaustion, charge-before-projection, stale later opening, duplicate versus distinct
particle/realization keys, logical time, unchanged refusal semantics, all N+2 cancellation polls, truthful
determinism and empty batches. Source review is complete; compilation was tracked by the domain-kernels GitHub Actions job, which was removed
under ADR-SCOPE-05 (owner ruling, 2026-12-02).

### Atomic advancement of multiple stands (ADR-GROW-07, BD-041/150/155)

`projection_batch::advance_batch` applies supplied member terms to multiple live lists with
one shared work meter. It uses the same canonical admission and projection path as `project_batch`,
then the same f32 packing and storage-adjustment arithmetic as single-stand `advance`.
Every requested list advances or the complete slab remains unchanged. The API computes its own
projections from bound terms; caller-edited public projection reports cannot be committed.

Each `StandAdvanceRequest` includes an explicit ending `ForestTime`. All opening instants
must equal `KernelCtl.now`, and each ending must be later than its opening. Different requests
may retain different endings. These checks do not prove that an ending spans the requested
number of site-calendar growth years: the caller resolves each boundary and retains the returned
closing context. No 365-day conversion or shared civil-calendar mapping is inferred.

After projecting and packing each stand, the slab validates every affected opening digest,
complete record roster and stored value. It prepares closing digests in canonical list order
and holds an exclusive borrow until commit. The final cancellation poll occurs after all
validation, allocation and report preparation. A refusal, exhausted budget or cancellation
before that point discards the staged records. Once live writes begin there are no further
polls or fallible operations, so cancellation cannot leave the first stands advanced and the
later stands unchanged. This is atomic at the function boundary; it is not a durable transaction.

Only affected records are staged. Record IDs, offsets, non-growth metadata and neighboring lists
remain unchanged, including zero-density records and listed empty stands. Success returns one
`StandAdvance` per request, with its biological projection, actual stored closing digest,
closing context and explicit f32 storage adjustments. Those adjustments remain separate from
growth and mortality. An empty batch spends no work; stepping a listed empty stand still spends
its requested stand-years and returns its supplied closing boundary.

The original work meter remains active through the final gate. Every stand spends its requested
years before projection, packing never recharges or renews the allowance, and successful execution
polls cancellation N + 2 times for N requests. As with read-only batches, native math admits
`DeterministicPerIsa` or weaker requirements and refuses `Exact` and `BitwisePortable`.
Cancellation is cooperative between complete stand projection/packing steps; logical work units
do not bound memory or wall time. There is no authoritative slab event clock, so no-op replay
prevention and chronological treatment sequencing remain caller-owned.

Public additions are `StandAdvanceRequest`, `StandAdvanceBatch` and `advance_batch`.
The projection-batch tests cover parity with individual advances, storage effects and unaffected
stands, explicit endpoints, late overflow/staleness/context mismatch, duplicate and time admission,
aggregate budget refusal, cancellation through the final gate, honest determinism and rebinding
the next period from returned closing contexts. Internal slab tests check late invalid replacements,
changed rosters, duplicate or missing destinations, canonical zero storage and dropping a fully
validated batch without mutation.

Pinned-toolchain verification passes 19 projection-batch integration tests, 11 partial-cycle tests,
12 regeneration tests and the four internal slab batch tests. This does not close the broader beads.

### Boundary harvests (ADR-REG-05, BD-181)

prepare_harvest stages physical removals from one listed stand. From-below prescriptions target
residual trees per acre or basal area, proportional prescriptions remove a declared permille,
and final harvest retains an explicit permille. Equal diameters are ordered by record ID;
a partial final cohort is permitted. Targets at or above opening stock are explicit no-ops.
HarvestLimits checks the affected record count before allocating the staged output.
Every request retains its StepContext, supplied source
and explicit WasteDisposition. These declarations do not establish legal treatment authority.

PreparedHarvest binds the complete opening record digest. Commit rejects a changed opening or
context and swaps a validated replacement atomically. All non-density record fields and the
other stands remain unchanged; fully removed records retain zero TPA. RemovedTree retains
the original record, actual stored residual and removed density, so a later final cut reads
the residual stand rather than counting the thinning again. Removed density and basal area
are physical stand outputs, not merchantable product quantities or inventory bookings.

Member terms bound before a state-changing harvest become stale. Recompute them on the
residual stand before advancing growth. The slab has no authoritative event clock: the caller
owns chronological sequencing and real growth-calendar boundaries, including no-op operations
whose record digest does not change. This physical kernel does not implement response cards,
regime legality, regeneration, calibrated yield or full BD-155/BD-181 acceptance.

PreparedHarvest::commit_receipt additionally returns a constructor-private CommittedHarvest.
Its report is readable but cannot be replaced. This lets downstream merchandising consume a
previously applied cut without accepting a caller-constructed HarvestReport or cutting again.
The existing commit/report API remains available. This is an in-process origin guarantee;
persistent event uniqueness and authority still belong to the driver.

### Exact physical harvest use (partial BD-181/231, §27.5 F5)

`PreparedHarvest::exact_use` and `CommittedHarvest::exact_use` derive immutable
`ExactHarvestUse` proofs from the kernel's private removal report. Each actual
stored f32 opening and residual density is decoded as an exact binary fraction;
the difference is summed in canonical record order and multiplied by a supplied
positive, exact `MeasuredQty` of stand acres. Neither f64 report summaries,
requested removals nor packing adjustments determine consumed stock. This retains
tiny residuals under extreme openings and subnormal removals without rounding.

The result reports actual removed-record count, removed trees per acre and
represented stems as exact wide fractions. `treated_stand_acres` is the whole
supplied stand area iff any stock was actually removed, otherwise zero. Repeated
nonzero treatments each charge that area. This metric is not unique geographic
acreage, a spatial cut footprint, merchantable-volume AAC, biomass or product yield.
Fractional represented stems retain the expected-cohort interpretation of TPA.

Area must use the embedded acre definition (unit 9), Area kind and no foreign
basis tags; its method edition is retained unchanged. Both the supplied registry
and the quantity's retained definition must match. Binary64-origin areas refuse
121, nonpositive areas 110, foreign coordinates 107 and changed definitions 109.
The caller still admits the actual stand area and source; matching unit metadata
does not establish measurement accuracy or treatment authority.

The local P-8 proof and `FFOREST-HARVEST-USE-1` digest bind the complete StepContext,
source, opening and closing record digests, prescription, waste declaration,
area definition/method/fraction and derived metrics. No public HarvestReport can
construct a proof. A prepared proof is an admission preview, not evidence that a
cut executed; the physical commit still checks the unchanged opening and context.
Resource-window admission, annual continuity and replay prevention belong to the
driver. A committed receipt can be quantified without cutting the stand again.

One caller work allowance covers removed-row traversal, a conservative bounded
canonical-output allowance and actual multiword arithmetic. Success exposes used
and remaining work; the digest is independent of available budget. Exhaustion or
oversized input returns 242 without consuming the preparation or changing a slab.
Shape limits are one million removed rows, 1,024 bytes per context/method label,
256 Sim classes and a one-MiB canonical-proof allowance. These are logical work
and shape bounds, not elapsed-time guarantees. No new dependency or persistent
authority format is introduced. `cargo test -p fforest-growth --test harvest_use`
exercises physical known answers, exact endpoint edge cases, area/registry
admission, complete binding, shared budgets, stale previews and sequential cuts.

### Planting and first-year establishment (BD-155)

prepare_planting stages one established cohort per supplied PlantingEntry. SurvivalTable
validates every row, including unused rows, and selects by species group, site-prep class
and stock. A stock-specific row overrides the same group's None fallback. Without declared
groups, keys are canonical decimal species codes. Missing species, prep or stock coverage
refuses NoResponseCard (143); duplicate row keys and ambiguous species groups are malformed
inputs. Distinct planting actions, including different stock of the same species, retain
separate records and doses. All survival fractions and age-one geometry are supplied;
there are no built-in biological coefficients.

This operation inserts the result of an already elapsed first establishment year. It does
not insert future survivors at the planting instant. PlantingRequest retains an earlier
planted_at and a later context.from, with explicit planted_on and established_on civil dates
on consecutive GrowthCalendar boundaries. The caller resolves the site-zone mapping of
those dates to instants; UTC dates and 365-day durations are never substituted. The supplied
stock geometry describes age-one survivors at establishment. Existing retained trees must
already have been advanced to that later boundary. Subsequent BoundFiveYearTerms begin there
and apply their own mortality once; the survival table is not applied to existing records.

New record IDs use (entry year - 1900) * 65536 + canonical batch index. Supported entry years
are 1900 through 18283, with at most 65536 cohorts in one list/year batch. PackedOrigin retains
the planting-year offset from 1900; record identity uses the year the cohort enters the slab.
Batch order follows species and DBH bits, with stable Plant action index as the tie breaker.
Existing records, including harvested or zero-survival records, remain present. An occupied
entry-year namespace refuses another batch, so failed establishment cannot be replayed into
extra surviving trees. Cross-year or imported-state event deduplication still belongs to the
caller and its event ledger.

PreparedPlanting holds an immutable preview and the exact opening digest. Commit checks the
same world, Landbase, growth calendar, time, stand and realization context and unchanged
opening, then uses the slab's atomic add_records rebuild. It bounds the cohort count, affected
stand size and full-world rebuild. The world limit is rechecked at commit because another stand
may have gained cohorts after preparation. A refusal leaves the complete slab unchanged.

Reports retain intervention identity, planting and survival source/evidence declarations,
selected survival rows, original planted density, establishment loss, expected survivors and
stored f32 survivors. Storage differences, including underflow, remain separate from biological
loss. The local FFOREST-GROWTH-SURVIVAL-TABLE-1 identity binds the entire supplied table and its
sources; FFOREST-GROWTH-PLANTING-INPUT-1 binds the request, table and opening. These are local
audit identities, not the complete GrowthCard reader, frozen belief format or ledger authority.

The regression suite specifies mixed-stock and species matching, malformed and missing rows,
canonical rebuilds, date boundaries, record-ID exhaustion, duplicate batches including zero
survival, stale openings, resource refusal, packing effects and final-harvest/replant/growth
continuity. The synthetic example is
`cargo run -p fforest-growth --example regeneration_cycle`: 100 trees/ac are harvested;
500 planted seedlings yield 400 supplied age-one survivors, followed by 360 after the next
year's supplied mortality. Natural ingrowth, time-zero planting and first-year growth,
calibrated survival cards, site-zone admission and full BD-155 acceptance remain pending.

### Atomic annual stand cycles (partial BD-155 / BD-181)

`cycle::advance_cycle_batch` combines physical cutting, supplied member terms and age-one
establishment into one annual transaction over any requested subset of a `WorldTreeSlab`.
It stages every opening-boundary cut first, evaluates each requested list in canonical
(realization, particle, stand) order against the same complete post-cut world, advances retained
trees, prepares all establishment cohorts, then merges the additions. The slab and requested
logical clocks publish together only after every operation and the final cancellation poll
succeed. A later stand failure leaves both original objects unchanged.

`CycleClock` binds the entire packed slab digest and a complete canonical roster of per-list
`DatedStepContext` entries. Empty and zero-change stands still advance their logical boundary.
Each requested opening must equal `KernelCtl::now`; each closing date must be the next civil
year boundary for that calendar, and its instant must move forward. The caller supplies the
civil-date-to-instant mapping; the kernel assumes neither a 365-day year nor an implicit UTC
site calendar. Unrequested lists keep their boundaries and records, allowing independent stands
to be at different years. World and Landbase must be common across the complete clock roster.

Outside slab mutation invalidates the clock binding. `CycleClock::new` is an explicit trusted
import/resynchronization boundary: the caller establishes the actual dates and history.
Constructing a clock or matching a content digest certifies neither historical treatment
authority nor a ledger receipt.

A callback supplies freshly bound `BoundFiveYearTerms` after all cuts. It must be pure; the
transaction covers the slab and clock, not I/O or external callback side effects. Bound-context
and exact post-cut opening checks remain enforced by projection. Supplied terms select the member;
the control seed does not invent an ensemble or calibrated response.

Optional establishment retains the opening planting instant/date and closing establishment
context/date. Supplied first-year survival is applied once; age-one geometry enters after
retained-tree growth and mortality. New trees are not grown for that already elapsed year or
given retained-tree mortality a second time. Later cycles need freshly evaluated terms for all
then-present records. Time-zero seedling geometry and natural ingrowth remain separate work.

Successful reports expose read-only growth/planting results and optional `CommittedHarvest`
receipts. They retain actual pre-cut geometry and removals and feed market
`buck_committed_harvest` without cutting the closing stand again. The cycle does not infer
product volume from basal area or create inventory entries, a StepWitness, treatment legality
or financial value.

One shared control meter charges one stand-year per requested list before biological work;
solver iterations are unused. Cancellation is cooperative at admission, between phase operations,
before/after each callback and before publication. Whole-world list/record limits bound staging
copies; requested-list/new-cohort limits bound batch size. Each planting request's world-record
cap is checked against all batch additions. These bounds are not byte-exact memory or wall-clock
limits. Native projection arithmetic reports `DeterministicPerIsa` and rejects stronger requests.

Run `cargo test -p fforest-growth --test cycle` and
`cargo run -p fforest-growth --example forest_cycle` for the synthetic regression assertions.

### Supplied growth-family posterior and prediction (partial BD-846)

`inventory::posterior::update_supplied_posterior` combines exact model priors
with caller-supplied growth, mortality and ingrowth log likelihoods. It admits
one complete member roster on every plot-pair condition. Every row binds its
county, lineage, observation interval, model digest, source availability and the
same population/likelihood-definition/merchantable-volume-edition contract.
Neither locations nor raw ingest keys are accepted.

A training lineage that appears in the supplied holdout manifest refuses 717,
even if its condition would otherwise be excluded. Any Removed stem or treatment
code 10 excludes the entire condition. Unsupported scores carry explicit reasons;
one unsupported member excludes that condition for every member. Retained models
are therefore compared on the same conditions. Duplicate condition keys, aliased
pair intervals, mismatched metadata and missing/duplicate member scores refuse.
All source and numeric checks apply even to excluded and zero-prior entries.

Posterior normalization uses the pinned deterministic exponential/logarithm lift
with a common likelihood shift before applying priors. This avoids underflow
and preserves unequal priors under an enormous common log-likelihood offset.
A declared zero likelihood is distinct from unsupported evidence. If every
positive-prior member has zero likelihood, no posterior is returned. No retained
conditions produces explicitly prior-only weights and empty predictive support.

`SuppliedPosterior::predict` admits one normal prediction for every frozen member,
including zero-weight members. Model, training-cut, contract, county and forecast
interval must match. It predicts only in counties represented by retained common
support. Means and residual standard deviations have the fixed target units net
merchantable cubic feet per acre per growth year. Inflation factors and their
source records remain separate inputs. The 80% model interval is the analytic
mixture's 10th and 90th percentiles, using the deterministic erfc CDF and 200
bisections over the plan's mean/ten-standard-deviation bracket. It neither
averages component quantiles nor estimates quantiles from 64 world draws.

The returned brackets bound a numerically evaluated CDF quantile, not a certified
outward interval. The 80% probability is a model statement, not a guarantee of
empirical coverage. Output evidence is capped at ModelledUncalibrated and meets
all value and selection sources through the existing K0 claim evidence meet.
Unavailable inputs refuse 108. Forecasts cannot precede their posterior's logical
as-of time. Sources, input-row digests, exclusions, model priors, weights,
prediction coordinates and actual charged work are bound into immutable P-8
receipts. Source authentication and durable publication remain caller-owned.

Both entry points share one logical solver meter through their substeps and final
publication gate; they charge before score operations and CDF evaluations. The
implementation reports BitwisePortable numerical execution through the admitted
math lift and refuses Exact. Hard shape limits are 64 members, 100,000 conditions,
1,000,000 score entries and 100,000 holdout lineages; declarations can lower them.
Member identifiers are capped at 128 bytes. These are operation/shape bounds,
not byte-exact memory or elapsed-time guarantees. Cancelled or exhausted runs
return no posterior or predictive record, and never modify supplied inputs.

This slice does not compute latent-endpoint EIV, mortality or ingrowth likelihoods,
fit biological coefficients or variance inflation, ingest or authenticate FIA,
implement the full FMT-BELIEF-1 family schema, or establish calibrated/preferred
family status. Tests in `growth_posterior.rs` and the `growth_posterior_probe`
example include the plan's weights (0.880797, 0.119203) and analytic interval
[-1.2084, 1.8060] on synthetic supplied data.
All 24 posterior regression tests and the example passed on the pinned
nightly-2026-08-31 compiler. This records execution of the supplied-input slice;
it does not close the FIA fitting, calibration or full BD-846 acceptance work.

### Pure estimation core, `FMT-FITREC-1`, and `RECOVER-01` DGP (partial BD-167)

`fit` (layer K1, strictly I/O-free under `xtask check-caps` rule `fit_no_io`) consumes in-memory
S0 `FiaPairCorpus` values and returns fitted growth/mortality parameters, county-cluster CR1
sandwich covariances (`G / (G - 1)`), and P-8 `GrowthCard` v1 envelopes bound to `GrowthFitContract`
and `FitReceipt` (`FMT-FITREC-1`). `fit::design` keeps all live-to-live `Survivor` stems including
nonpositive observed increments (`d1 <= d0`, `INV-GROW-18`), canonicalizes pair ordering for
bit-identical permutation invariance and refuses held-out lineage overlap with
`FiaHoldoutManifest` (717). Both designs revalidate a supplied manifest, require
its digest and training cut to match the corpus (218), and check the state captures
and volume edition (258). Training and holdout EVALIDs can differ. Duplicate
visit IDs within or across the two files refuse 218. Candidate registration
rechecks the manifest body and lineage exclusion. The corpus and M-FIA design
APIs also check the split binding. Omitting the manifest gives no holdout assurance.

The CR1 reader checks the square dimension without wrapping, requires at
least two counties and accepts finite symmetric matrices with nonnegative
diagonals. The sandwich calculation checks its input shape before allocating
the result. Receipt and card encoding, standard errors, principal submatrices
and Wald statistics repeat the applicable checks on mutable inputs. A zero
variance has zero standard error. A singular covariance cannot supply a Wald
statistic. These checks do not establish positive definiteness.

Before filtering either roster, both designs require chronological visits,
one condition per referenced ID and a positive remeasurement period. They
check each status, censoring record and risk interval together (218).
Exposure bounds are compared as exact ratios. A death interval must also
retain positive width in the floating-point likelihood. A timed removal
contributes only its elapsed exposure. Untimed removals use the full
interval and missing statuses are counted outside the fit. Measurement
height and event times break ties in the canonical stem order.

`fit::mfia::MfiaDesign::build` requires the frozen manifest, exact training
publication roster and linked previous visits. Each previous visit binds
its sampling bases to the exact ordered pair. A different row, missing
link or inconsistent basal area refuses 218. An evaluation outside the cut
or without a matching state and type refuses 257. The input supports the
FIA 4.5 ft protocol. Another protocol needs normalization first (113).

`MfiaDesign::evaluations` retains the sorted state, purpose and EVALID
triples. `data_lineage` hashes the full P-8 triple array under `EvalSetHash`
and the raw 32 snapshot bytes under `FMT-FIAPAIR-1`. Family overlap uses the
distinct state and EVALID pairs. Two rosters can have complete overlap and
different purposes.

`provisional_id` checks a supplied receipt against its independently pinned
digest, the training roster and the original manifest. Shared ancestry refuses
717. The receipt counts training pairs, initially live loblolly on the known
mortality roster and counties represented in any fitted equation. Its joint
covariance has a row per parameter. The ID uses the shared skill calculation
with absent inflation and the distinct training lineages, including pairs
excluded at the predictor stage. This calculation does not verify the
coefficient estimates, certify the protocol sources or register a card.

Use previous conditions with planted origin and forest type 161. For each
one, weight every initially live species by its own sampled plot basis.
PBAL counts strictly larger diameters. Relative height uses the largest
40 trees per acre, sharing the cutoff proportionally among diameter ties
and using all represented trees in thinner conditions. Missing height in
that group leaves relative height unknown. Zero slope makes aspect irrelevant.
Keep unknown ecological unit as its own level. Count missing predictors
separately for each roster. Growth uses loblolly survivors, mortality also
includes deaths and removals. Ingrowth uses one exposure per old condition
even after splits. Height uses loblolly site trees from the previous visit
and measured live heights from the remeasurement. No input preparation
confers calibration, field review or authority to export observations.

`MfiaDesign::fit_height` fits the Wykoff equation on ln(height in feet
minus 4.5). Each measured height and site tree has one vote. The intercept
varies with slope, its two aspect components, ecological unit and county
water. The remaining coefficient multiplies 1/(DBH + 1). Evaluate at both
diameters and subtract in feet to obtain height growth.

`MfiaDesign::fit_ingrowth` fits Poisson counts, including observed zeros.
The offset is the log of remeasurement years times previous condition
share. The model reports a count on that share, the median observed entry
diameter and the expansion of 6.018046 trees per acre per subplot tree.

For forward selection sort distinct five-digit counties by the
`FFOREST-MFIA-FOLD-1` digest, then assign them cyclically to five folds.
Start at the intercept and try every unused term in plan order. Keep all
observations in each trial. Score by observation, then compare each step
to the minimum using paired county mean differences. Select the first
step within one standard error. Refit on the training cut and return the
out-of-fold predictions in observation order alongside the selected fit.
Learn the ecological coding within each training fold. Pool known levels
below 30 stems into the most frequent known level, breaking ties by code.
Unseen levels predict at the reference. Unknown has a separate indicator
when both known and unknown levels occur in training.

The fits report coefficients and county CR1 covariance in original units.
They charge the initial evaluation and each Newton iteration to one
shared budget per call. Missing support, singular columns, nonfinite
values or a failed fit refuse 218. The estimates alone provide no card.

`MfiaDesign::fit_mortality` runs an independent 12-term selection on
initially live stems with known predictors and status. It assumes that
removal and death times are independent given the initial predictors.
For a log annual hazard η, survival over t years is exp(−t exp(η)).
Each held-out prediction gives mortality over the full interval. Its loss
uses the observed death window or time at risk, including half the period
for an untimed removal. Missing statuses and predictor exclusions have
separate counts. Prediction uses `TreeTerms`, which contains no outcome.

`MfiaDesign::fit_growth` estimates growth conditional on survival. The
caller supplies an independently filed measurement SD in inches and a
fixed bark ratio with a source reference for each. The caller remains
responsible for authenticating those sources and their timing. Missing
inputs refuse 218. The solver uses the 0.1 inch recording interval, 48
Legendre nodes in the overlap of the previous live diameter range with
the opening measurement ±6 SD, and 32 Hermite nodes for the residual.
Each fold learns its diameter limits from the other counties, including
initially live trees later excluded for missing predictors. An empty
overlap refuses the fit. The initial regression uses a floor only to
start Newton. The likelihood retains unchanged and declining diameters.

Both the latent endpoint and point prediction use the projection's
inside-bark growth law. Scale the five-year diameter increment by
REMPER/5. The selected model reports held-out outside-bark increments
in inches, individual joint endpoint losses, a full-cut coefficient fit,
and joint county CR1 including log residual SD. Accept only an interior
solution with positive definite information and max absolute score at
most 1e-9. A singular or unconverged model yields no estimate.

`MfiaForm` records the intercept, ordered predictors, fitted ecological
coding, link and offset of each equation and the partial-cycle rule.
The P8 bytes in the `FormSpecHash` domain determine the `FiaRefitForm`
lineage. The parameter blocks follow diameter, height, mortality and
ingrowth order. The last diameter parameter is log residual SD.
Form binding checks the receipt's form digest and parameter count before
checking its training data and frozen holdout. Changing coefficients
alone changes the candidate ID while preserving the form lineage.

`fit::candidate` owns the shared form and model identifiers, the
canonical lineage set and the four-input digest. Inventory consumes
these definitions through its existing belief and skill API. The fit
has no dependency on inventory. Absent inflation hashes as P-8 null
and differs from a fitted scale of zero, including signed zero.

`MfiaDesign::fit` runs all three selection paths and four final regressions
under one solver budget. The point estimates have separate information
matrices. Their county scores are joined by FIPS, with zero contribution
from an equation if that county has no rows for it. One CR1 correction
uses the number of distinct contributing counties. This preserves the
covariance between fitted equations. A standalone fit uses the counties
of its own roster, so its correction can differ. The joint matrix and
parameter vector use the block order and widths reported by `MfiaForm`.
These standard errors condition on the selected equations.

`MfiaDesign::fit_candidate` checks the original holdout before fitting.
Its §14.4 receipt contains u32 counts and P-8 digest references for the
selection paths (`CvNllPath`), coefficient vector (`ParamVector`) and
county covariance (`Cr1Covariance`). The paths document the measurement
sources, diameter range, exclusions, entrant median, cut, holdout, volume
edition, fitted form and design. To bind every ordered observation within
bounded temporary space, `design_digest` hashes P-8 arrays of at most 256
rows per roster under `MfiaDesignBatch`, then the named arrays of those
digests and county diameter ranges under `MfiaDesign`. A changed predictor
matters even when selection eventually drops it.

Keep all four byte strings from `MfiaCandidate::records` and independently
pin the provisional ID. `verify_candidate` rechecks their identities
against the original design and split. It does not refit, infer recovery
or confer registration. The inline `FitReceipt` diagnostic API retains its
original format.

The M-FIA prediction API takes `DbhIn` for outside-bark diameter and
`SiteIndexFt` for site index. Both `inventory::obs` and `fit::mfia` re-export
the same `state::DbhIn`. Use `ExposureYears` for fractional intervals and
scaled mortality exposure, `ConditionShare` for the sampled fraction and
`DiameterShock` for each standardized draw keyed by record ID. The equations
check the wrapped values before use. Zero years gives zero diameter change
and zero mortality probability. Ingrowth needs positive exposure and a
share in (0, 1]. These types leave the observation and receipt formats intact.

`MfiaOpening` consumes a live tree list with expansion weights already
on the condition basis. The previous-visit and projection rosters use the
same diameter groups, strictly larger basal area and pro-rata top 40 TPA
height. Other species supply competition. Only loblolly receives a
forecast. Zero weight consumes no draw. Each target record needs exactly
one finite standardized normal variate. The fitted bark ratio, selected
columns, ecological coding and residual SD come from one `MfiaFit`.

`MfiaCycle::project` takes one to five years within the current cycle.
The caller replaces the opening after every boundary intervention and
each interval. Accretion acts on five-year inside-bark DDS after the
spatial and climate multipliers. The Wykoff difference uses the full
shifted endpoint. Diameter and height increments then scale by years
divided by five. Multiplying the mortality hazard exposure by the scale
preserves very small probabilities. The default uses the fitted exposure.
The expected arrival count accumulates the Poisson mean at each opening
and releases only at year five. A neutral boundary emits no arrivals.
A refusal leaves the prior cycle usable. The caller accepts its successor
only after the complete stand step succeeds.

This is conditional arithmetic before slab publication. It does not
derive a validity box, instantiate a volume card, draw actual arrivals,
or authorize a real fit. `mfia_selection_per_submodel` exercises the
four selected equations and all neutral axes in the release experiment.

The public mortality fitter also checks directly supplied records, the county
count and overflow in the excluded-status total. It refuses inconsistencies
with 218. The probability reader checks event times against the supplied
window. For interval deaths both paths form the width from rational endpoints
before rounding. The probability is survival to the lower bound times the
conditional probability of death during that width. Using `expm1` for the latter
keeps rare events measurable even when both survival values round to one.

The growth and mortality solvers charge each Newton iteration before work
and check cancellation before returning a fit. A zero iteration budget
stops at step zero. The likelihood trace ends at the returned coefficients.
When the last allowed step moves the estimate, the trace includes that
endpoint and the score is evaluated there, including after backtracking.
This final check makes no further proposal. An unconverged fit supplies no
cluster covariance.

Non-4.5 ft height protocols lacking a declared `TaperCard` refuse 113. `fit::eiv` implements
`LatentEndpointEiv` and `HurdleCensoredEiv` marginal MLE via fixed 48-node Gauss–Legendre (`D_0*`)
and 32-node Gauss–Hermite (`ζ`) quadrature and damped analytic Newton–Raphson through `lift::det`,
with pluggable `EndpointLaw` (`RecoverDgp` and `AdrGrow07InsideBark`). `PositiveOnlyFoil` is
compiled solely under `cfg(any(test, feature = "t-layer"))` (default off) and never converts to
`ProductionEstimator`. `fit::mortality` implements cloglog ML with `ln(exposure)` offset over
FS-05 `at_risk_y` / `CensoringRecord` under `IndependentCensoring`. `fit::population` implements
pure in-memory post-stratified `(T_g, V_g, SE)` (`n_h >= 2` or `NotEstimable`) and mixed-condition
BA. `fit::recovery` implements the §14.8 pinned 4+3 recovery DGP (`GATE-GROW-RECOVER-01/v1`),
`FitReceipt`-backed `RecoveryReport`, pass-rule evaluator (`>= 90/100` on Main + Probes 1–3,
foil mean `>= 0.15 in`, Probe 4 diagnostic only), canonical P-8 measurement block emitter, and the
`#[ignore]` 5×100 release gate test `gate_grow_recover_01` (`BD-168`, M0 slot `fixture-v1` frozen
in `registries/gates.toml`). Before export the evaluator checks the five ordered replicate
rosters, growth and mortality receipt fields, Wald sums, zero-growth control and totals.
Each row carries the seven coefficient flags used to reconstruct the reported counts.
Incomplete rows or an evaluation inconsistent with its panel refuse 218. A complete
experiment below threshold produces a measured failure. Small diagnostic panels declare
their own thresholds and cannot use the registered 90-of-100 rule.
Live FIADB corpus compilation (`BD-166`), M-FIA (`BD-169`),
recorded `GATE-GROW-RECOVER-01` export on an owner-registered host (`BD-168`), and
`GATE-GROW-FIAEST-01` (`BD-158`) remain open.

## Public types and formats

Inventory exports AgeProductCell, InventoryContext, InventoryPeriod, InventoryStock,
InventoryState, CellChange, Remeasurement, HarvestBooking, Reclassification, InventoryBatch,
RollForward, DrainReport, GrowthToDrain, InventoryTransition, InventoryLimits and advance_inventory.
State exports ProductVec, StepWitness and ValidatedStepWitness. Product order is Sawlog,
ChipNSaw, Panelwood, Pulpwood, Pelletwood and Biomass.
Harvest exports HarvestRequest, HarvestPrescription, ResidualTarget, WasteDisposition,
HarvestLimits, PreparedHarvest, HarvestReport and prepare_harvest. Projection advancement
returns StandAdvance with the biological projection, closing context/digest, stored totals
and per-record TreePackingAdjustment values.
Regeneration exports StockClass, PlantingEvidence, SpeciesGroup, SurvivalRow, SurvivalTable,
PlantingEntry, PlantingSpec, PlantingLimits, PlantingRequest, EstablishedCohort, PlantingSummary,
PlantingReport, PreparedPlanting, PlantingError, record_id_for and prepare_planting.
Fit exports `GrowthFitContract`, `MortalityEstimand`, `GrowthEstimand`, `GrowthEstimatorKind`,
`HeightChangeRule`, `check_holdout_lineage`, `fit::cluster` (`Matrix`, `ParamVector`,
`CountyScoreMap`, `Cr1Covariance`, `cr1`), `fit::contract` (`ProductionEstimator`,
`ProductionMortalityEstimand`, `CheckedProductionContract`, `FitReceipt` under
`derive_key("FMT-FITREC-1")`, `FittedCardEnvelope`/`FittedCard`, `FitOutcome`, `check`,
`bind_card`, `decode_fitted_card`), `fit::design` (`TaperCard`, `GrowthDesign`, `MortalityDesign`,
`build_growth_design`, `build_mortality_design`, `check_candidate_training_lineage`,
`check_volume_edition_match`, `check_corpora_volume_edition`), `fit::eiv` (`EndpointLaw`,
`D0Domain`, `EivConfig`, `GrowthFit`, `fit_latent_endpoint`, `fit_hurdle`, `quadrature_tables`),
`fit::mortality` (`MortalityFit`, `fit_cloglog`, `survival_for_exposure`,
`stem_likelihood_contribution`), `fit::population` (`EstimationUnitInput`, `StratumInput`,
`PopulationEstimate`, `NotEstimable`, `estimate`, `condition_ba_ft2_ac`), and `fit::recovery`
(`Probe`, `RecoveryDgp`, `FixedStemCovariates`, `LatentStemDraw`, `RecoveryReport`,
`ReplicateOutcome`, `ArmSummary`, `Recover01Suite`, `Recover01Verdict`, `PassRuleEvaluation`,
`seed_root_bytes`, `pinned_dgp_params_value`, `pinned_dgp_params_digest`,
`evaluate_recover01_pass_rule`, `report`, `run_arm`, `run_suite`, `measurement_block_p8`).

Inventory audit bytes use canonical P-8 JSON and BLAKE3 derive-key contexts
FFOREST-GROWTH-INVENTORY-STATE-1, FFOREST-GROWTH-INVENTORY-INPUT-1 and
FFOREST-GROWTH-INVENTORY-TRANSITION-1. They bind the complete world, Landbase version, calendar,
explicit time boundaries, age/product granularity, admitted method/unit/basis metadata and
exact fractions. Input identity includes inactive and out-of-period history and source references.
These are derived local audit exports, not the complete frozen FMT-BELIEF-1 schema or authority.

### Convergence to authoritative formats

- **Existing pure kernels:** `state` (`WorldTreeSlab`, `StepWitness`, `StepError`), `projection`,
  `harvest`, `regen`, `cycle`, and `inventory` (`InventoryState`, `InventoryTransition`,
  `InventoryError`, `posterior`).
- **Frozen legacy `FFOREST-SUPPLIED-*` domains (3, ratcheted by `xtask check-formats`):**
  `FFOREST-SUPPLIED-GROWTH-{POSTERIOR,PREDICTION,SCORE}-1` (plus local `FFOREST-GROWTH-*` audit
  digests).
- **Target authoritative B3 formats & beads:** `FMT-BELIEF-1`, `FMT-FIT-1`, and `FMT-GROWTH-*`
  (`BD-150..167`, `BD-846`; refusal block `700..799`, including live `REF_701` and `REF_711`).
- **Refusal adapters:** `InventoryError::to_refusal(&self) -> Refusal` and
  `StepError::to_refusal(&self) -> Refusal` preserve embedded `701`/`711` envelopes and map all
  remaining variants deterministically to owned S0 `FFOREST-REF-nnn` codes (never exit 1).
- **Ratchet rule:** Legacy `FFOREST-SUPPLIED-GROWTH-*` domains may only shrink as WP-05 B3 codecs
  replace them; no new `FFOREST-SUPPLIED-*` domain is permitted.

## Invariants and guards

Each cell satisfies exactly: closing = opening + growth - mortality - realized harvest
+ signed remeasurement + reclass_in - reclass_out. Closing stock is independently supplied.
Only explicit remeasurement is signed; all stocks and physical flows are nonnegative.
No residual plug, implicit conversion or rounding is permitted.

MeasuredQty retains an admitted method edition, basis, full unit definition and exact fraction.
Only extensive Mass, Volume and Carbon with an SI definition enter. Log-scale/nominal and
intensive quantities are excluded. Binary64-origin values are refused even if integer-valued.
The caller first quantizes an engine float under an explicit logged rule, retains that record,
and then admits the exact result. Automatic model-flow quantization remains future work.

Inputs share one WorldKind, LandbaseId and GrowthCalendar. Explicit ForestTime endpoints form a
nonempty half-open interval and continue the opening state's boundary. Site-zone mapping and
source availability are caller-owned; the kernel never treats an annual interval as 365 days.

Harvest corrections form nonbranching acyclic chains with explicit predecessors. Repeated
booking IDs are errors, never silently deduplicated. Distinct IDs count separately even if their
source matches; a source may allocate quantities to multiple cells. Only live leaves dated inside
the interval contribute harvest. Every supplied historical row is validated.
Every supersession edge crossing the opening boundary refuses and requires a rebuild from the
earliest affected period. Current-to-future corrections are permitted. Revisions entirely before
the opening still require caller-owned assurance that the supplied opening has been rebuilt.

Reclassification creates both legs between age/product cells of the same stand. Both cells must
be in the opening roster, including zero-valued destinations. Every cell has exactly one change.
Cross-stand acquisition/disposition needs separate future flows. All cells reconcile before a
next state or report is returned. Drain is realized harvest only; mortality remains separate.
Ratios stay at stand/age/product granularity and zero harvest returns NoDrain.

StepWitness requires finite nonnegative terms and absolute residual divided by the largest stock
or flow no greater than 1/1,000,000. With all five flows zero, opening and closing must be exactly
equal, even for large nonzero stocks. Exact binary fractions prevent cancellation, overflow or
subnormal underflow from hiding a residual. This numerical tolerance is distinct from the exact
inventory identity.
Reclassification in/out sums also match exactly across products of the stand; a one-sided
reclassification cannot create stock while passing the per-product numerical checks.

When supplied a post-step validity box, `step_checked_with_box` checks the full
closing roster before publishing any mutation. It includes pending recruits in
ascending record order as in `WorldTreeSlab::rebuild`. Zero-weight rows retain
their IDs and contribute no density. Ingrowth contributes to basal area,
maximum diameter and SDI without changing cohort age. Invalid records and ID
collisions refuse 218. A box violation refuses 700. The slab, metadata and
pending additions all retain their opening values after either refusal.

InventoryLimits bounds cell, history and transfer counts before graph construction. WorkBudget
bounds exact multiword arithmetic. Exhaustion returns a typed error and no partial state.

## Refusals

FFOREST-REF-711 is the exact identity or booking/transfer failure (exit 3).
FFOREST-REF-701 is a numerical witness failure, including nonfinite or negative inputs and
unexplained no-flow stock changes (exit 8). Neither falls back to generic 101.
FFOREST-REF-700 (exit 3) marks no valid family member in domain; FFOREST-REF-702 (exit 3) marks
an unsupported partial cycle; FFOREST-REF-703 (exit 3) refuses joining draws across distinct
RealizationSetIds; FFOREST-REF-143 (exit 3) refuses missing response cards; FFOREST-REF-704
(exit 3) refuses non-identifiable bias updates and names the separating measurement;
FFOREST-REF-706 (exit 3) refuses treating cached projections as evidence; FFOREST-REF-708 (exit 3)
refuses caller-declared `mechanism_axes` on `ContrastRequest`; FFOREST-REF-709 (exit 3)
refuses oracle outputs submitted as evidence; FFOREST-REF-710 (exit 8) refuses `stand_level`
response-card disaggregation mismatch; FFOREST-REF-714 (exit 3) refuses unregistered evidence kinds
or incomplete `FMT-MEAS-1` measurement rows (`registries/measurements.toml` currently omits unfiled
owner error-scale parameters so production rows fail closed);
FFOREST-REF-715 (exit 3) refuses more than `MAX_SOBOL_DIM` (10) QMC axes (list <= 10 in priority
order; the rest draw from keyed Philox; extending Sobol direction numbers beyond 10 dims is
tracked at M2 in §34.4 row UA-FSIM-13, entered solely by BD-454); FFOREST-REF-717 (exit 3) refuses
held-out lineage overlap in `FiaPairCorpus` training or candidate registration (`B3D-WP-05a-41`);
FFOREST-REF-718 (exit 3) refuses unsupported `(scope, w_world, r_stand)` belief scales
(`B3D-WP-05a-15`). `fit` also surfaces `FFOREST-REF-113` (exit 3) for unmapped diameter-height
protocols without a declared taper card, `FFOREST-REF-258` (exit 6) for mixed `volume_edition`
joins, and `FFOREST-REF-218` (exit 8) for non-production contracts, non-inch estimator/floor units,
nonpositive `REMPER`, or malformed `GrowthCard`/`FitReceipt` payloads.
Context mismatches use 114 (world), 119 (Landbase) and 118 (calendar/period continuity).

InventoryError also names malformed/missing/duplicate cells, unsupported dimensions,
unquantized binary origins, negative quantities, incompatible measurement contexts,
changed unit definitions and resource/arithmetic limits. No numerical substitute is returned.

## No claims

No biological growth model, source admission, calibration, observed-world authenticity, forecast
skill, disclosure-grade inventory, ledger posting, frozen belief codec or gate completion.
Exactness establishes accounting identity over supplied quantities, not empirical accuracy.
No price or carbon protocol enters growth. Tests and the probe are synthetic arithmetic fixtures.

## Stack, lifts and analogues

Uses core MeasuredQty, WideFrac, WorkBudget, unit and method admission, world/time/calendar and
identifier types, canonical JSON, BLAKE3, lifted `lift::det`/`lift::hash`/`lift::philox`/`lift::qmc`
(`MAX_SOBOL_DIM = 10`; M2 upstream extension ask cited at §34.4 row UA-FSIM-13, not written here),
K0 `fforest-landbase` (`BindsLandbase`, `EcoCrosswalk`, `LandbaseView`, `Vintage`), S0 `TreeMapStandPrior` and `obs_guard`, and specialized refusal envelopes.
Algorithms use std ordered collections.

## Verbs and gates

cargo test -p fforest-growth covers independently supplied closing-stock known answers,
10,000 deterministic integer-oracle worlds, exact fractions, large cancellation, unbooked flows,
correction graphs, repeated bookings, paired transfers, context guards, metadata-bound audit
identity, resource limits, atomic failures and numerical witness edge cases.

cargo run -p fforest-growth --example inventory_probe demonstrates a synthetic two-cell annual
roll-forward, harvest drain and a missing-harvest refusal. No registered fforest command is added.
BD-165 gate records and full model-output integration remain pending.

Boundary harvest and partial-cycle tests exercise thin/grow/final-cut continuity, deterministic
selection, partial and zero-density cohorts, explicit retention, small residuals under extreme
openings, packing effects, stale context rejection, untouched neighboring stands and atomic
late-record failures. These tests use supplied synthetic terms and prescriptions.

### Contingent `KILL-FF-GROWTH` empirical yield-table fallback (`BD-847`)

`families::ff_fallback` fits pure K1 interval-bounded empirical FIA yield-table members across the
four untreated axes (`DiameterGrowth`, `HeightGrowth`, `BackgroundMortality`, `Ingrowth`) on frozen
training cuts only, enforcing `check_holdout_lineage` (`FFOREST-REF-717`) and `Color::Estimated` /
`EvidenceClass::ModelledCalibrated` bounds; `ff_growth_fallback_select` switches only when
`KILL-FF-GROWTH` has fired. Exercised via `fforest-growth --lib families::ff_fallback::tests` and
`e2e/ff_growth_fallback.sh`.

### Clean-room 3-PG-lite climate modifier and stationary member (`BD-170`)

`families::three_pg_lite` implements the §14.4 clean-room Landsberg–Waring temperature (`f_T`) and
soil-water (`f_θ`) DDS multiplier (`m = (f_T·f_θ)/(f_T·f_θ)_fit`, `BitwisePortable` via
`lift::det::pow` only; no `r3PG` code read or copied, see `PROVENANCE.md`), `ClimateResolver`
slice resolution with `FFOREST-REF-218` digest checks, `ThreePgLiteAssumedCard` (`WorldKind::Sim`
only, `FFOREST-REF-700` on invalid parameters or zero/non-finite fit denominator), and FS-1
registration for both `3PG-LITE/Climate` (`MemberId` slug `"3pg-lite-climate"`, `FormLineage::ProcessPhysiology`,
`DataLineage::None`, `EvidenceClass::Assumed`) and `Climate/stationary` (`MemberId` slug `"climate-stationary"`,
`FormLineage::FvsLift { SN }`,
`DataLineage::None`, `m ≡ 1`). Exercised via `fforest-growth --lib families::three_pg_lite::tests`,
`cargo test -p fforest-growth --test bd170_climate`, and `bash e2e/wp05_climate.sh`.


### Biophysical multi-species, phototropism, topography & coupled disturbance engine

`biophysical` (Layer K1, pure std-only, `#![forbid(unsafe_code)]`, `BitwisePortable` exclusively
via `fforest_core::lift::det`, `FormLineage::ProcessPhysiology`, `DataLineage::None`,
`EvidenceClass::Assumed`) extends `fforest-growth` with a mechanistic individual-tree and stand
growth subsystem spanning nine major US commercial timberland regions:

- `biophysical::species`: 30 US commercial species (`SpeciesBiology`, official USFS FIA `SPCD`,
  `CrownForm`) across 9 `TimberlandRegion`s (adding `AppalachianCove`, `CoastalRedwood`, and
  `SierraMixedConifer`) carrying literature-prior growth vigor, shade tolerance, light extinction,
  phototropic plasticity, bark thickness, green MOR, root anchorage, xylem cavitation `p50_mpa`
  (`xylem_plc_from_psi`), coastal fog-drip capture efficiency, VPD/drought/flood/freeze/heat
  thresholds, fire regeneration strategy, and five-guild pest susceptibility.
- `biophysical::topography`: USGS 3DEP-derived slope/aspect/8-sector horizon shading/TWI/TPI/TOPEX,
  USDA NRCS SSURGO soil profiles (`TopographicSite`, `from_stand_site`, `from_site_draw`), a
  10-site US Public-Survey Timberland Atlas (`us_timberland_atlas`), exact inclined-plane solar
  geometry, 8-sector sky PAR, coastal marine fog advection, adiabatic lapse rate, and cold-air
  drainage.
- `biophysical::phototropism`: 20-layer vertical Beer–Lambert PAR attenuation + 8-sector neighbor
  and edge shadow cones, persistent stem lean (`stem_lean_rad`, `stem_lean_azimuth_rad`), asymmetric
  8-sector branch reach (`sector_reach_ratio`), crown centroid foraging, dynamic crown recession,
  reaction wood (`compression_wood_frac`), and wind-driven thigmomorphogenesis taper acclimation.
- `biophysical::teleconnections`: Gulf Stream North Wall / SST anomaly, AMO, ENSO ONI, NAO, and PDO
  regional climate and multi-hazard coupling across all 9 timberland regions
  (`OceanAtmosphereState`, `TeleconnectionModifiers`).
- `biophysical::weather_hydrology`: 12-month coupled topographic soil-water bucket with carry-over
  `HydrologyOpeningState`, monthly snowpack SWE accumulation and aspect-modulated Hock (2003)
  snowmelt, Rain-on-Snow (ROS) flood surges, Dawson (1998) summer coastal redwood fog drip, Campbell
  root-zone soil water potential and Weibull xylem cavitation PLC, canopy interception,
  growing-season flood root hypoxia, VPD stomatal closure, heatwaves, chilling/GDD phenology,
  late-spring frost, and winter freeze embolism.
- `biophysical::disturbances`: Raupach (1994) / ForestGALES uncapped roughness (`d`, `z0`) windthrow
  and snapping with wet-soil anchorage collapse, phototropic lean leverage, and thigmomorphogenesis
  reinforcement; freezing-rain ice glaze; slope- and dead-fuel-amplified Byram/Van Wagner/Ryan–Reinhardt
  wildfire; and five insect guilds — Southern Pine Beetle (`LT50 = -16°C`), Mountain Pine Beetle,
  Eastern Spruce Budworm, Spongy Moth, and Hemlock Woolly Adelgid (`LT50 = -22°C`) — plus
  compounding multi-year cascades (beetle snags & windthrow slash → standing/downed dead fuels;
  windthrow phloem & fire-scorched pines → next-year beetle wave carryover).
- `biophysical::engine`: `BiophysicalStandModel` tracking persistent per-tree `nsc_reserve`
  (carbon starvation buffering) and `hydraulic_plc` (xylem embolism & gradual repair), persistent
  stand snowpack SWE, standing/downed dead fuel loads, beetle wave carryover, deterministic
  post-disturbance and canopy-gap natural regeneration (`spawn_regeneration_cohorts`),
  `BiophysicalClimateMember` (`GrowthModel` `FluxAxis::Climate` adapter honoring
  `StepOverride::neutralize`), `BoundFiveYearTerms` and `StandViewMut` (`StepWitness` `INV-GROW-2`)
  bindings, and canonical `BiophysicalRenderFrame` exports (`FFOREST-BIOPHYSICAL-RENDER-FRAME-1`)
  for 3D visualization. Exercised via `cargo test -p fforest-growth --test biophysical_model` (13
  integration tests) and `examples/biophysical_showcase.rs` (8 US timberland scenarios × 10 years).
- `biophysical::quantities`: the units of the public inputs (`INV-UNIT-1`). The winter-survival
  gates take `TempC`; the hydrology solvers `Lai` and `SoilWaterMm`; species physiology
  `SoilFertility`; light response `LightFraction`; xylem embolism `XylemPsiMpa`; the canopy solver
  `ParMjM2Yr` and `StepYears`; the stand step `StepYears`; the upright stem `PlotM`; and the site
  constructors `LatitudeDeg`, `LongitudeDeg` and `ElevationM`. The size, climate-modifier, horizon
  and wind-leverage helpers used only inside the subsystem are crate-private and keep plain `f64`.

## Split or retirement

At M2 inventory moves to fforest-belief and cards to fforest-cards with their contracts (§31.4).
