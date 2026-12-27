# FrankenForestry website

The site builds the searchable plan from the [project plan](../COMPREHENSIVE_PLAN_FOR_FRANKEN_FORESTRY.md),
the question index from the [guide](../docs/guide), and the refusal examples from the repository registry.
The bid, dispatch and statement examples use the same inputs as the
[timber sale calculator](../tools/timber_sale/), which the build also zips for download. The dispatch landscape is drawn for
those inputs; its roads and mill locations are fictional.

Eight figures on the front page run the workspace's own Rust compiled to
WebAssembly.

| Figure | Crate | Input |
| --- | --- | --- |
| The acre, the harvest race | `fforest-growth`, `fforest-market` | Forest Inventory plot 55, Sabine County, Texas |
| Tested against the forest | `fforest-growth` | 45 intervals on 25 East Texas plots held out of the fit |
| Cutting a stem | `fforest-market` | Loblolly taper, volume and green weight |
| The county's roads | `fforest-landbase` | 941 miles of Census TIGER/Line roads |
| The mill's scale | `fforest-verify` | Tickets drawn in the browser |
| Seven mistakes | `fforest-core`, `fforest-market` | The refusal catalogue |
| Same bits twice | `fforest-growth`, `fforest-market` | The acre again, and an exact land value |

The build runs the same module in Bun, so the numbers in the copy, the first
paint of each figure and the share cards are the engine's own answers. Timber
prices open at the averages in Texas A&M Forest Service's
[Timber Price Trends](https://tfsweb.tamu.edu/wp-content/uploads/2026/02/TTPT-2025-Nov-Dec.pdf)
for November and December 2025.

The forest behind the headline, the log truck and the loader on the dispatch landing move on
[FrankenSim](https://github.com/Dicklesworthstone/frankensim) physics, compiled to `wasm/machines` from its own crate. Its [source](static/downloads/ff-machines-source.zip) includes the build steps.

## Build and test

Run in this directory with Bun and Python 3. The browser checks also need Chrome.

```sh
bun install --frozen-lockfile
bun run wasm
bun run test
bun run build
python3 -m http.server --bind 127.0.0.1 8787 --directory out
```

`bun run wasm` verifies the committed module, field inputs and
[browser client source archive](static/downloads/fforest-web-source.zip)
against [the release manifest](wasm/release.json). The build performs the same
checks and validates the WebAssembly imports and exports. A normal build
needs neither Rust nor a sibling directory.

The client links the six project libraries listed in its own Cargo manifest.
It is distributed separately from the M0 workspace. Follow the
[rebuild instructions](wasm/SOURCE.md) to extract the client over the pinned
library sources. `bun run wasm path/to/fforest_web.wasm` checks the raw Rust
output, runs Binaryen 125 and compares the result with the shipped bytes.
Neither file is replaced.
With RCH configured for the export, set `FFOREST_WEB_ENGINE` to that directory
and run `bun run wasm --rebuild` to compile and compare in one step.

In a second terminal, run `bun run smoke http://127.0.0.1:8787` from this directory.
Chrome is the default. With the matching Playwright browsers installed, add
`firefox` or `webkit` after the URL. Firefox uses a narrow touch viewport.
The WebGL-disabled pass always runs in Chrome.
This exercises the figures, plan search, share images, phone layout, keyboard
shortcuts, reduced motion and pages with JavaScript disabled. The dispatch
checks move a truck from the keyboard, close each mill and verify actual shift
totals on both the 3D scene and the map shown when its download fails.
With WebGL disabled, the stand’s numbers still follow the year, the dispatch
map follows the trucks, and a software renderer draws the same survey returns.
The smoke test moves the dividing line and turns the view with the keyboard.
It also checks that each survey remains usable if only its first 24,000 returns arrive.
The test serves the real engine with a generic binary content type and
checks that all 45 field comparisons run with a single engine download.
The static server does not run the production hostname redirects in [worker.js](worker.js).

The build replaces `out/`. To preserve another preview, set `OUT_DIR` to a new
or empty directory and serve that directory instead. The build checks the Markdown
download byte for byte, every internal link and the search index. Share images and
the opening stills live in `media/`. To regenerate them with Chrome, build once,
run `bun run stills --all`, then build again to update their content hashes.

## Deploy

`bun run deploy` builds, tests, and runs `wrangler deploy`. Between the tests and the upload,
`bun run carry` ([src/carry.ts](src/carry.ts)) copies into `out/` every hashed file the live site's pages
use that the new build lacks. Most script names change with each build, so without this a page opened
before a deploy could not load the figures it had not yet shown. A page two deploys old is not covered.

## Reproduce the field figures

The four checked-in assets let the site build without access to survey databases.
To reproduce them, start at the repository root and use the
[field guide environment](../docs/timberland/README.md#checking-a-copy-of-the-atlas)
with PyShp 3.2.0 and the retained atlas inputs. The default operation compares
all four files byte for byte without writing to the site.

```sh
python3.13 -Bu web/tools/field_assets.py "$DATA"
```

Pass `--output PATH` to write a new directory for a side-by-side comparison.
The script refuses an existing destination.

- The county map joins the FIA table to 2024 Census outlines by identifier.
  Miami-Dade and Oglala Lakota use updated codes. Twelve reporting areas
  without a corresponding outline still count. The slider compares whole
  percentages against sampling errors rounded up to the next tenth, which
  preserves the result at every slider setting.
- The Sabine view uses the two surveys of FACTS activity `4872222010602`.
  The display samples 60,000 returns per flight from a 160 m square. Phones
  load the first 24,000 from each. The headline uses the 16,781 three-metre
  cells with measurements in both surveys out of 22,156 cells in the footprint.
  The [survey comparison](../docs/timberland/README.md#where-a-second-survey-can-help)
  describes the two acquisition windows and why the observations cannot
  isolate the effect of thinning.

## Refit the growth model and redraw the roads

`wasm/data/growth.json` and `wasm/data/roads.json` are checked in. The scripts
that made them are [fit_growth.py](wasm/tools/fit_growth.py), from the Forest
Inventory and Analysis tables for Texas, and [roads.py](wasm/tools/roads.py),
from the 2025 TIGER/Line files for Sabine County and the 2024 county outline.

The fit uses 173 pairs of visits to 104 plots. Its 4,798 growth observations
come from 3,616 tree histories. A tree can contribute growth in several
intervals. The original JSON keys `fit.plots` and `fit.trees` count intervals
and observations. We reserved 25 entire plots before fitting and kept three
other plots for illustrations. The reserved plots contribute 45 comparisons
in `static/data/held-plots.json`. Ten contribute one interval each, ten
contribute two each and five contribute three each. The median time between
visits is five years. The shortest interval is 1.1 years and the longest is 6.7.

The browser compares predicted and measured basal area at the second visit.
It gives each interval equal weight. The percentage shown as the bound for
half of the predictions rounds the median absolute percentage error **up**
to the next tenth. The current bound of 8.8% covers 24 of 45 comparisons.
At 8.7% only 22 would qualify. The Python fit holds the other trees still.
The browser grows those trees too, so the two predictions can differ.

The routing graph retains five road classes, joins shared vertices and
collapses chains between junctions. It removes self-loops and dead ends under
260 metres except on secondary roads. It has 2,389 nodes and 2,847 edges
covering about 941 miles. The optional wet season assumes that private roads
and trails close from November through April. The Census files supply the
geometry and road classes, with no seasonal closure records.

To compare freshly generated data, point `FIA` and `TIGER` to the archives
named at the top of each script. The refit uses Python 3.10 or newer with
NumPy and SciPy. Its diagnostics count tree histories by following FIA’s
previous-tree links across the loaded visits.

```sh
check=$(mktemp -d)
python3 -BI wasm/tools/fit_growth.py "$FIA" "$check/held-plots.json" > "$check/growth.json"
python3 -BI wasm/tools/roads.py "$TIGER" > "$check/roads.json"
cmp "$check/growth.json" wasm/data/growth.json
cmp "$check/held-plots.json" static/data/held-plots.json
cmp "$check/roads.json" wasm/data/roads.json
cmp "$check/roads.json" static/data/sabine-roads.json
```
