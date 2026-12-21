# FrankenForestry website

The site builds the searchable plan from the [project plan](../COMPREHENSIVE_PLAN_FOR_FRANKEN_FORESTRY.md),
the question index from the [README](../README.md), and the refusal examples from the repository registry.
The bid, dispatch and statement examples use the same inputs as the
[timber sale calculator](../tools/timber_sale/). The pine stand is a simulation.
The county and laser figures use public observations. The dispatch landscape
illustrates the example mill capacities and load assignments. Its roads and
mill locations are fictional.

## Build and test

Run in this directory with Bun and Python 3. The browser checks also need Chrome.

```sh
bun install --frozen-lockfile
bun run test
bun run build
python3 -m http.server --bind 127.0.0.1 8787 --directory out
```

In a second terminal, run `bun run smoke http://127.0.0.1:8787` from this directory.
This exercises the figures, plan search, share images, phone layout, keyboard
shortcuts, reduced motion and pages with JavaScript disabled. The dispatch
checks move a truck from the keyboard, close each mill and verify actual shift
totals on both the 3D scene and the map shown when its download fails.
With WebGL disabled, the stand’s numbers still follow the year, the dispatch
map follows the trucks, and a software renderer draws the same survey returns.
The smoke test moves the dividing line and turns the view with the keyboard.
It also checks that each survey remains usable if only its first 24,000 returns arrive.
The static server does not run the production hostname redirects in [worker.js](worker.js).

The build replaces `out/`. To preserve another preview, set `OUT_DIR` to a new
or empty directory and serve that directory instead. The build checks the Markdown
download byte for byte, every internal link and the search index. Share images and
the opening stills live in `media/`. To regenerate them with Chrome, build once,
run `bun run stills --all`, then build again to update their content hashes.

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
