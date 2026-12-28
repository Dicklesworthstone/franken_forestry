/** The home page's six chapters. Every amount in the copy is computed by the model the figure below it runs. */
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { art } from "./art";
import { countyMap } from "./bento";
import * as bake from "./engine/bake";
import { crew, facts, ranked, short } from "./facts";
import * as attempts from "./figures/attempts";
import * as audit from "./figures/audit";
import * as bids from "./figures/bids";
import * as biophysical from "./figures/biophysical";
import * as chain from "./figures/chain";
import * as cruise from "./figures/cruise";
import * as cut from "./figures/cut";
import * as gym from "./figures/gym";
import * as haul from "./figures/haul";
import * as lifter from "./figures/loader";
import * as lorry from "./figures/truck";
import { pulpwood, sawlogs } from "./model/lift";
import { flat, hill } from "./model/rig";
import * as hold from "./figures/hold";
import * as map from "./figures/map";
import * as proof from "./figures/proof";
import * as race from "./figures/race";
import * as roads from "./figures/roads";
import * as rotation from "./figures/rotation";
import * as rules from "./figures/rules";
import * as same from "./figures/same";
import * as scale from "./figures/scale";
import * as stem from "./figures/stem";
import { shapes } from "./figures/lib";
import { escape } from "./html";
import { current } from "./model/dispatch";
import { dollars } from "./model/money";
import sabine from "./model/sabine.json";
import { built, canopy, earns, layers, money, plates, rust, sizes, visit, wall } from "./panels";
import { chapterClose, chapterOpen, figure, icon, range, section, seg, spell, toggle, type Chapter, type Refs } from "./parts";
import { readme } from "./readme";
import { counts, entry, examples } from "./refusals";

const ft = (v: number) => Math.round(v).toLocaleString("en-US");
const { before, after, cells, centers } = sabine.activity;
const metres = (v: number) => v.toFixed(1);
const wins = gym.winners(gym.start);
const moved = Object.entries(haul.best.plan).filter(([load, mill]) => current()[load] !== mill).length;
const better = bake.bucked.best.dollars - bake.bucked.greedy.dollars;
const caught = bake.watched.alarm - scale.FROM;
const turnedDown = bake.refused.map((r) => entry(r.code));
const shortest = Math.min(...bake.routes.map((r) => r.metres[roads.start.month]!).filter((v) => v >= 0));

export const chapters: Chapter[] = [
  {
    id: "grow",
    number: "1",
    label: "Growing and timing",
    short: "Grow",
    icon: "tree",
    colour: "#6fd6a0",
    title: "Grow the stand *before you plant it*.",
    thesis: "The engine grows each tree on its own: empirically fitted to remeasured plots for harvest timing, and mechanistically across thirty species, sloped ground, 3D phototropism, ocean cycles, and coupled storms, fire, floods, and pests. Then it races thousands of thinning and harvest plans against each other and tells you which one pays.",
    tiles: [
      ["Tested on real plots", `Within ${bake.within}`, `on half of ${bake.held.length} forecasts for ${bake.heldPlots} plots, about five years out`, "#proof"],
      ["Best of 4,096 plans", `+$${ft(bake.race.freshGain)}`, "an acre over the usual plan, on futures it had never met", "#race"],
      ["Cut now or hold", dollars(hold.flips.cut), "a tonne is where cutting starts to win", "#hold"],
    ],
    panel: { title: "One plot in Sabine County, *five years later*", body: visit(), note: "Forest Service plot 55, measured in October 2019 and again in February 2025. The engine saw only the first visit." },
  },
  {
    id: "sell",
    number: "2",
    label: "Selling timber",
    short: "Sell",
    icon: "log",
    colour: "#c3e069",
    title: "Compare offers by *what you keep*.",
    thesis: "The highest price per ton can be the one that needs the most cash from you. See what each offer leaves after loggers, truckers and fees, what a second look at the volume is worth, and where to cut every stem.",
    tiles: [
      ["Three bids", dollars(facts.lead, 0), `more from ${ranked[0]!.bid} than from ${ranked[1]!.bid}, on average`, "#bids"],
      ["Volume check", dollars(facts.check, 0), "is the most a second look is worth here", "#cruise"],
      ["Cutting the stem", `+$${better.toFixed(2)}`, "a tree, from better cuts in the same trunk", "#stem"],
    ],
    panel: { title: "Where each bid’s money goes", body: money(), note: "Averages over a light, a middling and a heavy stand on the sample tract." },
  },
  {
    id: "haul",
    number: "3",
    label: "Hauling and getting paid",
    short: "Haul",
    icon: "truck",
    colour: "#ee9f5f",
    title: "Send each load *where it earns most*.",
    thesis: "Mills differ in price, distance and open slots. Find the shortest legal road, fill the slots that pay best, match every ticket to the mill’s statement, and catch a scale that has started to read light.",
    tiles: [
      ["Best plan", `+${dollars(facts.haul, 0)}`, `for the shift, by moving ${moved} of 12 trucks`, "#dispatch"],
      ["Mill statement", dollars(facts.short, 0), "short, on a total that matches", "#audit"],
      ["Light scale", `${caught} loads`, `to catch one that reads ${scale.start.light}% light`, "#scale"],
    ],
    panel: { title: "What each load earns at each mill, in *dollars*", body: earns(), note: "After commission, logging and haul. Ridge pays best and has four slots." },
  },
  {
    id: "measure",
    number: "4",
    label: "Real forests",
    short: "Measure",
    icon: "map",
    colour: "#6cc8f7",
    title: "See the forest *from the air and the record*.",
    thesis: "Two laser surveys of a national forest in Texas, with every tree top in them, and the Forest Service’s own timber estimates for every county in the country. All of it opens offline.",
    tiles: [
      ["Tree cover", `${metres(before.cover5_pct)}% → ${metres(after.cover5_pct)}%`, "above 5 metres, before and after a thinning", "#lidar"],
      ["Laser cells", ft(cells), `three-metre cells measured in both surveys, of ${ft(centers)}`, "#lidar"],
      ["County data", ft(map.AREAS), "areas you can search, with the error on every estimate", "#map"],
    ],
    panel: { title: "The canopy, *before and after* a thinning", body: canopy(), note: "A 160 m square of the Sabine National Forest, from two USGS surveys." },
  },
  {
    id: "agents",
    number: "5",
    label: "AI agents",
    short: "Agents",
    icon: "agent",
    colour: "#b7a2fb",
    title: "Put an AI in charge *with hard limits*.",
    thesis: "An agent that runs a forest needs an engine that can say no, a score that luck can’t win, and a record it can’t rewrite. All three are here to try.",
    tiles: [
      ["Refusals", String(counts.refusals), `each with its own number, ${counts.fixes} with a written fix`, "#attempts"],
      ["Lucky policies", `${wins.plain} → ${wins.strict}`, `of ${gym.start.tries} pass, once the bar rises with each try`, "#gym"],
      ["Forecast chain", "1 edit", "to an old forecast is caught on the next line", "#chain"],
    ],
    panel: { title: `*${counts.refusals} ways* to tell an agent no`, body: wall(), note: "One square for each live code in the project’s refusal registry." },
  },
  {
    id: "engine",
    number: "6",
    label: "Under the hood",
    short: "Engine",
    icon: "engine",
    colour: "#e4b45c",
    title: "The same answer *on every machine*.",
    thesis: "The engine is Rust with no outside code in its numbers. Money is kept as exact fractions, units can’t be mixed by accident, and a stand grown in your browser matches ours to the last bit.",
    tiles: [
      ["In your browser", `${bake.kilobytes} KB`, "for the whole engine these labs run on", "#same"],
      ["Rust", `${ft(Math.round(rust / 1000))},000`, `lines in ${built.length} crates`, "#layers"],
      ["Setup", "None", "The timber sale tools need Python and nothing else", "#try"],
    ],
    panel: { title: "Lines of Rust in *each crate*", body: sizes(), note: "Counted from the repository when this page was built, tests included." },
  },
];

const host = (html: string, className = "") => `<div class="host ${className}" data-host>${html}</div>`;
/** The texts a part can show, as the shapes `room` keeps the room of (figures/lib.ts). */
const rooms = (name: string, texts: string[]) => ` data-${name}="${escape(JSON.stringify(shapes(texts)))}"`;
/** An answer, and when `texts` are given, every answer its controls can give. */
const answer = (html: string, texts?: string[]) => `<p class="answer" data-said${texts ? rooms("room", texts) : ""}>${html}</p>`;
const took = (html = "") => `<p class="took" data-took>${html}</p>`;
const reads = (list: [label: string, value: string][]) => `<div class="reads" data-reads>${list.map(([k, v]) => `<div class="read"><small>${k}</small><b>${v}</b></div>`).join("")}</div>`;
const SALE = "tools/timber_sale/";
/** The kernels behind the labs, as they stand on GitHub. */
const K = {
  race: ["regime/search.rs", "crates/fforest-market/src/regime/search.rs"],
  grow: ["growth/cycle.rs", "crates/fforest-growth/src/cycle.rs"],
  stem: ["woodflow/bucking", "crates/fforest-market/src/woodflow/bucking/mod.rs"],
  roads: ["network/compile.rs", "crates/fforest-landbase/src/network/compile.rs"],
  watch: ["eproc/hardening.rs", "crates/fforest-verify/src/monitors/eproc/hardening.rs"],
  rules: ["regime/legality.rs", "crates/fforest-market/src/regime/legality.rs"],
  land: ["value/lev.rs", "crates/fforest-market/src/value/lev.rs"],
} satisfies Record<string, [label: string, path: string]>;

/** §40 gives targets relative to the start. The allowlist says which scope is open today. */
function roadmap(ref: Refs) {
  const { active } = Bun.TOML.parse(readFileSync(join(import.meta.dir, "../../registries/allowlist.toml"), "utf8")) as { active: string };
  const stages = [
    ["M0", "Months 0–3", "Foundations", "Check inputs, preserve public data and record forecasts before outcomes arrive."],
    ["M1", "Month 6", "One forest", "Test thinning and harvest plans on 10,000 to 25,000 acres of simulated Southern pine."],
    ["M2", "Month 12", "Regional network", "Simulate 100,000 acres with mills and storm losses. Score the first forecast campaign."],
    ["M3", "Month 18", "Pacific Northwest", "Route harvests on steep ground, protect streams and account for carbon."],
    ["M4", "Month 24", "Whole company", "Compare purchases, sales and financing after tax through FrankenAccounting."],
  ] as const;
  if (!stages.some(([id]) => id === active)) throw new Error(`Unknown milestone ${active}`);
  return `<ol class="roadmap">${stages.map(([id, when, name, goal], i) =>
    `<li><a href="${ref(`40.${i + 2}`)}"${id === active ? ' aria-current="step"' : ""}><span class="micro">${id}${id === active ? " · Active" : ""}${icon("right")}</span><small>${when}</small><b>${name}</b>${goal}</a></li>`,
  ).join("")}</ol>`;
}

const sections: Record<string, (ref: Refs) => string> = {
  proof: (ref) =>
    section({
      ref,
      id: "proof",
      eyebrow: "Against real plots",
      title: `Half the forecasts land *within ${bake.within}*.`,
      kicker: `Forest Service crews returned to these East Texas loblolly plots about every five years. We kept ${bake.heldPlots} whole plots out of the fit. For each pair of visits, the engine starts with the earlier measurements and predicts what the crew would find next.`,
      more: ["How the plan grows a tree", "14"],
      body: figure({
        name: "proof",
        finding: `*${bake.held.length} comparisons* on ${bake.heldPlots} plots held out of the fit.`,
        todo: "Pick a dot to compare two visits.",
        kind: "wasm",
        files: [K.grow],
        ref,
        note: "Forest Inventory and Analysis crews measure trunks at chest height. The chart compares their combined cross-sectional area per acre for pines tracked across both visits. Each dot counts once. Some plots contribute up to three dots.",
        body: `<div class="duo flip"><div>${host(proof.chart(bake.held, 860), "pick")}</div><div class="duo-side">${reads([["Intervals fitted", String(bake.fitIntervals)], ["Growth observations", ft(bake.growthObservations)], ["Plots held back", String(bake.heldPlots)], ["Variation explained", `${Math.round(proof.score(bake.held).explained)}%`]])}<div><p class="micro">Error for each pair of visits</p><div data-misses>${proof.misses(bake.held)}</div></div>${answer(proof.told(bake.held, -1))}<div class="runs"><button type="button" class="btn sm" data-again>${icon("redo")}Grow them again</button>${took()}</div></div></div>`,
      }),
    }),
  race: (ref) =>
    section({
      ref,
      id: "race",
      eyebrow: "4,096 plans for one stand",
      title: "Race every plan, *then retest the winner*.",
      kicker: "When should this stand be thinned, how hard, and when should it be cut? The engine grows 256 thinning schedules tree by tree, prices 4,096 plans on the same futures, and puts the survivors through new ones. The last step shows how well the winner holds up on fresh draws.",
      more: ["How the plan schedules harvests", "16"],
      body: figure({
        name: "race",
        finding: `The winner earns *$${ft(bake.race.freshGain)} an acre more* than thinning once and cutting at 30.`,
        todo: "Set your prices. Pick any cell to read its plan.",
        kind: "wasm",
        files: [K.race, K.grow],
        ref,
        note: `Plot 55 as the crew left it in 2025: ${race.stand.trees.length} measured trees, 16 years old. Prices open at the Texas averages for late 2025, in dollars a ton standing. Each future moves prices and growth together for every plan, so plans are compared on the same luck. We set the spread of growth outcomes from ${bake.held.length} comparisons on the ${bake.heldPlots} plots held out of the fit.`,
        body: `<div class="race"><div class="race-grow"><p class="micro">256 schedules, square feet of trunk an acre</p><div class="race-lines"><canvas data-lines role="img" aria-label="Basal area of the 256 thinning schedules, year by year. The winner is the bright line."></canvas></div><div class="controls">${range("saw", "Sawtimber", 15, 50, 1, race.start.saw, `$${race.start.saw}`)}${range("chip", "Chip-n-saw", 8, 35, 1, race.start.chip, `$${race.start.chip}`)}${range("pulp", "Pulpwood", 2, 20, 1, race.start.pulp, `$${race.start.pulp}`)}${range("rate", "Interest rate", 1, 10, 0.5, race.start.rate * 100, `${race.start.rate * 100}%`)}</div><p class="took" data-count></p></div><div class="race-mid"><div class="race-grid" style="--grid:url(${bake.grid})"><canvas data-grid tabindex="0" role="img" aria-label="A grid of 4,096 plans. Brighter cells earn more. Use the arrow keys to read a plan."></canvas><div class="tip" data-tip hidden></div></div><ol class="rounds" data-rounds>${race.rounds(4)}</ol>${took()}</div><div class="race-win"><div data-winner data-brief='${race.brief(bake.race)}'${rooms("plans", race.rooms().plans)}>${race.winner(bake.race, race.start)}</div></div></div><p class="micro race-vs">The eight finalists, winner first. Gain an acre on 64 futures drawn after it was named</p><div data-field${rooms("shorts", race.rooms().shorts)}>${race.field(bake.race)}</div><div class="race-foot">${answer(race.said(bake.race), race.rooms().said)}<button type="button" class="btn sm" data-again>${icon("redo")}Race on new futures</button></div>`,
      }),
    }),
  rotation: (ref) =>
    section({
      ref,
      id: "rotation",
      eyebrow: "One simulated acre over two rotations",
      title: "What does an early thinning *leave for later*?",
      kicker: `The first plan takes ${ft(rotation.runs.thinned[0]!.removed)} ft³ in 2026. Both plans clear the stand in 2041 and 2073, then replant. By 2075, wood cut plus wood still standing totals ${ft(rotation.total(rotation.runs.thinned))} ft³ with the thinning and ${ft(rotation.total(rotation.runs.left))} ft³ without it.`,
      more: ["How the plan accounts for growth", "14"],
      body: figure({
        name: "rotation",
        finding: "Watch the same pines *with and without thinning*.",
        todo: "Play the years, choose a date or drag on the graph.",
        kind: "engine",
        files: [["forest_stand", "crates/fforest-cli/examples/forest_stand/main.rs"], ["Export script", "web/tools/rotation.py"], ["Annual records", "web/src/model/rotation.json"]],
        ref,
        note: `A synthetic loblolly stand with assumed rates. Circles show tree counts and relative diameters at illustrative locations. The model flags 12 of 50 dates in each run as outside its range. [Reproduce the comparison](${readme("Follow the stand through two final harvests")}) or [compare payments](${readme("What if the earlier harvest earns cash sooner?")}).`,
        body: `<div class="timebar"><button type="button" class="playbtn" data-play aria-pressed="false" aria-label="Play the years"><span class="on">${icon("play")}</span><span class="off">${icon("pause")}</span></button>${range("year", "Year", rotation.START, rotation.END, 1, rotation.OPEN, String(rotation.OPEN))}</div>
<div class="year-picks" role="group" aria-label="Jump to a harvest, planting or first birthday">${[[2026, "Thin"], [2041, "Cut"], [2042, "Plant"], [2043, "Age 1"], [2073, "Cut"], [2074, "Plant"], [2075, "Age 1"]].map(([year, event]) => `<button type="button" data-year="${year}" aria-pressed="false">${year}<span>${event}</span></button>`).join("")}</div>
<div class="acres" data-acres>${rotation.acres(rotation.OPEN)}</div>${answer(rotation.said(rotation.OPEN), rotation.answers())}
${host(rotation.chart(rotation.OPEN), "drag")}<ul class="swatches"><li style="--k:#ee9f5f">Thinned in 2026</li><li style="--k:#6fd6a0">No thinning</li></ul>`,
      }),
    }),
  biophysical: (ref) =>
    section({
      ref,
      id: "biophysical",
      eyebrow: "Ground, light and weather",
      title: "Grow thirty species *across real ground and weather*.",
      kicker: "Each tree stands on its own USGS slope and soil, intercepts mountain snowpack or coastal redwood fog, and bends toward the light its neighbors leave it with reaction wood. Pipe-model foliage, stomatal water stress, xylem cavitation, and non-structural carbon reserves couple directly to ocean cycles, hurricanes, floods, ice storms, slope-amplified wildfire, bark beetles, hemlock woolly adelgid, and post-disturbance saplings.",
      more: ["How the plan accounts for growth", "14"],
      body: figure({
        name: "biophysical",
        finding: "Eight US forest regions, *drawn tree by tree from the engine's yearly output*.",
        todo: "Pick a region, scrub the years, click any tree to inspect it, toggle light vectors, or drag to turn the stand.",
        kind: "engine",
        className: "scene",
        files: [
          ["biophysical/", "crates/fforest-growth/src/biophysical/mod.rs"],
          ["biophysical_showcase.rs", "crates/fforest-growth/examples/biophysical_showcase.rs"],
          ["biophysical.rs (ingest)", "ingest/crates/fforest-ingest/src/compile/biophysical.rs"],
        ],
        ref,
        note: "The eight regions are worked examples anchored to ten public federal survey benchmarks across nine US timberland regions. Killed cohorts persist as standing dead snags or slope-flush fallen blowdown logs while serotinous seedlings and resprouts fill sunlit gaps. For your own land, `fforest-ingest` compiles the federal surveys they are modeled on: USGS 3DEP terrain, NRCS SSURGO soils, ORNL Daymet and PRISM climate, USGS NWIS streamflow floods, MTBS burn severity, NOAA HURDAT2 and NCEI storms, NOAA ocean indices and USFS pest surveys. Species traits follow USFS FIA; canopy area, wind, fire, hydraulics and pest responses follow Shinozaki pipe-model LAI, 3-PG biomass assimilation, ForestGALES, Van Wagner, Weibull cavitation and USFS winter-kill thresholds.",
        body: biophysical.shell(),
      }),
    }),
  hold: (ref) =>
    section({
      ref,
      id: "hold",
      eyebrow: "Cut now or hold",
      title: "See the price *that changes the answer*.",
      kicker: "One harvest on 20 acres, sold in two lots. A higher price favors cutting, and a late payment favors waiting.",
      more: ["How the plan values land and timber", "20"],
      body: figure({
        name: "hold",
        finding: `Cutting wins from *${dollars(hold.flips.cut)} a tonne*. Holding wins at ${dollars(hold.flips.hold)} or less.`,
        todo: "Drag the point across the map, or use the sliders.",
        kind: "engine",
        files: [["episode_value.rs", "crates/fforest-cli/examples/episode_value.rs"]],
        ref,
        note: `Money is discounted at 10% a year. In the pale band the two choices are too close to call, and the tool says so. [Run it yourself](${readme("What if the buyer pays later?")}).`,
        body: `<div class="duo"><div class="duo-side"><div class="controls">${range("price", "Price", 220, 400, 1, hold.start.price, "$3.00 a tonne")}${range("first", "First lot paid", 1, 730, 1, hold.start.first, "day 61")}${range("second", "Second lot paid", 1, 730, 1, hold.start.second, "day 61")}</div><div class="host" data-gauge>${hold.gauge(hold.start, 320)}</div>${answer(hold.said(hold.start), hold.answers())}</div>${host(hold.map(hold.start, 860), "drag")}</div>`,
      }),
    }),
  bids: (ref) =>
    section({
      ref,
      id: "bids",
      eyebrow: "Three bids on one tract",
      title: "The best price needs *$140,000 first*.",
      kicker: "Ridge buys delivered logs, so you pay the loggers and truckers before Ridge pays you. Lower your cash and see when that stops being possible.",
      body: figure({
        name: "bids",
        finding: `With $150,000 in hand, *Ridge leaves ${dollars(ranked[0]!.mean, 0)}*. With $125,000, take Oak’s lump sum.`,
        todo: "Drag your cash down, or raise Oak’s offer.",
        kind: "engine",
        files: [["bids.csv", `${SALE}example/bids.csv`], ["sale.py", `${SALE}sale.py`]],
        ref,
        note: `The line is the middle case and the band runs from a light stand to a heavy one. [Run this example](${readme("Which timber bid leaves the most cash?")}) or [add your own loan terms](${readme("Does it pay to finance the cut?")}).`,
        body: `<div class="duo"><div class="duo-side"><div class="controls">${range("cash", "Cash you have", 100_000, 160_000, 1_000, bids.start.cash / 100, "$150,000")}${range("offer", "Oak’s lump sum", 100_000, 130_000, 1_000, bids.start.offer / 100, "$110,000")}<div class="toggles">${toggle("loan", "Allow a loan")}</div></div>${answer(bids.said(bids.start), bids.answers())}</div><div class="host" data-days>${bids.days(bids.start, 860)}</div></div>${host(bids.view(bids.start))}`,
      }),
    }),
  cruise: (ref) =>
    section({
      ref,
      id: "cruise",
      eyebrow: "Before you sign",
      title: `A second look is worth *up to ${dollars(facts.check)}*.`,
      kicker: "Oak is the better deal in a light stand and Ridge in a good one. A volume check tells you which you have, so it pays when it changes your choice.",
      body: figure({
        name: "cruise",
        finding: `One stand in four is light. *Knowing that in advance* moves you from Ridge to Oak.`,
        todo: "Set the fee for the check.",
        kind: "engine",
        files: [["volumes.csv", `${SALE}example/volumes.csv`]],
        ref,
        note: `Same three bids, $150,000 in cash, and a check that is always right. [A check that can be wrong](${readme("What is a volume check worth before harvest?")}) and [a second check](${readme("When should I buy a second volume check?")}) have their own examples.`,
        body: `<div class="duo flip"><div>${host(cruise.tree(cruise.start, 820))}</div><div class="duo-side"><div class="controls">${range("fee", "Fee for the volume check", 0, 9_000, 50, cruise.start / 100, "$1,250")}</div><div class="host" data-gains>${cruise.gains(cruise.start, 340)}</div>${answer(cruise.said(cruise.start), cruise.answers())}</div></div>`,
      }),
    }),
  stem: (ref) =>
    section({
      ref,
      id: "stem",
      eyebrow: "At the landing",
      title: `Better cuts, *$${better.toFixed(2)} more a tree*.`,
      kicker: "A stem becomes several logs, and three mills want different lengths, tops and quality. Taking the dearest log first often spoils the rest. The engine prices every way to cut it and proves which is best.",
      more: ["How the plan cuts stems into logs", "17"],
      body: figure({
        name: "stem",
        finding: `*${stem.count(bake.bucked.ways)} ways* to cut one pine, and the best of them.`,
        todo: "Saved cuts for the trunk and prices shown.",
        kind: "engine",
        becomes: "wasm",
        files: [K.stem],
        ref,
        note: "Taper, volume and green weight are for loblolly pine. Prices are dollars a ton delivered. Sawlogs and chip-n-saw logs must be free of the knot. The trunk is drawn wider than life so that its taper shows.",
        body: `${host(stem.view(bake.bucked, stem.start), "stemhost")}<div class="stemdeck"><fieldset class="controls" disabled aria-label="Trunk and prices">${range("dbh", "Trunk width", 9, 24, 0.5, stem.start.dbh, `${stem.start.dbh} in`)}${range("flaw", "Knot", 0, 60, 1, stem.start.flaw, `${stem.start.flaw} ft up`)}${range("saw", "Sawlogs", 30, 80, 1, stem.start.saw, `$${stem.start.saw}`)}${range("chip", "Chip-n-saw", 20, 60, 1, stem.start.chip, `$${stem.start.chip}`)}${range("pulp", "Pulpwood", 15, 45, 1, stem.start.pulp, `$${stem.start.pulp}`)}</fieldset><div class="stemsaid"><p class="waycount" data-ways>${stem.ways(bake.bucked)}</p>${answer(stem.said(bake.bucked))}${took()}</div></div><ul class="swatches products"><li class="p2">Sawlog</li><li class="p1">Chip-n-saw</li><li class="p0">Pulpwood</li><li class="p3">Left behind</li></ul>
<details class="cut-prices"><summary>What each log pays</summary><p>Sold logs run from the butt up. Lengths exclude trim.</p><div data-stem-prices>${stem.prices(bake.bucked, stem.start)}</div></details>`,
      }),
    }) +
    section({
      ref,
      id: "cut",
      eyebrow: "A stem in four equal parts",
      title: `Why the *$${cut.best.logs[0][2]} log* wins.`,
      kicker: "This small example has just three places to make the first cut. Each leaves a different length above it. The mill pays for both pieces if it can use them.",
      more: ["How the plan values a cut", "17"],
      body: figure({
        name: "cut",
        still: true,
        kind: "engine",
        finding: `The best pair earns *$${cut.best.total}*. Taking the dearest log first earns *$${cut.greedy.total}*.`,
        todo: "Choose how far up the stem to make the first cut.",
        files: [["bucking_probe.rs", "crates/fforest-market/examples/bucking_probe.rs"]],
        note: "This example uses six fixed values. The full pine model above accounts for the knot, taper and mill requirements.",
        body: cut.comparison(),
      }),
    }) +
    section({
      ref,
      id: "rules",
      eyebrow: "Reading the contract",
      title: "One log, *three official sizes*.",
      kicker: "Doyle, Scribner and International all turn a log into board feet, and they disagree most on small logs. Check which one your contract uses before you compare prices.",
      body: figure({
        name: "rules",
        finding: `A 16-foot log, 12 inches at the small end, *holds 64, 86 or 97 board feet*.`,
        todo: "Change the log’s small end.",
        kind: "live",
        ref,
        body: `<div class="duo flip"><div>${host(rules.rules(rules.start, 760))}</div><div class="duo-side"><div class="controls">${range("inches", "Small end, inside bark", 8, 28, 1, rules.start, `${rules.start} in`)}</div>${answer(rules.ruled(rules.start))}</div></div>`,
      }),
    }),
  roads: (ref) =>
    section({
      ref,
      id: "roads",
      eyebrow: "Sabine County, Texas",
      title: `${ft(facts.miles)} miles of road, *searched for every month*.`,
      kicker: "Pick a tract in Sabine County. The engine finds the shortest haul along mapped roads to three delivery points. Turn on the wet season to see which routes depend on woods roads.",
      more: ["Roads, landings and hauling", "17"],
      body: figure({
        name: "roads",
        finding: `*${roads.miles(shortest).toFixed(1)} miles* to the nearest yard in ${roads.LONG[roads.start.month]}, and *no way out* in January.`,
        todo: "Tap the map to move your tract, or shut a road and watch the truck go round.",
        kind: "wasm",
        className: "scene",
        files: [K.roads],
        ref,
        note: "The network uses selected road classes from the 2025 Census TIGER/Line files and drops loops and short dead ends. Each delivery point sits at the junction nearest the town. The wet-season scenario assumes private roads and trails open only from May through October.",
        body: `<div class="roadlab"><div class="roadview"><div class="roadstill" aria-hidden="true">${countyMap(860, 1040)}</div><canvas tabindex="0" role="img" aria-label="Map of the roads of Sabine County with the shortest way from your tract to each of three delivery points. Use the arrow keys to move the tract."></canvas></div><div class="roadside"><div class="controls">${range("month", "Month", 1, 12, 1, roads.start.month + 1, roads.MONTHS[roads.start.month]!)}<div class="toggles">${toggle("wet", "Wet season shuts woods roads", roads.start.wet)}</div></div><div data-mills>${roads.table(bake.routes, roads.start.month, 1)}</div>${answer(roads.said(bake.routes, roads.start.month, 1), roads.answers())}<div data-way>${roads.way(bake.sabine, bake.routes[1]!, new Set())}</div>${took()}</div></div>`,
      }),
    }),
  loader: (ref) =>
    section({
      ref,
      id: "loader",
      eyebrow: "On the landing",
      title: "Load a truck *one grab at a time*.",
      kicker: "Oil pushes the cylinders, the cylinders lift the boom, and the jaws close on whatever logs are there. Try thicker logs, a bigger load or a truck parked further out.",
      body: figure({
        name: "loader",
        finding: `${lifter.start.tons} tons of ${lifter.start.inches}-inch logs go on in *${sawlogs.grabs} grabs* and ${Math.round(sawlogs.time / 60)} minutes. Eleven-inch logs take *${pulpwood.grabs} grabs* and ${Math.round(pulpwood.time / 60)} minutes.`,
        todo: "Pick a part, then drag to look around it.",
        kind: "wasm",
        className: "scene",
        ref,
        note: "A 33,000 lb knuckleboom loader with a 32-foot reach and a 168 hp engine. Rust steps the oil, the arm and every log 2,000 times a second, and an operator in the same program picks each grab. [FrankenSim](https://github.com/Dicklesworthstone/frankensim) works out how the arm moves under its load and cuts the gear teeth in the swing drive.",
        body: lifter.shell({ load: 0, held: 0, grabs: 0, time: 0, hoist: 0, crowd: 0, grab: 0, flow: 0, power: 0 }),
      }),
    }),
  truck: (ref) =>
    section({
      ref,
      id: "truck",
      eyebrow: "One loaded log truck",
      title: "See what a hill does to *a load of logs*.",
      kicker: "The pistons turn the crank, the crank turns the gears, and the gears turn the wheels. Load the trailer, point it uphill and watch the driver change down.",
      more: ["Roads, landings and hauling", "17"],
      body: figure({
        name: "truck",
        finding: `A 5% hill takes ${lorry.start.tons} tons of logs from *${flat.mph.toFixed(0)} to ${hill.mph.toFixed(0)} mph* and from *${flat.mpg.toFixed(1)} to ${hill.mpg.toFixed(1)} miles a gallon*.`,
        todo: "Pick a part, then drag to look around it.",
        kind: "wasm",
        className: "scene",
        ref,
        note: "A 15-liter diesel, a ten-speed gearbox with two countershafts, tandem drive axles and a 42-foot log trailer. Rust steps the cylinders, shafts, springs and tires 4,000 times for every second of driving. [FrankenSim](https://github.com/Dicklesworthstone/frankensim) cuts the gear teeth and works out the crank, the clutch and the shafts.",
        body: lorry.shell(flat),
      }),
    }),
  dispatch: (ref) =>
    section({
      ref,
      id: "dispatch",
      eyebrow: "Twelve trucks, three mills",
      title: `The same trucks can earn *${dollars(facts.haul)} more*.`,
      kicker: `The crew’s list nets ${dollars(crew)} for the shift. Ridge pays best and has four slots, so what matters is which loads get them.`,
      body: figure({
        name: "haul",
        finding: `Moving ${moved} trucks takes the shift from ${dollars(crew, 0)} to *${dollars(haul.best.net, 0)}*.`,
        todo: "Pick a truck, then a mill. Drag to look around.",
        kind: "engine",
        className: "scene",
        files: [["loads.csv", `${SALE}dispatch_example/loads.csv`], ["intake.csv", `${SALE}dispatch_example/intake.csv`]],
        ref,
        note: `Net of commission, logging, haul and each mill’s setup cost. The tool can also [lock loads](${readme("Which loads should go to each mill?")}), [limit how many trucks change](${readme("How many instructions must change to make the shift pay?")}) and [replan after a rejected truck](${readme("What if a mill turns a truck away?")}).`,
        body: haul.shell(),
      }),
    }),
  audit: (ref) =>
    section({
      ref,
      id: "audit",
      eyebrow: "Checking the mill’s statement",
      title: `Find the *${dollars(facts.short, 0)}* that matching totals hide.`,
      kicker: "Your tickets and the mill’s statement add up to the same amount. Matched truck by truck, one load is missing, one is priced as a cheaper product, and one credit has no ticket.",
      body: figure({
        name: "audit",
        finding: `Both sides total ${dollars(short.stated)}. *${short.exceptions} of ${short.lines.length} lines disagree.*`,
        todo: "Compare the first statement with the corrected one.",
        kind: "engine",
        files: [["tickets.csv", `${SALE}example/tickets.csv`], ["statement.csv", `${SALE}example/statement.csv`]],
        ref,
        note: `The same tool [finds deliveries nobody billed](${readme("Which deliveries never made it onto a bill?")}), [catches two haulers charging for one truck](${readme("Did I get charged twice for the same truck?")}) and [tracks what each buyer still owes](${readme("What is still owed on the last cut?")}).`,
        body: `<div class="duo wide-side"><div class="duo-side">${seg("statement", "Which statement", [["original", "First statement"], ["corrected", "Corrected"]], "original")}<div data-causes>${audit.causes("original")}</div>${answer(audit.said("original"))}</div>${host(audit.ribbons("original", 860))}</div>`,
      }),
    }),
  scale: (ref) =>
    section({
      ref,
      id: "scale",
      eyebrow: "Watching the scale",
      title: `Catch a light scale *in ${caught} loads*.`,
      kicker: `A mill scale that reads ${scale.start.light}% light takes $${((scale.TONS * scale.PRICE * scale.start.light) / 100).toFixed(2)} from every truck, and the ordinary scatter between loads hides it. The engine weighs up each ticket as it arrives. You can look after every load, and the chance of a false alarm never passes one in twenty.`,
      more: ["How the plan records field work", "24"],
      body: figure({
        name: "scale",
        finding: `At load ${bake.watched.alarm} the odds against an honest scale *pass 20 to 1*.`,
        todo: "Set how light the scale reads, then draw another season.",
        kind: "wasm",
        files: [K.watch],
        ref,
        note: `Each dot is the mill’s weight for a load against your own. Loads are ${scale.TONS} tons at $${scale.PRICE} a ton, and the tickets are drawn in your browser.`,
        body: `<div class="duo flip"><div>${host(scale.chart(bake.watched, 860))}</div><div class="duo-side"><div class="controls">${range("light", "The mill’s scale", 0, 4, 0.1, scale.start.light, `${scale.start.light}% light`)}<div class="toggles"><button type="button" class="btn sm" data-again>${icon("redo")}Another season</button></div></div><div class="reads" data-reads>${scale.reads(bake.watched)}</div>${answer(scale.said(bake.watched), scale.answers())}${took()}</div></div>`,
      }),
    }),
  lidar: (ref) =>
    section({
      ref,
      id: "lidar",
      eyebrow: "Sabine National Forest, Texas",
      title: "One thinning, *surveyed twice*.",
      kicker: `Both surveys measured ${ft(cells)} of the area’s ${ft(centers)} three-metre cells. Between them, average cover above 5 metres went from ${metres(before.cover5_pct)}% to ${metres(after.cover5_pct)}%. Mean cell P95 height went from ${metres(before.p95_m)} to ${metres(after.p95_m)} metres.`,
      body: figure({
        name: "lidar",
        finding: "Every dot is *one laser return* from an aircraft.",
        todo: "Move the line. Drag the forest to turn it.",
        kind: "scene",
        className: "scene",
        files: [["field guide", "docs/timberland/README.md"]],
        ref,
        note: `USGS 3DEP returns in a 160 m square inside FACTS activity 4872222010602, recorded complete on February 3, 2018. P95 is the height at or below which 95% of the cell’s first returns fall. [See the survey comparison](https://github.com/Dicklesworthstone/franken_forestry/blob/main/docs/timberland/README.md#where-a-second-survey-can-help).`,
        body: `<div class="scene-view"><canvas tabindex="0" role="img" aria-label="Two laser surveys of a pine stand. The earlier survey on the left shows a denser canopy. The later survey on the right shows open rows."></canvas><div class="hud-card hud-tl"><p class="micro">Before</p><p>March 2016 to October 2017</p><dl><dt>Cover above 5 m</dt><dd>${metres(before.cover5_pct)}%</dd><dt>P95 height</dt><dd>${metres(before.p95_m)} m</dd></dl></div><div class="hud-card hud-tr"><p class="micro">After</p><p>March 2018</p><dl><dt>Cover above 5 m</dt><dd>${metres(after.cover5_pct)}%</dd><dt>P95 height</dt><dd>${metres(after.p95_m)} m</dd></dl></div></div><div class="scene-bar">${range("wipe", "Before and after", 0, 100, 1, 50, "50% before")}<ul class="legend"><li style="--k:#6b5440">Ground</li><li style="--k:#4f8a63">Mid-height</li><li style="--k:#edf299">Tree tops</li></ul></div>`,
      }),
    }),
  map: (ref) =>
    section({
      ref,
      id: "map",
      eyebrow: "499.6 million acres",
      title: "How good is the data *for your county*?",
      kicker: "The Forest Service estimates timberland from sample plots, so every county figure has a sampling error. Choose the error you could live with, and the counties that meet it stay lit.",
      body: figure({
        name: "map",
        finding: `At a 20% limit, *${ft(map.AT_TWENTY[0]!)} areas* pass for acres and *${map.AT_TWENTY[3]}* for removals.`,
        todo: "Pick a measure and a limit. Tap a county for its numbers.",
        kind: "public",
        files: [["field guide", "docs/timberland/README.md"]],
        ref,
        note: `Forest Inventory and Analysis estimates from EVALIDator cover private and public timberland. Volume, net growth and removals refer to growing-stock trees. Sampling error is one standard error as a share of the estimate, rounded up to a tenth of a percent. Twelve reporting areas in Connecticut and Alaska count here but lack matching outlines. [How the table was built](${readme("Where is timberland concentrated?")}).`,
        body: `<div class="mapgrid"><div class="mapview" data-wait><canvas role="img" aria-label="Map of US counties, lit where the sampling error is within the limit"></canvas></div><div class="mapside">${seg("measure", "Measure", map.MEASURES.map(([label], i) => [String(i), label] as [string, string]), "0")}<p class="bigcount"><b data-tally>${ft(map.AT_TWENTY[0]!)}</b><span>of ${ft(map.AREAS)} areas pass</span></p><div class="host" data-spread>${map.spread([], 20, 340)}</div>${range("limit", "Largest error you accept", 5, 100, 1, 20, "20%")}<label class="county"><span>Find a county</span><input type="search" list="counties" data-county placeholder="Sabine, TX" autocomplete="off" spellcheck="false"></label><datalist id="counties"></datalist><div class="mapcard" data-card hidden></div></div></div><ul class="legend maplegend"><li style="--k:#b9e0f4">Small error</li><li style="--k:#3a86b4">Close to your limit</li><li style="--k:#2b3a30">Over your limit</li><li style="--k:#0f1511">No estimate</li></ul>${answer(map.said(0, 20, map.AT_TWENTY[0]!))}`,
      }),
    }),
  attempts: (ref) =>
    section({
      ref,
      id: "attempts",
      eyebrow: "Refusals an agent can use",
      title: "A bad question gets *a useful no*.",
      kicker: `Ask for something that makes no sense and the engine stops, names the problem and says what to do. An agent can read that and try again. ${counts.fixes} of the ${counts.refusals} refusals come with a fix.`,
      more: ["Every refusal in the plan", "appendix-i"],
      body: figure({
        name: "attempts",
        finding: "Seven mistakes, *turned down as you make them*.",
        todo: "Make one of these mistakes.",
        kind: "wasm",
        files: [["refusals.toml", "registries/refusals.toml"], K.rules],
        ref,
        body: `<div class="asks"><div class="ask-list" role="group" aria-label="Mistakes to make">${attempts.buttons(turnedDown)}</div><div class="ask-out no-card" data-reply aria-live="polite">${attempts.reply(0, bake.refused[0]!, turnedDown[0]!)}</div></div>`,
      }),
    }),
  refusals: (ref) =>
    section({
      ref,
      id: "refusals",
      eyebrow: "Reading a refusal",
      title: "What would make *the request valid*?",
      kicker: "Each code identifies a rule. Open a request to read the exit status, whether a retry can help and the fix recorded in the registry.",
      more: ["Look up the codes", "appendix-i"],
      body: figure({
        name: "refusals",
        still: true,
        kind: "registry",
        files: [["refusals.toml", "registries/refusals.toml"]],
        finding: "Six requests and *why they stop*.",
        body: examples(),
      }),
    }),
  gym: (ref) =>
    section({
      ref,
      id: "gym",
      eyebrow: "Luck looks like skill",
      title: "Try enough bad ideas and *one will win*.",
      kicker: "None of these policies does anything. Each is scored on 40 matched worlds where only chance differs. FrankenForestry’s rule makes every new attempt clear a higher bar.",
      more: ["The gym’s scoring rules", "27"],
      body: figure({
        name: "gym",
        finding: `*${wins.plain} of ${gym.start.tries}* do-nothing policies pass an ordinary 5% test. Under the rising bar, ${wins.strict ? spell(wins.strict) : "none"} does.`,
        todo: "Submit more useless policies, or draw a new set.",
        kind: "live",
        ref,
        note: "The i-th attempt is tested at 0.05 / (i × (i + 1)). Those shares add up to 5% however many attempts arrive.",
        body: `<div class="duo flip"><div>${host(gym.chart(gym.start, 860))}</div><div class="duo-side"><div class="controls">${range("tries", "Policies submitted", 1, gym.MOST, 1, gym.start.tries, String(gym.start.tries))}<div class="toggles"><button type="button" class="btn sm" data-again>${icon("redo")}Draw again</button></div></div><div class="reads one" data-reads>${gym.said(gym.start)}</div></div></div>`,
      }),
    }),
  chain: (ref) =>
    section({
      ref,
      id: "chain",
      eyebrow: "Forecasts on the record",
      title: "Change an old forecast *and get caught*.",
      kicker: "Forecasts are written down before the outcome is known. Each line carries the digest of the line before it, and a witness signs the last one.",
      more: ["How forecasts are registered", "10"],
      body: figure({
        name: "chain",
        finding: "Try to improve the *$32.50 forecast* after the fact.",
        todo: "Change the price, then try covering it up.",
        kind: "registry",
        files: [["golden.ndjson", "tools/bootchain/goldens/golden.ndjson"], ["bootchain.py", "tools/bootchain/bootchain.py"]],
        ref,
        note: `This is the repository’s own test chain. Your browser recomputes each BLAKE3 digest from the file’s bytes. [Register a real one](${readme("How do I register a forecast and its baselines?")}).`,
        body: `<div class="chainbar">${range("price", "The registered price", 28, 37, 0.5, chain.start.price, "$32.50")}<div class="toggles">${toggle("relink", "Rewrite the later lines to match")}<button type="button" class="btn sm" data-undo>${icon("redo")}Put it back</button></div></div>${host(chain.view(chain.start))}${answer(chain.said(chain.start))}`,
      }),
    }),
  authority: (ref) =>
    section({
      ref,
      id: "authority",
      eyebrow: "What an agent may do alone",
      title: "Give authority *as fast as results arrive*.",
      kicker: "A truck sent to the wrong mill shows up within days. A bad land sale may take decades to show. The plan ties each decision to how soon a mistake surfaces and how much it can cost.",
      more: ["The full rules on authority", "28"],
      body: figure({
        name: "authority",
        still: true,
        finding: "The longer you wait to find out, *the more people have to sign*.",
        ref,
        note: "From §28 of the plan.",
        body: `<div class="ladder"><div class="ladder-art">${art("28", { colour: "#b7a2fb" })}</div><ol class="clock"><li><p class="when">Days</p><div><h4>Send a load</h4><p>Alone, under a permit with a spending cap, an expiry date and an off switch, once a controlled trial has backed it up.</p></div><b>Agent</b></li><li><p class="when">Weeks</p><div><h4>Pay for a cruise</h4><p>Alone, inside a fixed budget.</p></div><b>Agent</b></li><li><p class="when">Months</p><div><h4>Award a sale</h4><p>Only as a line in a plan that a person has already approved.</p></div><b>Person first</b></li><li class="human"><p class="when">Decades</p><div><h4>Sell land</h4><p>A person signs each one. Land sales and conservation easements need two.</p></div><b>Two people</b></li></ol></div>`,
      }),
    }),
  same: (ref) =>
    section({
      ref,
      id: "same",
      eyebrow: "Checked as you watch",
      title: "Grown twice, *identical to the last bit*.",
      kicker: "We grew the acre at the top of this page when we built the site and kept a 256-bit fingerprint of every tree. Your browser grows it again below and compares the two. A dispute over numbers can end with a rerun.",
      more: ["How the plan keeps results identical", "12"],
      body: figure({
        name: "same",
        finding: "The same acre, *on our machine and on yours*.",
        kind: "wasm",
        files: [K.grow, K.land],
        ref,
        body: `<div class="samelab"><div class="prints"><p class="micro">Our build machine</p><p class="digest" data-built="${bake.digest}">${same.print(bake.digest)}</p><p class="micro">Your browser</p><p class="digest yours" data-here>${same.print("0".repeat(64))}</p><p class="answer" data-verdict>Your browser grows the acre when this comes into view.</p></div><div class="landlab"><p class="finding small">Bare land, <em class="g">to the exact cent</em></p><div class="controls">${range("plant", "Cost to plant an acre", 100, 600, 10, same.start.plant, `$${same.start.plant}`)}${range("sale", "Harvest income an acre", 500, 6_000, 50, same.start.sale, `$${ft(same.start.sale)}`)}${range("years", "Years to harvest", 15, 60, 1, same.start.years, `${same.start.years} years`)}${range("rate", "Interest rate", 1, 10, 0.5, same.start.rate, `${same.start.rate}%`)}</div><div data-land>${same.worth(bake.bareLand)}</div></div></div>`,
      }),
    }),
  layers: (ref) =>
    section({
      ref,
      id: "layers",
      eyebrow: "How it fits together",
      title: "Each part can only use *what sits below it*.",
      kicker: "Growth can’t reach into a mill’s prices, and nothing that calculates can touch the ledger. A check refuses any import that breaks the order.",
      more: ["Every crate and its layer", "31"],
      body: figure({
        name: "layers",
        still: true,
        finding: `*${built.length} crates in ${spell(plates)} layers*, from exact numbers up to the command line.`,
        kind: "registry",
        files: [["layers.toml", "registries/layers.toml"]],
        ref,
        note: "The number beside a crate is its lines of Rust, tests included.",
        body: layers(),
      }),
    }),
  milestones: (ref) =>
    section({
      ref,
      id: "milestones",
      eyebrow: "Delivery plan",
      title: "From one stand to *a whole company*.",
      kicker: "Months are targets counted from the start of the plan. The active milestone stays open until the project records its results and a decision to close it.",
      more: ["How milestones close", "40.1"],
      body: figure({
        name: "milestones",
        still: true,
        kind: "registry",
        files: [["allowlist.toml", "registries/allowlist.toml"]],
        finding: "Five milestones, each with *its own tests*.",
        todo: "Open a milestone to read its requirements.",
        body: roadmap(ref),
      }),
    }),
};
const ORDER: Record<string, string[]> = {
  grow: ["race", "proof", "rotation", "biophysical", "hold"],
  sell: ["bids", "cruise", "stem"],
  haul: ["roads", "loader", "truck", "dispatch", "audit", "scale"],
  measure: ["lidar", "map"],
  agents: ["attempts", "refusals", "gym", "chain", "authority"],
  engine: ["same", "layers", "milestones"],
};

export const renderChapters = (ref: Refs) =>
  chapters.map((c) => chapterOpen(c) + ORDER[c.id]!.map((id) => sections[id]!(ref)).join("") + chapterClose).join("");
