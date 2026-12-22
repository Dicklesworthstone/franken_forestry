# Public data, forecasts and the books

Capture public forest data, check what it supports and register forecasts before the outcome is known.
Run the commands from the repository root.

- [Inspect retained stores, claims, units, and substrate registries](#inspect-retained-stores-claims-units-and-substrate-registries)
- [How do I pin the first copy of a publisher's terms?](#how-do-i-pin-the-first-copy-of-a-publishers-terms)
- [How do I finish a capture after the process stops?](#how-do-i-finish-a-capture-after-the-process-stops)
- [How do I retry an outage without refreshing completed releases?](#how-do-i-retry-an-outage-without-refreshing-completed-releases)
- [Where is timberland concentrated?](#where-is-timberland-concentrated)
- [What else can I check for each timberland area?](#what-else-can-i-check-for-each-timberland-area)
- [How closely does mapped removal follow a recorded treatment?](#how-closely-does-mapped-removal-follow-a-recorded-treatment)
- [How do I check that a held-out plot stays out of a growth fit?](#how-do-i-check-that-a-held-out-plot-stays-out-of-a-growth-fit)
- [How do I replay the estimation and recovery probes?](#how-do-i-replay-the-estimation-and-recovery-probes)
- [Can I measure a captured FIADB ZIP without unpacking it myself?](#can-i-measure-a-captured-fiadb-zip-without-unpacking-it-myself)
- [How many planted loblolly visits are in one FIADB evaluation?](#how-many-planted-loblolly-visits-are-in-one-fiadb-evaluation)
- [How many of those visits support growth?](#how-many-of-those-visits-support-growth)
- [Which counties still contribute after the growth check?](#which-counties-still-contribute-after-the-growth-check)
- [How do I check suppression in a Texas timber price issue?](#how-do-i-check-suppression-in-a-texas-timber-price-issue)
- [Can I run the PDF conversion inside the mirror?](#can-i-run-the-pdf-conversion-inside-the-mirror)
- [How do I check the forecast inputs against the mirror?](#how-do-i-check-the-forecast-inputs-against-the-mirror)
- [How do I register a forecast and its baselines?](#how-do-i-register-a-forecast-and-its-baselines)
- [How do I verify forecasts after a publisher revises an input?](#how-do-i-verify-forecasts-after-a-publisher-revises-an-input)
- [What if a forecast or receipt write runs out of space?](#what-if-a-forecast-or-receipt-write-runs-out-of-space)
- [Did the forecast reach the witness in time?](#did-the-forecast-reach-the-witness-in-time)
- [How do I recover a daily push if the witness reply is lost?](#how-do-i-recover-a-daily-push-if-the-witness-reply-is-lost)
- [How do I recheck the archive when importing the forecast chain?](#how-do-i-recheck-the-archive-when-importing-the-forecast-chain)
- [Does a simulated harvest reach the company books?](#does-a-simulated-harvest-reach-the-company-books)
- [Inspect the offline field atlas](#inspect-the-offline-field-atlas)
- [Check a detached export](#check-a-detached-export)

## Inspect retained stores, claims, units, and substrate registries

The examples below are read-only. **Other commands can write.** In particular, `ledger act commit`,
`forecast register`, `forecast resolve` and several `data` commands can change state. The root and group
help show each command's registered kind. Check the leaf help and [the verb registry](../../registries/verbs.toml)
for the required role and possible writes.
The registry classifies `data notice` as a read, but it writes `NOTICE.txt` and `attribution.json` under
`--out`. Use a fresh output directory. Commands delegated to ingest may also save their result in a
writable `FFOREST_STORE`, even if a later staged-file check fails. The [route harness](kernels.md#price-a-route-from-a-sealed-landbase) writes
`target/e2e/landbase_routes.ndjson` by default. Set `E2E_LOG` to choose a different file.

For `data catalog --role`, use `observation` (alias `measured`) or `prior` (alias `model`). A matching
source is returned with **all** its products. Check each product's method before using it as evidence.
Omit the filter to list both roles. An unknown role returns a usage error even on an empty catalogue.

For `forecast register`, use a provisioned study and set `FFOREST_INFO_SET` to the digest returned by
[`retain_info_set`](../../crates/fforest-ledger/src/forecast_registry/inputs.rs) for the sorted SHA-256 hashes
of the imported publisher bytes. A missing setting denotes an empty list. It supplies no comparator.
`--baseline persistence` uses the last eligible observation and `--baseline seasonal` requires the same
interval one civil year earlier. `--baseline reference:ID` needs the named institution's witnessed
FMT-FCST-2 publication. An absent or ambiguous comparator returns 224. A preview computes the
prospective IDs without writing. The same IDs require the same head, inputs and clock.

You can retry with the 64-character question ID from a successful registration.
The registry recovers the saved question even if the old question list is unavailable.
If the saved bytes conflict with the question, both `--dry-run` and a live registration
return 218. An unreadable publisher file that could establish an earlier publication
also returns 218. Restore the original file before retrying. A registration at or after
the verified publication cutoff returns 222.

After restart, `forecast ledger` checks retained input membership against the original registration.
Each input digest must identify one release before registration. A missing or ambiguous release
gives 225. A missing or corrupt file for an identified release gives 218. Later imports of identical
bytes cannot change the original selection. For an unresolved auction without proven
lot timing, `forecast due` reports null for both the deadline and overdue flag. Older records are
unchanged. Keep trials in disposable stores. The [forecast exercise](../../e2e/wp08_forecast_m0.sh)
uses synthetic observations and a test signer. A successful registration alone cannot establish skill.

Run `forecast resolve --question ID --dry-run` to check the mirrored outcome and get a
`confirm_digest`. Replace `--dry-run` with `--confirm DIGEST` to commit. If the forecast journal
has advanced, preview again. Retrying a settled snapshot returns its original record, including
for a void auction. A scored revision also clears the question from `forecast due`.
If a later revision conflicts with the frozen rule, the registry records that revision and
returns 270. This also applies when the mirror receives an older issue of the same release
after settlement. Preview again and confirm with the new digest to read the original score
and the recorded revision.
Another copy of the same publisher bytes cannot create a second outcome.

The recorded score and eligibility answer different questions. A backfill can prove the
outcome was already public when the witness signed. In that case the score stays in the
ledger and eligibility changes to 225. A later valid receipt can cover a registration
after an invalid signature if it still precedes the deadline. A bootstrap registration
keeps its original receipt. The [witness exercise](../../e2e/wp08_witness_eligibility.sh)
checks these decisions with synthetic signatures, including a copy of the outcome
disguised by a different snapshot ID.

Candidates that share a baseline share a witness deadline. This also holds when a
candidate links two baselines. For example, if one candidate requires a strict
cutoff, a receipt at the target start is too late for every linked forecast.
Filtering `forecast ledger` changes which rows you see. It cannot relax the
deadline. Unrelated forecasts recorded at the same time keep their own deadlines.

## How do I pin the first copy of a publisher's terms?

The [Week-1 manifest](../../registries/m0_week1_mirror.toml) starts empty. Before activating a release,
the Data Lead records its source ID, release, rationale, tier, verification date and terms URL in the
[selection](../../docs/delivery/m0_week1_selection.md). The owner records one approval with its dated
reference there. The command checks that record but cannot authenticate the reviewer.

On the data host, the `fforest-mirror` account needs the publisher's declared contact in
`mirror_identity.toml` and the approved `FF-ORA-CURL` pin in `franken-stack.lock`. With
`$root` set to the store directory and the two names copied from the reviewed selection, run

```bash
python3 -I tools/week1/capture.py --root "$root" --observe-terms "$source_id" "$release"
```

This fetches only the terms. The JSON includes the tool pin and retrieval bounds in Unix
microseconds. Check the bytes under `$root/custody/week1/raw/<terms_sha256>` against the intended
terms page before copying the returned `terms_sha256` into the matching manifest row. The observation
leaves activation, release receipts and forecast inputs unchanged. After activating the reviewed
rows, including the expected TTPT and LDAF issues, run

```bash
python3 -I tools/week1/capture.py --root "$root" --manifest "$manifest" --require-expected-issues
```

Capture rechecks the terms. If they changed, the release stays pending in custody.
To try the sequence locally with synthetic data, run `bash e2e/data_week1_capture.sh`.

## How do I finish a capture after the process stops?

As `fforest-mirror`, repeat the interrupted command with `--resume`. Keep `--retry-pending` if
the interrupted command was a retry. For example, after an interrupted full capture, run

```bash
python3 -I tools/week1/capture.py --root "$root" --manifest "$manifest" \
  --require-expected-issues --resume
```

After storing a release, capture saves its status and any receipt together in
`custody/week1/capture-progress.json` before publishing either file. Resume checks the manifest
order and pins, selection, publisher settings, consumer holds, curl identity and stored evidence.
It finishes publishing that pair with the original retrieval times, then processes only the rows
listed in `resumed_rows` in the new summary. If only the summary was missing, this list is empty
and there are no network requests.

Until the pass finishes, verification and both exports refuse even if an earlier pass left valid
receipts for every release. A verified summary retires the checkpoint. Use `--retry-pending`
separately for any remaining outages (exit 4). A fresh full capture can contact publishers again.

Recovery covers process interruption after a checkpoint. An unfinished transfer may need to run
again. With no checkpoint, changed inputs or damaged evidence, resume stops before fetching.
If interruption preceded the first checkpoint, repeat the original command. Preserve damaged
stores for inspection.

## How do I retry an outage without refreshing completed releases?

After a pass that wrote a status for every release, use the same reviewed manifest and store.

```bash
python3 -I tools/week1/capture.py --root "$root" --manifest "$manifest" \
  --require-expected-issues --retry-pending
```

The command rehashes the supplied releases before fetching. Missing or damaged records stop the
retry with exit 8. Completed receipts stay untouched, even if a publisher has since revised a file.
The summary lists `retried_rows`. With no pending rows the command makes no requests and leaves the
previous summary on disk. Omit `--retry-pending` for a full refresh that records new vintages.

After the owner reviews changed terms and re-pins the observed digest, a retry fetches the release
and terms again. A failed fetch keeps the release pending (exit 4) and its dependent gates held.
An earlier receipt cannot satisfy the retry.

If the download succeeds but the terms request fails, the mirror keeps that body in protected
custody. Each distinct body remains linked to its release through later retries and full refreshes.
Verification checks the original custody copy even if a later public download has identical bytes.
Only a completed capture can supply a receipt or forecast input. Older pending records carry their
last known digest forward. A link already lost in a previous refresh cannot be reconstructed.

If a reviewed source-to-consumer map is available, pass `--consumers "$map"` on each capture, retry
or verification. Pending rows then list the consumers for the exact source ID alongside the built-in
admission and BD-110 holds. The supplied map must cover every requested source with a BD-110 entry.
A draft or incomplete map stops the run before any requests. Without this option, the capture
summary lists only the built-in holds. The separate `--handoff` export always requires a map and
defaults to [the repository copy](../../docs/delivery/data/source_consumers.csv).

## Where is timberland concentrated?

Use [FIA EVALIDator](https://apps.fs.usda.gov/fiadb-api) county estimates to
screen regions before choosing a stand. Save unfiltered FIA `fullreport`
responses as NJSON. Use `County code and name` for rows, `Ownership group - Major`
for columns and the current inventory for both. Choose one evaluation per state.
Keep the query URLs, evaluation years and original files on the external data disk.

With `DATA` set to an existing directory on that disk, read report 3 (timberland
acres) first. The optional reports are 18 (volume), 208 (annual net growth) and
232 (annual removals). All three measure merchantable bole wood of growing-stock
trees at least five inches in diameter at breast height, in cubic feet or cubic
feet per year. A measure can span several files with disjoint state selections.

```bash
python3 -BI ingest/fia_counties.py "$DATA"/area.json "$DATA"/volume.json \
  "$DATA"/growth.json "$DATA"/removals.json
```

The reader checks inventories, database versions, sampling errors and publisher
totals before writing CSV to stdout. Keep `fia_fips` and `evaluation` as text.
Historical county codes may have no match in a current map. `all_` columns are
reported totals, including any unclassified ownership. Read `_se_pct` as relative
sampling error and `_plots` as supporting plot count. Blank cells lack an estimate.
Growth and removals can have support where current acreage is missing.

County totals cannot establish a tract boundary, harvest rights or a stand
inventory. This offline screen does not admit data to the mirror or establish
the remeasurement support required for Sabine Pine.

## What else can I check for each timberland area?

[The public landscape screen](../../ingest/timber_screen.py) joins a priority CSV
to county summaries stored on the external data disk. Set `DATA` to the existing
project directory there. Keep raw GIS inputs, processing scratch space and
outputs on that volume. The prepared snapshot includes an offline map at
`national/index.html` and its capture manifest at `national/sources.json`.

```bash
python3 -BI ingest/timber_screen.py "$DATA/us-timberland/atlas/major-areas.csv" \
  "$DATA/national/results"
```

The priority CSV adds a `matches_2024_code` flag to the FIA columns above.
The reader selects county layers from `results` and joins by exact five-digit
county code. It accepts a subset of the layers. Blank cells mean unknown and
an observed count of zero stays zero. Keep the FIA sampling errors and plot
counts with any comparison.

TreeMap estimates describe supported 30 m forest pixels. LCMS change acres
span the mapped landscape, including land outside FIA timberland. A 3DEP
footprint hit indicates coverage at a sample point. Ownership classes,
easement intersections and Maine parcel counts cannot establish title.

For a haul scenario, supply both `--usd-per-mile` and `--payload-tons`.
The estimate prices both legs over the mapped in-state primary and secondary
road network to an EPA sawmill candidate. It excludes the two reported gaps
between reference points and roads. Verify access, road restrictions, mill
operations and delivered prices before using a route for a real sale.

## How closely does mapped removal follow a recorded treatment?

[Compare annual LCMS class 9 counts](../../ingest/treatment_timing.py) around each
FACTS calendar completion date. Use the mounted snapshot from the previous
section. Add `--records` for activity IDs and counts, or `--pooled` to combine
completion years within each activity group.

```bash
python3 -BI ingest/treatment_timing.py "$DATA/national/treatments.csv" \
  --sha256 fdecf837a0e10d663839d43e8189bd280ff1d3aac7bb650d3186e82e912d6254
```

The reader checks all IDs before selecting the 288 records completed in
2023–25. Four describe natural changes. Each year uses its own supported
pixel count. A blank means the observation or comparison is unavailable.
`half` means class 9 covers at least half those pixels. Each pair compares
the completion year with one adjacent year on the same records.
In the fixed 2023–25 window only the 125 activities completed in 2024
have the previous year, completion year and following year.

Of the 36 clearcuts completed in 2024, 14 met the threshold that year alone,
14 in both 2024 and 2025, four in 2025 alone and four in neither year. For
the 73 commercial thinnings the respective counts were seven, zero, four
and 62. These signals can recur within one polygon. Avoid adding annual
counts or treating the comparison as a measure of harvest accuracy.

Open `national/overlap.html` on the data disk to see which 30 m locations
were flagged in both years. The [cell reader](../../ingest/treatment_overlap.py)
reproduces the cohort export. Add `--records` for all 1,357 activities.

```bash
python3 -BI ingest/treatment_overlap.py "$DATA/national"
```

Each row counts distinct locations within the named group. Groups overlap.
For example, `cells_011` counts locations with support in all three years
and a removal classification in 2024 and 2025 only. Pair columns use support
in both named years. The archive has 397,831 distinct locations, including
20,367 found in multiple activity records. Among the 14 clearcuts above
that met the threshold twice, 1,308 of 1,317 locations flagged in 2025
were also flagged in 2024. This comparison cannot establish a second harvest.

## How do I check that a held-out plot stays out of a growth fit?

Run the [synthetic pair replay](../../e2e/wp05_fiapair.sh) from the repository
root. It uses RCH and the committed revision. The second command reads the
same three files in the growth workspace.

```bash
bash e2e/wp05_fiapair.sh
rch exec --require-remote --base "$(git rev-parse HEAD)" --clean-overlay --no-overlay -- \
  cargo test -j 2 --locked --target x86_64-unknown-linux-gnu -p fforest-growth --test fia_pair_crossing
```

In the [invented visits](../../ingest/crates/fforest-ingest/tests/fixtures/fiapair/mod.rs),
five pairs meet the initial screen. The [compiler](../../ingest/crates/fforest-ingest/src/compile/fiapair/mod.rs)
holds out one pair and excludes two earlier pairs from the same plot lineage.
The two training pairs retain a zero and a negative diameter change. The
growth test also accounts for one death, two removals and one missing status.
The replay writes 12 checks to `target/e2e/wp05_fiapair.ndjson`. The
three [reference files](../../ingest/crates/fforest-ingest/tests/golden/fiapair)
contain synthetic observations only.

Eligibility depends on planted loblolly at the **previous** visit. A clearcut
can change the next forest type. The plot stays in the study and its earlier
visits stay out of training if it belongs to the holdout.

The [ingestion tests](../../ingest/crates/fforest-ingest/tests/mfia.rs) check
which prior condition and sampling share go with each training tree.
The [growth tests](../../crates/fforest-growth/tests/mfia_training.rs) supply
invented prior conditions independently. The three standard files contain
the current forest type. Using them alone cannot reconstruct the earlier
type or the sampling shares. The earlier inputs stay in quarantine until
there is an approved way to supply them to a live model.

```bash
rch exec --require-remote --base "$(git rev-parse HEAD)" --clean-overlay --no-overlay -- \
  cargo test -j 2 --locked --target x86_64-unknown-linux-gnu --manifest-path ingest/Cargo.toml -p fforest-ingest --test mfia
rch exec --require-remote --base "$(git rev-parse HEAD)" --clean-overlay --no-overlay -- \
  cargo test -j 2 --locked --target x86_64-unknown-linux-gnu -p fforest-growth --test mfia_training
rch exec --require-remote --base "$(git rev-parse HEAD)" --clean-overlay --no-overlay -- \
  cargo test -j 2 --locked --target x86_64-unknown-linux-gnu -p fforest-growth --lib -- fit::mfia::
```

The [model tests](../../crates/fforest-growth/src/fit/mfia/tests.rs) use
40 synthetic counties. They recover a known height curve from site trees
and measured stems. For new trees, the model estimates a count over the
sampled share of a condition. Each county sits out a turn so the tests
can compare its predicted counts with rates calculated from the other
32 counties. The example checks how the equations behave on invented data.

The mortality and survivor-growth fits use separate sets of trees. A
recorded death or removal contributes to the mortality calculation.
For growth the tree must have survived to the next measurement, and its
diameter may have stayed the same or fallen. The solver needs a sourced
measurement error and bark ratio. The values in the tests are synthetic.
The five longer release tests include the [diameter checks](../../crates/fforest-growth/src/fit/mfia/diameter/tests.rs)
and a [prediction comparison](../../crates/fforest-growth/src/fit/mfia/tests/predictions.rs).
Save the output in a new folder so you can check it again without fitting the
models. The [offline reader](../../e2e/wp05_mfia.py) needs Python 3.10 or
later and `b3sum`. Keep the tests in serial order.

```bash
set -o pipefail
run=$(mktemp -d) &&
rch exec --require-remote --base "$(git rev-parse HEAD)" --clean-overlay --no-overlay -- \
  cargo test -j 2 --locked --release --target x86_64-unknown-linux-gnu -p fforest-growth --lib -- \
  --ignored --test-threads=1 --nocapture fit::mfia:: 2>&1 | tee "$run/mfia.log" &&
  python3 -BI e2e/wp05_mfia.py --console "$run/mfia.log"
```

The reader checks each named test and its result. It compares the four
model files, both runs of the mixed-stand projection, the diameter and
selection diagnostics and all 300 mortality trials with the
[saved experiment](../timberland/README.md#what-the-four-equations-selected).
It reports 2,539 matching output records. A long file or trial spans
several records. This measures repeatability on the synthetic panel.

With NumPy installed you can also [refit the mortality models](../../e2e/wp05_selection_fit.py)
from the same log. This step regenerates the training and evaluation
panels and repeats the search across 118,500 candidate fits.

```bash
python3 -BI e2e/wp05_selection.py --console "$run/mfia.log" --refit-path
```

The compiler takes reviewed measurements and county weather. Public county
totals cannot supply individual observations. A live fit still requires
pinned state snapshots, reviewed field mappings and approved exchange.

## How do I replay the estimation and recovery probes?

Run both commands at the repository root. Each uses RCH to build the
committed revision and runs the probes beside their inputs on the worker.

```bash
bash e2e/wp05_fit.sh
bash e2e/wp05_recover01.sh
```

The first run checks 11 cases, including the variance of a population
estimate, survival over 7.1 years and the refusal of held-out training plots.
The positive-only comparison runs separately with the test feature enabled.
The second run checks five replicates each for ordinary growth, zero growth,
low growth, changed measurement height and mortality dependence. It also
registers a run slot in a temporary directory, checks that a duplicate is
refused and reads the repository registries. It files no gate record.

Inspect `target/e2e/wp05_fit.ndjson` and `target/e2e/wp05_recover01.ndjson`
after a successful run. Set `E2E_LOG` per command to choose a different
path. The runner prints the directory containing the exact commands and
raw worker output. These small synthetic runs check the computation.
The [full recovery experiment](../../docs/timberland/README.md#what-the-growth-experiment-establishes)
uses 100 replicates per arm. Run `python3 -BI e2e/wp05_replay.py` to
audit all 500 retained outcomes without rebuilding the models. A gate
record still requires a registered host.

## Can I measure a captured FIADB ZIP without unpacking it myself?

Yes. Use the [capture reader](../../ingest/fiadb_capture.py) on the data host with
a reviewed Week-1 `--handoff` export and its expected SHA-256. Choose a public
`usfs.fiadb` release by its exact manifest label. Use existing scratch space
outside the capture root and set the maximum expanded size in bytes.

```bash
python3 -BI ingest/fiadb_capture.py --root "$root" --handoff "$handoff" \
  --handoff-sha256 "$handoff_sha256" --release "$release" --state TX \
  --scratch "$scratch" --max-member-bytes "$limit" --evalid "$evalid" \
  --sqlite3 "$sqlite3_path" --sqlite3-sha256 "$sqlite3_sha256"
```

The reader checks the selected status, receipt, terms and ZIP in `mirror/week1`.
It accepts one nonempty stored or deflated member and never uses an archive
name as a destination. It removes the scratch database before printing results.
A pending, protected, ambiguous or changed release stops the run. The command
reads no custody payloads and makes no network requests.

The first run gives provisional counts and the uncompressed `snapshot_sha256`.
The separate `capture.archive_sha256` identifies the downloaded ZIP. Supply
`--sha256 "$member_sha256"` to check an independent member pin. Add the
[growth selection flags](#how-many-of-those-visits-support-growth) to measure
the same release against a reviewed county map. The reader relies on the
pinned export for the capture review. It does not verify the entire mirror.

## How many planted loblolly visits are in one FIADB evaluation?

Use [the provisional counter](../../ingest/fiadb_counts.py) with Python 3.11+ and a reviewed
`sqlite3` CLI supporting safe mode, JSON output and `pragma_table_list`. Run on the data
host under the account authorized to read the file. Keep protected data in custody.
Use the standalone, uncompressed state database. Obtain its expected SHA-256, the
approved executable path and its SHA-256, and the evaluation ID from the reviewed inputs.
The database digest covers the **SQLite member** inside the download.

```bash
python3 -BI ingest/fiadb_counts.py "$database" --state TX --evalid "$evalid" \
  --sha256 "$member_sha256" --sqlite3 "$sqlite3_path" --sqlite3-sha256 "$sqlite3_sha256"
```

Read `county_clusters` and `valid_2015_2025_pairs` together. The
[shared query](../../ingest/crates/fforest-ingest/src/sources/fiadb_counts.sql) counts distinct
current plots assigned to the evaluation with a planted loblolly condition
(`STDORGCD=1`, `FORTYPCD=161`), a prior key and a measurement year in 2015–2025.
Two qualifying conditions on the same visit count once. The state totals include
all eligible counties in the supplied state. There is no East Texas or West Louisiana
geographic filter. The result includes the pins, SQLite version and query digest.

A valid evaluation can have zero qualifying visits. A missing or mismatched evaluation,
conflicting visits, an invalid county or a database with journal sidecars stops the
command without a report. Evaluation IDs, state codes and measurement years use integer
or decimal text cells. A binary year cannot qualify a visit, even if its bytes look
like a year. A qualifying county code must be stored as an integer from 1 to 999.
The command runs read-only and emits no plot keys or coordinates.
Run `python3 -BI tests/test_fiadb_counts.py -v` to exercise generated databases locally.

These counts are provisional under BD-099. Even 20 Texas counties and 200 visits leave
the county roster, §14 pair eligibility, pinned growth edition and price evidence
for separate review. This command neither admits a release nor issues a wedge verdict.

## How many of those visits support growth?

For Texas or Louisiana, add a reviewed selection file and its expected SHA-256 to
the same command. The selection ties the uncompressed database to a release date,
volume edition, growth evaluation and county map. Obtain both pins from the review.

```bash
python3 -BI ingest/fiadb_counts.py "$database" --state TX --evalid "$evalid" \
  --sha256 "$member_sha256" --sqlite3 "$sqlite3_path" --sqlite3-sha256 "$sqlite3_sha256" \
  --growth-selection "$selection" --selection-sha256 "$selection_sha256"
```

The selection is a UTF-8 JSON object of at most 64 KiB. This small example shows
the shape only. Supply the actual digest, date, evaluation and full reviewed roster.

```json
{
  "state": "TX",
  "snapshot_sha256": "<SHA-256 of the SQLite member>",
  "evalid": 482023,
  "effective_release": "2026-02-01",
  "volume_edition": "NSVB-2023-09",
  "counties": {"48403": "east_tx", "48453": "other"}
}
```

Use five-digit FIPS keys. Each county is `east_tx` or `other` in TX, and `west_la`
or `other` in LA. An unlisted provisional visit stops the calculation. The selection
supplies the release, edition and geography. The command cannot independently
verify those facts with the publisher.

The [growth query](../../ingest/fiadb_growth.sql) checks the selected population's unique
key against `POP_EVAL_TYP` for `EXPGROW`. It compares the original visits with those
having a positive numeric `PLOT.REMPER`. The [FIA field guide](https://research.fs.usda.gov/sites/default/files/2023-11/wo-fiadb_user_guide_p2_9-1_final.pdf#page=68)
explains why a previous plot key alone does not establish a growth interval.
Missing and nonpositive periods appear separately in `excluded`. Conflicting
periods, text and binary values stop the report.

Read `statewide` and `region` separately. In a generated example, ten missing
and two nonpositive intervals reduced 20 counties and 200 visits to 19 counties
and 188 pairs. The `tx_shortfall` was one county and 12 pairs. Zero shortfalls
cover only the two Texas count thresholds. Louisiana has no assumed threshold.
The result carries no TTPT price evidence, mirror approval or gate decision.

## Which counties still contribute after the growth check?

Add `--county-support` to the growth command above or to `fiadb_capture.py` with
the same growth selection. The report adds two sorted lists of five-digit FIPS
codes. `county_support.statewide` includes each county with a qualifying pair,
and `county_support.region` is the East Texas or West Louisiana subset. A county
loses its place when its last eligible visit drops out. The lists contain no
plot identifiers, coordinates or per-county pair totals.

To use these lists in Rust, retain the exact report bytes and the SHA-256
recorded independently when they left quarantine. The
[wedge verifier](../../crates/fforest-verify/src/gates/wedge01/growth.rs) checks the
report, reviewed selection and SQLite member against their respective pins.

```rust
use fforest_verify::gates::wedge01::{FiaCountSummary, PinnedGrowthReport};

let tx = PinnedGrowthReport {
    bytes: &report_bytes,
    report_sha256,
    selection_sha256,
    snapshot: &tx_member_pin,
};
let counts = FiaCountSummary::from_growth_reports(tx, None)?;
```

The second argument accepts a Louisiana report as `Some(la)`. Texas supplies
the statewide thresholds. Louisiana contributes only its western subtotal.
Use the same checked member pins when evaluating the wedge. See the
[evidence requirements](../../crates/fforest-verify/CONTRACT.md#forest-support-for-sabine-pine)
for the state releases, volume edition and remaining price inputs.

## How do I check suppression in a Texas timber price issue?

The price check counts **stumpage cells**. Suppose two products each have
two regional prices. If both rows contain one published price and one
suppressed price, quarantine marks both rows redacted. The price test sees
two suppressed cells out of four. Exactly half is within the limit.
Unavailable prices stay in the denominator. Delivered prices stay out.

The [ingest library](../../ingest/crates/fforest-ingest/src/sources/southern_prices/ttpt.rs)
offers this calculation for a single admitted Texas Timber Price Trends (TTPT)
issue. Inside the mirror role, call `SouthernAdmissionReport::ttpt_stumpage_counts`
with the configured account UID, registered dialects, parse options, reviewed
text SHA-256 and expected row keys in ID-column order. The method checks the
PDF and conversion against the issue pins and returns counts and digests.
See the [input requirements](../../ingest/crates/fforest-ingest/CONTRACT.md#southern-stumpage-prices).
The reader expects a reviewed pipe-delimited layout. There is no bundled
publisher dialect or live issue selection.

For Sabine Pine, preserve both expected calendar positions even when one
is pending. Cite the checked issue or suspension notice for each available
position in calendar order. The [decision record](../../crates/fforest-verify/CONTRACT.md#price-support-for-sabine-pine)
keeps the cell counts and total for each observed issue so readers can
recompute the share. A pending position has no price digest. An observed
issue with no cells supplies no positive evidence. Louisiana reports remain
separate validation evidence.

## Can I run the PDF conversion inside the mirror?

On a Unix mirror host, the [ingest converter](../../ingest/crates/fforest-ingest/src/mirror/pdf.rs)
runs Poppler's `pdftotext -layout` on the captured bytes. Supply the configured
mirror account UID, a reviewed `OraclePin` for the absolute executable path,
exact version number and SHA-256, and the byte limits and timeout for the issue.

```rust
use fforest_ingest::mirror::pdf::PinnedPdfText;
use fforest_ingest::sources::southern_prices::admit_southern_issues;

let converter = PinnedPdfText::new(mirror_uid, &pin, limits)?;
let report = admit_southern_issues(&manifest, &captures, &prior, &converter, &pin)?;
```

The same converter works with `stage_and_classify_presale` for Washington and
British Columbia packages. A damaged package produces a nonqualifying manifest.
An unverified converter or a different account stops staging. See the
[fixture instructions](../../ingest/crates/fforest-ingest/CONTRACT.md#pdf-layout-conversion)
to exercise both paths without fetching a publisher document.

## How do I check the forecast inputs against the mirror?

The Python bootstrap registrar can check its forecast inputs against an existing Week-1 capture.
As the `fforest-mirror` account, select a manifest covering the releases you want to verify. With
the store root in `$root`, the chain in `$chain` and its information sets in `$info_dir`, run

```bash
inputs_dir="$(mktemp -d)" &&
python3 -I tools/week1/capture.py --root "$root" --manifest "$manifest" \
  --bootchain-inputs > "$inputs_dir/contents.json" &&
python3 -I tools/bootchain/bootchain.py verify --chain "$chain" --info-dir "$info_dir" \
  --bd115-receipts "$inputs_dir/contents.json"
```

`--bootchain-inputs` reads the store without fetching. It requires current selection approval,
verification dates and terms URLs, and checks that each recorded tier still agrees. Use
`--verify-only` for an offline rehash if approval has been withdrawn. A successful export emits a sorted,
deduplicated array of **current captured content** hashes. Pending releases or damaged records
return diagnostics and a nonzero exit. The same array works with `archive-drill --bd115-receipts`.
Keep the array with the corresponding chain and source evidence. Later exports can change when
a publisher revises a release. The array checks membership only. Proving availability at forecast
time still requires a witness.

To rehearse the retrospective drill with synthetic outcomes, run

```bash
gold=tools/bootchain/goldens
python3 -I tools/bootchain/bootchain.py archive-drill \
  --archive-dir "$gold/archive" --ids-csv "$gold/ids.csv" \
  --bd115-receipts "$gold/bd115_receipts.json"
```

For owner data use the frozen `ids.csv`, one `<stream_id>.csv` per listed stream and the corresponding
capture array. Give WA DNR and BCTS the same lane ID for a joint auction study. The drill combines
their rows **before** balancing the quarters. It keeps the earliest sales by date and outcome ID,
breaking ties by stream ID. A sale ID may recur in the other market, but only once per stream.
Use `YYYY-MM-DD` dates in the stated calendar quarter. A missing file or invalid row stops the drill
with `FFOREST-REF-218` even when balancing would have dropped the row.

The [example CSV](../../tools/bootchain/goldens/archive/bc.bcts.auction.csv) includes the eight transcription
columns plus `baseline_score`, `forecast_score` and `span`. Supply both scores on a common scale across
the lane. For constant spans, `--spans-json` accepts a canonical JSON object keyed by stream ID.
Per-row spans take precedence. A missing span leaves the breach rate undefined and the lane descriptive.
With raw outcomes alone, the drill can compare persistence to the prior mean within each stream
for diagnosis. It leaves mixed-unit prices unpooled. The drill spends no prospective resolutions.

To exercise the handoffs without a mirror account, run these from the repository root.
The deadline rehearsal needs Python with SQLite serialization support. The other two
commands use RCH for Rust, and the wedge check also uses `b3sum`.

```bash
bash e2e/week1_close_witness.sh
bash e2e/wedge_evidence_join.sh
bash e2e/week1_forecast_inputs.sh
```

The first command interrupts and restarts a fixture close, then checks whether the
original two-week deadline survives a reopen and a restore. The second uses synthetic
SQLite rows and price tokens to check county support and the last two expected
issues. A `match` means the observed outcome agrees with the fixture, including
expected refusals. The third replays staged releases in a scratch forecast registry.
Two Washington sales have identical bytes, so their shared digest alone cannot
identify the sale once both have been imported. None of these commands records a
live gate or starts the Week-1 clock.

Add `--require-pairable` to `verify` before comparing scores. Every forecast must cite
an earlier baseline or reference in its batch with the same information set. Ordinary
verification also lists differences in question or scoring rule under `unpairable_224`.
The frozen example illustrates why this matters. Its PPI forecast at sequence 4 cites the
BCTS auction baseline at sequence 2. The chain is intact, but both fields differ, so
`--require-pairable` returns FFOREST-REF-224 (exit 3).

## How do I register a forecast and its baselines?

Use `register` to write one local batch of Week-2 price forecasts. This
[sample batch](../../tools/bootchain/registration.json) compares a TTPT forecast
with a persistence baseline. Try it in a temporary directory from the repository root.

```bash
run_dir="$(mktemp -d)" &&
gold=tools/bootchain/goldens &&
python3 -I tools/bootchain/bootchain.py register --batch tools/bootchain/registration.json \
  --chain "$run_dir/forecasts.ndjson" --ids-csv "$gold/ids.csv" \
  --bd115-receipts "$gold/bd115_receipts.json" &&
python3 -I tools/bootchain/bootchain.py verify --chain "$run_dir/forecasts.ndjson" \
  --info-dir "$run_dir/info" --ids-csv "$gold/ids.csv" \
  --bd115-receipts "$gold/bd115_receipts.json" --require-pairable
```

The two lines match the first two lines of `golden.ndjson`. Both appear in
`deferred_seqs` because this command makes no push and issues no witness receipt.

For a new batch, use your own chain path, frozen `ids.csv` and the Week-1 content
array described above. Write ordinary JSON following the sample. The registrar
produces canonical P-8 bytes and the `info/` files beside the chain.

- Give each batch its own unsigned 64-bit number. Each question supplies a source,
  method edition, target window in Unix microseconds, horizon in days, registration
  rule, scoring rule and the content hashes actually read. The stream selects
  the series, resolver, lane and region from a single frozen row.
- Put all `Baseline` or `Reference` records first in each question. Each following
  candidate cites all of them. Use another question group if the inputs or
  comparator set differ. Supply the actual procedure digest for each record.
- The command covers raw regional price forecasts for the stated window under
  `FirstPublicationHashed`. Supply a Normal, LogNormal, Uniform, Bernoulli or Dirac
  law. Dirac requires an exact quantity and basis digest. An auction also needs
  `status_p` in the declared status order. Native import checks the basis in CAS
  and verifies the witness signature.

Keep the returned line digests. To detect an edit to an unwitnessed last line,
pass the previously saved head to `register --expected-head` when adding the
next batch. After a daily push, use its `receipt_digest`. Retrying an identical
batch with its original predecessor leaves the chain unchanged, even after a
receipt. Reusing the number with changed records fails. Each registration checks
the supplied inputs against the current capture array and earlier information
files against their own committed digests.

## How do I verify forecasts after a publisher revises an input?

Keep one private capture directory per chain. Pass `--batch-receipts` from the first
registration onward. Set `$today` to the Week-1 `--bootchain-inputs` export used to
prepare this batch, and `$captures` to a directory outside the witness repository.

```bash
python3 -I tools/bootchain/bootchain.py register --chain "$chain" --batch "$batch" \
  --ids-csv "$ids" --bd115-receipts "$today" --batch-receipts "$captures" &&
python3 -I tools/bootchain/bootchain.py verify --chain "$chain" \
  --info-dir "$(dirname "$chain")/info" --ids-csv "$ids" \
  --batch-receipts "$captures" --require-pairable
```

Batch 7 saves the sorted, deduplicated export in `$captures/7.json`. Register batch 8
with its own export. If a price changed overnight, each batch can now cite the version
it used. Combining the lists would let a withdrawn price pass the later check.
The verifier reports the batch numbers in `verified_capture_batches`. A missing file or
an input absent from its batch's list stops verification with FFOREST-REF-218.

For a retry, supply the original batch and its original export. The registrar refuses
to replace a different saved list. For an existing chain, copy each retained export
to its batch number before enabling the option. If those exports are lost, the chain
alone cannot reconstruct them. Keep the original publisher receipts with your records.

Pass the same `--batch-receipts "$captures"` before `--token-hook` on `daily-push`,
including recovery. It checks the whole local chain before contacting the witness.
Only the chain goes to Git. Its information digests commit to the cited inputs.
The full capture lists remain operator-supplied evidence and cannot prove when
the publisher made a file available.

## What if a forecast or receipt write runs out of space?

Keep the chain in a writable directory as a regular file with a single name.
Allow space for a second complete copy. The registrar locks the chain, writes
and syncs the new copy beside it, then replaces the path after rechecking the
previous bytes. Readers should reopen the path to see a new batch or receipt.
Symbolic links and hard links to the chain are refused.

If a write fails, restore space and verify the current head. Repeat the same
registration with its original inputs. A complete capture or information file
may already be there. If the witness accepted a push before the receipt write
failed, use the reported commit with [daily push recovery](#how-do-i-recover-a-daily-push-if-the-witness-reply-is-lost).
This protects against a partial write. Power-loss recovery depends on the filesystem.

## Did the forecast reach the witness in time?

Run `verify` with `--availability "$availability"` to compare each forecast's first covering
receipt with the outcome's earliest publication time. The [example availability file](../../tools/bootchain/goldens/availability.json)
uses forecast sequence numbers as keys and Unix microseconds as values inside each row.
For a strict registration, the committed window start still applies when publication time
is unknown. A receipt at the cutoff is already late.

Check the report even on exit 0. The verifier lists late registrations in `ineligible_225`,
forecasts awaiting a covering receipt in `deferred_seqs`, and covered availability-rule
forecasts with no supplied publication date in `missing_availability`. None of those lists
proves that a forecast is eligible for a gate.

## How do I recover a daily push if the witness reply is lost?

Use a dedicated Git repository for the chain. Start with an empty repository or
continue from the last received commit. Keep `info/` beside the chain or pass
`--info-dir`. The owner's `daily-push` checks the chain and those files, then sends
one commit containing only the chain. It refuses unrelated commits and multiple push
destinations. The witness ref must be readable at the push destination.

Pass the latest local line digest to `--expected-head`. Put `--token-hook` last.
The registrar calls the hook with the manifest digest, commit ID and ref name.
The hook must retrieve the original token for that commit and ref and return JSON
with `token_hex`, `at_lo_us` and `at_hi_us`. Both times must equal the token's receive
time. The Rust importer verifies the signature against the registered witness key.

If the hook fails, retry the same command while the chain is unchanged. If another
batch arrived, save its last line digest as `local_head` and use the full commit ID
from the refusal as `received_commit`. With the same repo, remote, ref and hook,
run the following recovery command.

```bash
python3 -I tools/bootchain/bootchain.py daily-push --repo "$chain_repo" \
  --chain-rel forecasts.ndjson --remote origin --refname refs/heads/bootchain \
  --expected-head "$local_head" --resume-commit "$received_commit" \
  --token-hook "$witness_hook"
```

Recovery makes no push. It checks that the received commit still heads the ref
and that its chain is an exact prefix of the local file. It appends one receipt
for that prefix only. If `deferred_seqs` lists later forecasts, run `daily-push`
again without `--resume-commit` and use the returned `receipt_digest` as the new
`--expected-head`. The registrar refuses a duplicate recovery or a concurrent edit.

To try the handoff without publisher access, run
`python3 -I -m unittest discover -s tools/week1 -k BootstrapInputsTests -v`. This captures three
fixture sources on loopback and checks the frozen chain and archive results.

## How do I recheck the archive when importing the forecast chain?

The [Rust importer](../../crates/fforest-ledger/examples/bootchain_import.rs) can register
forecasts in the public real-world ledger. Run the built executable on the prepared
data host with the intended writable store, imported snapshots, storage evidence,
resolver configuration and witness keys. Give it a directory containing the exact
witnessed chain as `chain.ndjson` and the corresponding `info/` files.

To recheck the retrospective evidence, use the same three inputs you supplied to
`archive-drill`. The receipts file here is the archive's Week-1 content array.

```bash
"$bootchain_import" "$chain_dir" --store "$store" --keys "$witness_keys" \
  --remote "$witness_remote" --archive-dir "$archive" --ids-csv "$ids" \
  --bd115-receipts "$archive_receipts"
```

The importer opens one CSV per frozen stream and checks every citation, including
rows dropped when balancing quarters. It checks that dates fall in the stated
quarter, values and optional scores are finite, and any supplied span is positive.
It checks each forecast's resolver, lane and
region against one row of `ids.csv`. A mismatched stream, market or citation stops
registration with FFOREST-REF-218. The `archive_streams` list identifies the streams
checked. Review `imported`, `already_present`, `deferred_seqs` and `ineligible`
separately. Omit all three archive flags to import without the retrospective check.
The importer does not recompute the drill statistics or authenticate the source files.

Run `python3 -I planning/tools/m0_inventory.py` from the repository root with Python 3.11 or later for a
read-only JSON inventory. It reports M0 commands by family and kind, lists locked names and highlights
prepare, admin and commit operations. See `known_ingest_effects` for output files and possible CAS writes.
The effects list is advisory. The inventory also shows the full M0 exit roster alongside registered runs and
historical exports. Dispatch placement describes the generated surface. Only the gate verification and
milestone review can establish qualification.

To inspect an existing store, use the following examples.

```bash
cargo run -p fforest-cli --bin fforest -- --help
cargo run -p fforest-cli --bin fforest -- ledger head --store /path/to/store --world shadow:tenant --json
cargo run -p fforest-cli --bin fforest -- ledger verify --store /path/to/store --world shadow:tenant --json
cargo run -p fforest-cli --bin fforest -- ledger cas verify FULL_DIGEST --store /path/to/store --world shadow:tenant --json
cargo run -p fforest-cli --bin fforest -- ledger cas get FULL_DIGEST --store /path/to/store --world shadow:tenant --json
cargo run -p fforest-cli --bin fforest -- ledger cas get FULL_DIGEST --store /path/to/store --world shadow:tenant --offset 4096 --length 256 --json
cargo run -p fforest-cli --bin fforest -- claim refclass list --world shadow:tenant --json
cargo run -p fforest-cli --bin fforest -- units cards --from Mass:scale.v1:Green --to Mass:scale.v1:OvenDry --world shadow:tenant --json
cargo run -p fforest-cli --bin fforest -- substrate status --closure Main --world shadow:tenant --json
cargo run -p fforest-cli --bin fforest -- substrate scope status --world shadow:tenant --json
```

Use the actual stored world and full lowercase digest. `--cell 1` or a canonical name such as `CELL-EVID`
selects one ledger cell. Verification and CAS reads accept `--max-bytes`; the default is 64 MiB per CAS
root, and rendered CAS payloads are capped at 64 MiB. Sim and Replay selections recover their complete
metadata from committed headers. With `--length`, CAS get verifies the entire object and renders
up to the requested number of bytes beginning at `--offset` (default zero). For an object over
64 MiB, set `--max-bytes` to cover its full length even when reading a small range. Real reads require an explicit `--world real:<tenant>` flag.

M0 output is a canonical JSON payload or registered refusal followed by one newline. CAS get returns verified
payload bytes encoded as hexadecimal. An absent requested root is a stale reference (217/exit 6); a missing
retained child is integrity damage (218/exit 8). Resource limits exit 4 without mislabeling data as corrupted.
The [CLI contract](../../crates/fforest-cli/CONTRACT.md) describes these boundaries and the remaining command surface.

After changing registered adapters, regenerate and check the derived surface:

```bash
cargo run -p xtask -- gen verbs
cargo run -p xtask -- check-generated
```

## Does a simulated harvest reach the company books?

No. Today, Forestry calculates cash locally. [Stand pricing](../../crates/fforest-market/src/value/stand_cash.rs)
looks up the USD version 0 scale and keeps the money basis (price level, tax and financing) with each amount.
Before the first valuation it [checks the digests, rounding laws and currency scales](../../crates/fforest-core/src/money/fa_laws.rs) against
[three tables copied from FrankenAccounting](../../crates/fforest-core/tests/golden/money/fa_tables.sha256) at
`b91345bc`. The [dependency check](../../crates/xtask/src/runtime_ids.rs) rejects FA packages in both workspaces.
The [settlement comparison](cruise-and-timing.md#would-different-crew-bills-and-timber-receipts-change-the-plan)
accepts simulated expenses and receipts in FA's amount format. The
[scratch comparison](policies-and-episodes.md#follow-the-deliveries-into-a-disposable-accounting-book)
also runs the native CLI with synthetic sales and a disposable journal.
It never opens an existing company book.

The [plan](../../COMPREHENSIVE_PLAN_FOR_FRANKEN_FORESTRY.md) separates two steps.

- **M1, §34.2** tests a specific `fa` executable on a scratch book. It checks replay, historical balances and
  bundle integrity. Retrieving the source alone cannot qualify that executable.
- **M4, §25** gives FrankenAccounting sole authority over booked balances. Forestry keeps load detail, quantities
  and estimates. For a real harvest it prepares monthly summaries with workpapers, independent evidence and
  human review. The bridge sends approved requests through `fa --json`. If a reply is lost, it reconciles the
  original key before retrying. Pending requests stay in a signed outbox and simulations stay unbooked.

## Inspect the offline field atlas

With the data drive mounted, open `/Volumes/USBNVME16TB/franken_forestry/index.html`.
On a copy, open `index.html` at its root. **Guide & data** leads to the methods,
downloadable tables, checksums and the exact source archive for that edition.
The large imagery, lidar and satellite files stay on the drive.

Use **National map** to rank reporting areas across 40 states. Open
**US coverage** and select **Both tests** to see where the seven grids,
a lidar footprint and a road route coincide with four inventory estimates
at or below 20% relative sampling error. [Twelve areas meet both tests](../../docs/timberland/README.md#where-do-the-national-data-meet-both-tests).
The layers can cover different ground within an area. The
[national checks](../../docs/delivery/artifacts/1b5186e622818227c3efa5d1102aadfe03c29ab337896f211bd0ef1b73771d59) trace the numbers back to
the 12 FIA reports and 13 spatial summaries.

The detailed observations cover 88,512 distinct mapped acres in two states.
Use **Find activity** on narrow screens or the search box on the left to
look up these examples.

- Select `4524870010602` and follow a point through 41 satellite years and
  eight flights. The last photo predates the reported completion date.
- Open `4452055010602` to compare changes inside the polygon and nearby.
  The image index fell in both places and fell more outside. Of 1,132
  supported activities, 249 have opposite signs for the interior change
  and the difference from nearby ground.
- Select `4872222010602` to compare the same cross-section in two surveys.
  Only 42 of the 1,357 activities intersect two work units.

The atlas is an observational study. Its map keys come from public activity
polygons. They do not identify ownership, individual FIA plots, harvestable
volume or the cause of a change. The [landbase compiler](../../ingest/crates/fforest-ingest/src/compile/lbsrc.rs)
keeps lidar, canopy height models and 1 m elevation inputs out of MVC-0.
These observations cannot calibrate a stand or certify a simulation decision.

The [publication receipt](../../docs/delivery/artifacts/c7dbff9bb6b5ccf4888cca9db90086e79ee01496a9ce598fc0ceddb971088d3d) covers the
four root files, the full Chrome run and independent Firefox and WebKit
checks of the displayed tables. To [verify a copy](../../docs/timberland/README.md#checking-a-copy-of-the-atlas)
from this checkout with Python 3.11 or later, run

```bash
python3 -BI ingest/atlas_verify_catalog.py /Volumes/USBNVME16TB/franken_forestry \
  --sha256 a5628e7887039018ad976ff8bbfd147dd284eaf372d52956ba47cd09fc8cdf95
```

## Check a detached export

Run `fforest data license-check --json --corpus /absolute/corpus.json --export-path /absolute/export`
with `FFOREST_INGEST_BIN` pointing to the matching `fforest-ingest` executable.
Use a stored corpus manifest and a file or directory that stays unchanged during the check.
Keep the staging and store directories outside the export.

On success, read `staged` in the result. Under `FFOREST_DATA_ROOT` the receipt is
`staging/FMT-DATASRC-1/<digest>/payload.json`. Its `member_digests` list pairs
each relative path with its SHA-256. Nested files and the root `NOTICE.txt` and
`attribution.json` now count toward the receipt, so rechecking a directory
containing them will change its recorded membership. Only the root pair serves
as notice evidence. A single file keeps its basename. Use regular files with UTF-8
names. Links, special files and custody directories fail the check.

The detached check recognizes an exact copy of a restricted T3 source from its
manifest digest. Checking excerpts against source text still requires the mirror
workflow. A successful receipt alone gives no permission to distribute a source.

Run `rch exec --job -- bash e2e/data_oracle_licence.sh --fixture` to exercise
the validator and both executables on synthetic data. Omit `--fixture` to check
the delivery records. Missing `docs/delivery/OPEN-GROW-13.md` or
`docs/delivery/oracle-sbom.toml` leaves the corresponding steps blocked and
returns exit 8. The two runs write separate JSON lines logs under `e2e/logs`
or `E2E_LOG_DIR`. Neither runs FVS.
