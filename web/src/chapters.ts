/** The home page's six chapters. Every amount in the copy is computed by the model the figure below it runs. */
import { art } from "./art";
import * as audit from "./figures/audit";
import * as bids from "./figures/bids";
import * as chain from "./figures/chain";
import * as cruise from "./figures/cruise";
import * as cut from "./figures/cut";
import * as gym from "./figures/gym";
import * as haul from "./figures/haul";
import * as hold from "./figures/hold";
import * as map from "./figures/map";
import * as rotation from "./figures/rotation";
import { audit as check, statements } from "./model/audit";
import { current, net } from "./model/dispatch";
import { dollars } from "./model/money";
import sabine from "./model/sabine.json";
import { bids as offers, compare, information } from "./model/sale";
import { built, canopy, crates, earns, layers, money, rust, sizes, strip, wall } from "./panels";
import { chapterClose, chapterOpen, figure, icon, range, section, seg, toggle, type Chapter, type Refs } from "./parts";
import { readme } from "./readme";
import { counts, refusals } from "./refusals";

const cash = compare(offers, bids.start.cash);
const ranked = [...cash.rows].sort((a, b) => b.weighted - a.weighted);
const worth = information(offers, bids.start.cash, cruise.start)!;
const crew = net(current());
const short = check(statements.original);
const { thinned, left } = rotation.runs;
const ft = (v: number) => Math.round(v).toLocaleString("en-US");
const { before, after, cells, centers } = sabine.activity;
const metres = (v: number) => v.toFixed(1);
const wins = gym.winners(gym.start);
const moved = Object.entries(haul.best.plan).filter(([load, mill]) => current()[load] !== mill).length;

/** Figures the hero and the steps quote too. */
export const facts = {
  lead: ranked[0]!.mean - ranked[1]!.mean,
  haul: haul.best.net - crew,
  short: short.short,
  check: worth.ceiling,
  stem: (cut.best.total - cut.eye.total) * 1000,
  flip: hold.flips.cut,
};

export const chapters: Chapter[] = [
  {
    id: "sell",
    number: "1",
    label: "Selling timber",
    short: "Sell",
    icon: "log",
    colour: "#c3e069",
    title: "Compare offers by *what you keep*.",
    thesis: "The highest price per ton can be the one that needs the most cash from you. Put your bids and volumes in three small CSV files and see what each offer leaves.",
    tiles: [
      ["Three bids", dollars(facts.lead, 0), `more from ${ranked[0]!.bid} than from ${ranked[1]!.bid}, on average`, "#bids"],
      ["Volume check", dollars(facts.check, 0), "is the most a second look is worth here", "#cruise"],
      ["Cutting the stem", `$${cut.best.total} or $${cut.eye.total}`, "from the same tree, by where you cut it", "#cut"],
    ],
    panel: { title: "Where each bid’s money goes", body: money(), note: "Averages over a light, a middling and a heavy stand. The tract and its three buyers are made up." },
  },
  {
    id: "haul",
    number: "2",
    label: "Hauling and getting paid",
    short: "Haul",
    icon: "truck",
    colour: "#ee9f5f",
    title: "Send each load *where it earns most*.",
    thesis: "Mills differ in price, distance and open slots. The dispatcher finds the best way to fill them, and the audit checks what the mill paid, truck by truck.",
    tiles: [
      ["Best plan", `+${dollars(facts.haul, 0)}`, `for the shift, by moving ${moved} of 12 trucks`, "#dispatch"],
      ["Mill statement", dollars(facts.short, 0), "short, on a total that matches", "#audit"],
      ["Tickets to review", `${short.exceptions} of ${short.lines.length}`, "lines that differ from the scale tickets", "#audit"],
    ],
    panel: { title: "What each load earns at each mill, in *dollars*", body: earns(), note: "After commission, logging and haul. Ridge pays best and has four slots." },
  },
  {
    id: "grow",
    number: "3",
    label: "Cutting or waiting",
    short: "Grow",
    icon: "tree",
    colour: "#6fd6a0",
    title: "Decide when to cut *and when to wait*.",
    thesis: "Cutting brings in cash and gives up standing trees. The Rust engine runs both choices through the same years and reports the price that would change the answer.",
    tiles: [
      ["Cut now", `${dollars(hold.flips.cut)}`, "a tonne or more makes cutting the better choice", "#hold"],
      ["Hold", `${dollars(hold.flips.hold)}`, "a tonne or less makes waiting the better choice", "#hold"],
      ["Thinning", `−${ft(rotation.total(left) - rotation.total(thinned))} ft³`, "of wood an acre by 2075, for cash in 2026", "#rotation"],
    ],
    panel: { title: "One acre’s trees, *every second year* to 2074", body: strip(), note: "Mean height, to scale. Trunks are drawn ten times too wide. Growth rates are placeholders until they are fitted to field plots." },
  },
  {
    id: "measure",
    number: "4",
    label: "Real forests",
    short: "Measure",
    icon: "map",
    colour: "#6cc8f7",
    title: "Look at *the real forest*.",
    thesis: "The tracts above are invented. These figures use public records: laser surveys over a national forest in Texas, and the Forest Service’s own estimates for every county.",
    tiles: [
      ["Tree cover", `${metres(before.cover5_pct)}% → ${metres(after.cover5_pct)}%`, "above 5 metres, before and after a thinning", "#lidar"],
      ["Laser cells", ft(cells), `three-metre cells measured in both surveys, of ${ft(centers)}`, "#lidar"],
      ["County data", `${map.AT_TWENTY[3]} of ${ft(map.AREAS)}`, "areas have a removals estimate within 20%", "#map"],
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
    title: "Find out if an AI can *run a forest*.",
    thesis: "The long-term goal is a simulated timber company where an agent decides and a hard-to-fool judge keeps score. The refusals and the forecast records run today. The sealed scoring runs are still being built.",
    tiles: [
      ["Useless policies", `${wins.plain} of ${gym.start.tries}`, `pass an ordinary test. ${wins.strict} pass the project’s rule`, "#gym"],
      ["Refusals", String(counts.refusals), `errors with their own number, ${counts.fixes} with a written fix`, "#refusals"],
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
    title: "See what is built *and what is not*.",
    thesis: "The timber sale tools are plain Python with nothing to install. Behind them is a Rust engine with exact money, checked units and a rule about which part may use which.",
    tiles: [
      ["Rust", `${ft(Math.round(rust / 1000))},000`, `lines so far, in ${built.length} crates`, "#layers"],
      ["Crates", `${built.length} of ${crates.length}`, "planned crates have code in them", "#layers"],
      ["Milestone", "M0", "foundations, in progress. Four more follow", "#milestones"],
    ],
    panel: { title: "Lines of Rust in *each crate*", body: sizes(), note: "Counted from the repository when this page was built, tests included." },
  },
];

const host = (html: string, className = "") => `<div class="host ${className}" data-host>${html}</div>`;
const answer = (html: string) => `<p class="answer" data-said>${html}</p>`;
const SALE = "tools/timber_sale/";

const sections: Record<string, (ref: Refs) => string> = {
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
        body: `<div class="duo"><div class="duo-side"><div class="controls">${range("cash", "Cash you have", 100_000, 160_000, 1_000, bids.start.cash / 100, "$150,000")}${range("offer", "Oak’s lump sum", 100_000, 130_000, 1_000, bids.start.offer / 100, "$110,000")}<div class="toggles">${toggle("loan", "Allow a loan")}</div></div>${answer(bids.said(bids.start))}</div><div class="host" data-days>${bids.days(bids.start, 860)}</div></div>${host(bids.view(bids.start))}`,
      }),
    }),
  cruise: (ref) =>
    section({
      ref,
      id: "cruise",
      eyebrow: "Before you sign",
      title: `A second look is worth *up to ${dollars(facts.check)}*.`,
      kicker: "Oak is the better deal in a light stand and Ridge in a good one. A volume check tells you which you have, so it pays only when it would change your choice.",
      body: figure({
        name: "cruise",
        finding: `One stand in four is light. *Knowing that in advance* moves you from Ridge to Oak.`,
        todo: "Set the fee for the check.",
        kind: "engine",
        files: [["volumes.csv", `${SALE}example/volumes.csv`]],
        ref,
        note: `Same three bids, $150,000 in cash, and a check that is always right. [A check that can be wrong](${readme("What is a volume check worth before harvest?")}) and [a second check](${readme("When should I buy a second volume check?")}) have their own examples.`,
        body: `<div class="duo flip"><div>${host(cruise.tree(cruise.start, 820))}</div><div class="duo-side"><div class="controls">${range("fee", "Fee for the volume check", 0, 9_000, 50, cruise.start / 100, "$1,250")}</div><div class="host" data-gains>${cruise.gains(cruise.start, 340)}</div>${answer(cruise.said(cruise.start))}</div></div>`,
      }),
    }),
  cut: (ref) =>
    section({
      ref,
      id: "cut",
      eyebrow: "At the landing",
      title: `One tree is worth *$${cut.best.total} or $${cut.eye.total}*.`,
      kicker: "A stem becomes several logs, each with its own price, and the saw decides which. The same log also has three official sizes, depending on the rule in your contract.",
      more: ["How the plan cuts stems into logs", "17"],
      body: figure({
        name: "cut",
        finding: `Taking the best log first *loses $${cut.best.total - cut.eye.total} a stem*.`,
        todo: "Choose where the first cut goes.",
        kind: "engine",
        files: [["bucking_probe.rs", "crates/fforest-market/examples/bucking_probe.rs"]],
        ref,
        note: "The stem and its six possible logs are made up. The engine prices every way to cut them.",
        body: `<div class="duo flip rules-duo"><div>${seg("first", "First cut from the butt", [["1", "One quarter up"], ["2", "Halfway"], ["3", "Three quarters up"]], String(cut.start.first))}${host(cut.stem(cut.start.first, 720))}<div data-totals>${cut.totals(cut.start.first)}</div>${answer(cut.said(cut.start.first))}</div><div class="rules-block"><p class="finding small">One 16-foot log, <em class="g">three answers</em></p>${range("inches", "Small end, inside bark", 8, 28, 1, cut.start.inches, `${cut.start.inches} in`)}<div class="host" data-rules>${cut.rules(cut.start.inches, 460)}</div><p class="answer" data-ruled>${cut.ruled(cut.start.inches)}</p></div></div>`,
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
        finding: `In the pale band the model *can’t tell the two apart*, and it says so.`,
        todo: "Drag the point across the map, or use the sliders.",
        kind: "engine",
        files: [["episode_value.rs", "crates/fforest-cli/examples/episode_value.rs"]],
        ref,
        note: `Money is discounted at 10% a year. The stand, prices and costs are invented, so read this as a method and not as advice on your trees. [Run it yourself](${readme("What if the buyer pays later?")}).`,
        body: `<div class="duo"><div class="duo-side"><div class="controls">${range("price", "Price", 220, 400, 1, hold.start.price, "$3.00 a tonne")}${range("first", "First lot paid", 1, 730, 1, hold.start.first, "day 61")}${range("second", "Second lot paid", 1, 730, 1, hold.start.second, "day 61")}</div><div class="host" data-gauge>${hold.gauge(hold.start, 320)}</div>${answer(hold.said(hold.start))}</div>${host(hold.map(hold.start, 860), "drag")}</div>`,
      }),
    }),
  rotation: (ref) =>
    section({
      ref,
      id: "rotation",
      eyebrow: "Fifty years of one acre",
      title: `Thinning now costs *${ft(rotation.total(left) - rotation.total(thinned))} ft³* later.`,
      kicker: `Thinning sells ${ft(thinned[0]!.removed)} ft³ an acre in 2026, and the trees left behind grow faster. By 2075 the acre has grown ${ft(rotation.total(thinned))} ft³, against ${ft(rotation.total(left))} ft³ if left alone. Your prices decide whether the early sale is worth it.`,
      body: figure({
        name: "rotation",
        finding: "Every tree on the acre, *from above*, under both plans.",
        todo: "Press play, or drag through the years.",
        kind: "engine",
        files: [["forest_stand", "crates/fforest-cli/examples/forest_stand"]],
        ref,
        note: `The stand from the top of the page: planted in 2011, cut in 2041 and 2073. Circle size follows trunk width, and tree positions are only drawn. The growth rates have not been fitted to field plots, and the engine marks 12 of the 50 yearly states as outside its valid range. [See the full run](${readme("Follow the stand through two final harvests")}).`,
        body: `<div class="acres" data-acres>${rotation.acres(2036)}</div><div class="timebar"><button type="button" class="playbtn" data-play aria-pressed="false" aria-label="Play the fifty years"><span class="off">${icon("play")}</span><span class="on">${icon("pause")}</span></button>${range("year", "Year", 2026, 2075, 1, 2036, "2036")}</div>${host(rotation.chart(1200, 2036), "drag")}<ul class="swatches"><li style="--k:#ee9f5f">Thinned in 2026</li><li style="--k:#6fd6a0">Left alone</li></ul>`,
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
        note: `USGS 3DEP returns in a 160 m square inside FACTS activity 4872222010602, recorded complete on February 3, 2018. P95 is the height at or below which 95% of the cell’s first returns fall. The flights differ in season and sampling density, and the start date of the work is unknown, so these surveys can’t isolate the effect of thinning. [See the survey comparison](https://github.com/Dicklesworthstone/franken_forestry/blob/main/docs/timberland/README.md#where-a-second-survey-can-help).`,
        body: `<div class="scene-view"><canvas tabindex="0" role="img" aria-label="Two laser surveys of a pine stand. The earlier survey on the left shows a denser canopy. The later survey on the right shows open rows."></canvas><div class="hud-card hud-tl"><p class="micro">Before</p><p>March 2016 to October 2017</p><dl><dt>Cover above 5 m</dt><dd>${metres(before.cover5_pct)}%</dd><dt>P95 height</dt><dd>${metres(before.p95_m)} m</dd></dl></div><div class="hud-card hud-tr"><p class="micro">After</p><p>March 2018</p><dl><dt>Cover above 5 m</dt><dd>${metres(after.cover5_pct)}%</dd><dt>P95 height</dt><dd>${metres(after.p95_m)} m</dd></dl></div></div><div class="scene-bar">${range("wipe", "Before and after", 0, 100, 1, 50, "50% before")}<ul class="legend"><li style="--k:#6b5440">Ground</li><li style="--k:#4f8a63">Mid-height</li><li style="--k:#edf299">Tree tops</li></ul></div>`,
      }),
    }),
  map: (ref) =>
    section({
      ref,
      id: "map",
      eyebrow: "499.6 million acres",
      title: "How good is the data *for your county*?",
      kicker: "The Forest Service estimates timberland from sample plots, so every county figure has a sampling error. Choose the error you could live with, and the counties that miss it go dark.",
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
        finding: `*${wins.plain} of ${gym.start.tries}* do-nothing policies pass an ordinary 5% test.`,
        todo: "Submit more useless policies, or draw a new set.",
        kind: "live",
        ref,
        note: "The i-th attempt is tested at 0.05 / (i × (i + 1)), and those shares add up to 5% in total. The rule is written into the plan; the sealed worlds it will judge are still being built.",
        body: `<div class="duo flip"><div>${host(gym.chart(gym.start, 860))}</div><div class="duo-side"><div class="controls">${range("tries", "Policies submitted", 1, gym.MOST, 1, gym.start.tries, String(gym.start.tries))}<div class="toggles"><button type="button" class="btn sm" data-again>${icon("redo")}Draw again</button></div></div><div class="reads one" data-reads>${gym.said(gym.start)}</div></div></div>`,
      }),
    }),
  refusals: (ref) =>
    section({
      ref,
      id: "refusals",
      eyebrow: "Refusals an agent can use",
      title: "A bad question gets *a useful no*.",
      kicker: `When a request makes no sense, the command line returns a numbered refusal that names the problem. ${counts.fixes} of the ${counts.refusals} come with a fix an agent can act on.`,
      more: ["Every refusal in the plan", "appendix-i"],
      body: figure({
        name: "refusals",
        finding: "Six requests, and *what comes back*.",
        todo: "Pick a request and read the answer.",
        kind: "registry",
        files: [["refusals.toml", "registries/refusals.toml"]],
        ref,
        body: refusals(),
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
      kicker: "A truck sent to the wrong mill shows up within days. A bad land sale may take decades to show. The plan lets an agent act alone only where mistakes surface quickly and their cost is capped.",
      more: ["The full rules on authority", "28"],
      body: figure({
        name: "authority",
        still: true,
        finding: "The longer you wait to find out, *the more people have to sign*.",
        kind: "design",
        ref,
        note: "This is the design in §28 of the plan. Today every action runs in simulation, and no agent has authority over a real forest.",
        body: `<div class="ladder"><div class="ladder-art">${art("28", { colour: "#b7a2fb" })}</div><ol class="clock"><li><p class="when">Days</p><div><h4>Send a load</h4><p>Alone, under a permit with a spending cap, an expiry date and an off switch, once a controlled trial has backed it up.</p></div><b>Agent</b></li><li><p class="when">Weeks</p><div><h4>Pay for a cruise</h4><p>Alone, inside a fixed budget.</p></div><b>Agent</b></li><li><p class="when">Months</p><div><h4>Award a sale</h4><p>Only as a line in a plan that a person has already approved.</p></div><b>Person first</b></li><li class="human"><p class="when">Decades</p><div><h4>Sell land</h4><p>A person signs each one. Land sales and conservation easements need two.</p></div><b>Two people</b></li></ol></div>`,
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
        finding: `*${built.length} of ${crates.length} crates* have code. The dashed ones are planned.`,
        kind: "registry",
        files: [["layers.toml", "registries/layers.toml"]],
        ref,
        note: "The number beside a crate is its lines of Rust, tests included. Some planned crates already have modules inside another crate and will move out later.",
        body: layers(),
      }),
    }),
  milestones: (ref) =>
    section({
      ref,
      id: "milestones",
      eyebrow: "What works and what is coming",
      title: "Five milestones, *the first still open*.",
      kicker: "Months are targets counted from the start of the plan. A milestone closes when its tests are on record, and nothing is announced ahead of them.",
      more: ["The delivery plan", "40"],
      body: figure({
        name: "milestones",
        still: true,
        finding: "The sale tools and the field guide *work today*. Trustworthy growth and sealed scoring are *still ahead*.",
        kind: "design",
        ref,
        body: `<ol class="miles">${(
          [
            ["0", "3", "Foundations", "Ledger, guards, refusals and the command line", "now"],
            ["1", "6", "First full loop", "A simulated 10,000 to 25,000 acres of Texas and Louisiana pine, start to finish", ""],
            ["2", "12", "At scale", "100,000 acres, limited authority and the first scored campaign", ""],
            ["3", "18", "Northwest", "Steep ground, streamside rules and carbon", ""],
            ["4", "24", "The company", "A whole timber company, with its books in FrankenAccounting", ""],
          ] as const
        )
          .map(([n, month, name, text, now]) => `<li class="${now}"><span class="mile">M${n}</span><p class="micro">${now ? "In progress" : `Month ${month}`}</p><b>${name}</b><span>${text}</span></li>`)
          .join("")}</ol><div class="works"><div><h4 class="micro">Works today</h4><ul>${(
          [
            ["Timber sale tools", "Bids, loans, purchases, dispatch, settlements, contractor bills and late payments"],
            ["Stand and harvest engine", "Projects a simulated stand and fits cuts to crews, mills and cash"],
            ["Exact arithmetic", "Whole cents, and no accidental mixing of green tons, dry tons and log rules"],
            ["Public forest field guide", "Maps, treatments, county estimates and laser surveys you can open offline"],
            ["Tamper-evident forecasts", "Registered in a chained file before the outcome"],
          ] as const
        )
          .map(([h, p]) => `<li>${icon("check")}<b>${h}</b><span>${p}</span></li>`)
          .join("")}</ul></div><div class="later"><h4 class="micro">Not yet</h4><ul>${(
          [
            ["Growth you can rely on", "It has to be fitted to Forest Service plots and tested on plots it has never seen"],
            ["Sealed scoring for agents", "Hidden worlds, matched comparisons and the rising bar"],
            ["Fire, wind and beetles", "And how a loss changes the plan"],
            ["Carbon and steep ground", "Pacific Northwest logging and its rules"],
            ["Company books", "Simulated harvests posted to FrankenAccounting"],
          ] as const
        )
          .map(([h, p]) => `<li><i></i><b>${h}</b><span>${p}</span></li>`)
          .join("")}</ul></div></div>`,
      }),
    }),
};
const ORDER: Record<string, string[]> = {
  sell: ["bids", "cruise", "cut"],
  haul: ["dispatch", "audit"],
  grow: ["hold", "rotation"],
  measure: ["lidar", "map"],
  agents: ["gym", "refusals", "chain", "authority"],
  engine: ["layers", "milestones"],
};

export const renderChapters = (ref: Refs) =>
  chapters.map((c) => chapterOpen(c) + ORDER[c.id]!.map((id) => sections[id]!(ref)).join("") + chapterClose).join("");
