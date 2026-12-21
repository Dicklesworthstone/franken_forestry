/** The home page's five chapters. Every amount in the copy is computed by the model the figure below it runs. */
import * as audit from "./figures/audit";
import * as bids from "./figures/bids";
import * as cruise from "./figures/cruise";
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
import { project } from "./model/stand";
import { chapterClose, chapterOpen, figure, icon, range, section, seg, toggle, type Chapter, type Refs } from "./parts";
import { readme } from "./readme";
import { counts, refusals } from "./refusals";

const cash = compare(offers, bids.start.cash);
const worth = information(offers, bids.start.cash, cruise.start)!;
const crew = net(current());
const short = check(statements.original);
const thinned = project(true);
const left = project(false);
const ft = (v: number) => Math.round(v).toLocaleString("en-US");
const { before, after, cells, centers } = sabine.activity;
const metres = (v: number) => v.toFixed(1);

/** Figures the hero quotes too. */
export const facts = {
  haul: haul.best.net - crew,
  short: short.short,
  check: worth.ceiling,
  drop: before.p95_m - after.p95_m,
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
    thesis:
      "The mill with the best price per ton may want you to pay the loggers first. The bid calculator reads three small CSV files and shows what each offer leaves you, what happens if the stand comes up light, and how much cash you need before anyone pays you.",
    sections: [
      ["bids", "Three bids on one tract"],
      ["cruise", "Is a volume check worth it?"],
    ],
  },
  {
    id: "haul",
    number: "2",
    label: "Hauling and getting paid",
    short: "Haul",
    icon: "truck",
    colour: "#ee9f5f",
    title: "Send each load *where it earns most*.",
    thesis:
      "Every mill has its own price, haul and number of open slots, and any of them can close tomorrow. The dispatcher checks every way to fill the slots. When the mill pays, the audit goes through its statement one truck at a time.",
    sections: [
      ["dispatch", "Twelve trucks, three mills"],
      ["audit", "Check the mill’s statement"],
    ],
  },
  {
    id: "grow",
    number: "3",
    label: "Cutting or waiting",
    short: "Grow",
    icon: "tree",
    colour: "#6fd6a0",
    title: "Decide when to cut *and when to wait*.",
    thesis:
      "Cutting brings in cash and gives up the standing trees. The Rust engine runs both choices through the same years, then counts the cash, the replanting and the forest that is left.",
    sections: [
      ["hold", "The price that changes the answer"],
      ["rotation", "Fifty years of one acre"],
    ],
  },
  {
    id: "measure",
    number: "4",
    label: "Real forests",
    short: "Measure",
    icon: "map",
    colour: "#6cc8f7",
    title: "Look at *the real forest*.",
    thesis:
      "The tracts above are invented. These two figures use public records: laser surveys flown over a national forest, and the Forest Service’s own county estimates with the sampling error it publishes for each.",
    sections: [
      ["lidar", "One thinning, two surveys"],
      ["map", "How good is the county data?"],
    ],
  },
  {
    id: "agents",
    number: "5",
    label: "AI agents",
    short: "Agents",
    icon: "agent",
    colour: "#b7a2fb",
    title: "Find out if an AI can *run a forest*.",
    thesis:
      "That is the long-term goal: a simulated timber company where an agent makes the decisions and a hard-to-fool judge keeps score. The simulator, the forecast records and the refusals are partly built. Sealed scoring runs are not.",
    sections: [
      ["gym", "Luck looks like skill"],
      ["refusals", "Refusals an agent can use"],
      ["authority", "What an agent may do alone"],
    ],
  },
];

const host = (html: string, className = "") => `<div class="host ${className}" data-host>${html}</div>`;

const sections: Record<string, (ref: Refs) => string> = {
  bids: (ref) =>
    section({
      ref,
      id: "bids",
      eyebrow: "Three bids on one tract",
      title: "The best price needs *$140,000 first*.",
      kicker:
        "Ridge wants delivered logs, Oak offers one lump sum, and Creek pays as the timber is cut. Lower your cash and see which offer you can still take.",
      body: figure({
        name: "bids",
        todo: "Set your cash and Oak’s offer.",
        kind: "engine",
        ref,
        note: `Each bar runs from the light stand to the heavy one, and the dot is the average. “Pine40” and its buyers are made up. [Run this example](${readme("Which timber bid leaves the most cash?")}) or [add your own loan terms](${readme("Does it pay to finance the cut?")}).`,
        body: `<div class="controls">${range("cash", "Cash you have", 100_000, 160_000, 1_000, bids.start.cash / 100, "$150,000")}${range("offer", "Oak’s lump sum", 100_000, 130_000, 1_000, bids.start.offer / 100, "$110,000")}<div class="toggles">${toggle("loan", "Allow a loan")}</div></div>${host(bids.view(bids.start))}`,
      }),
    }),
  cruise: (ref) =>
    section({
      ref,
      id: "cruise",
      eyebrow: "Before you sign",
      title: `A second look is worth *up to ${dollars(facts.check)}*.`,
      kicker:
        "Oak’s lump sum is the better deal if the stand is light, and Ridge is better if it isn’t. A volume check tells you which one you have. The calculator works out the most you should pay for it.",
      body: figure({
        name: "cruise",
        todo: "Set the fee for the check.",
        kind: "engine",
        ref,
        note: `Same three bids, $150,000 in cash. This check is assumed to be always right. [A check that can be wrong](${readme("What is a volume check worth before harvest?")}) and [a second check](${readme("When should I buy a second volume check?")}) have their own examples.`,
        body: `<div class="controls">${range("fee", "Fee for the volume check", 0, 9_000, 50, cruise.start / 100, "$1,250")}</div>${host(cruise.view(cruise.start))}`,
      }),
    }),
  dispatch: (ref) =>
    section({
      ref,
      id: "dispatch",
      eyebrow: "Twelve trucks, three mills",
      title: `The same trucks can earn *${dollars(facts.haul)} more*.`,
      kicker: `The crew’s list nets ${dollars(crew)} for the shift. Ridge pays best and has four slots, so what matters is which loads get them. Try to beat the list yourself.`,
      body: figure({
        name: "haul",
        todo: "Pick a truck, then pick a mill.",
        kind: "engine",
        ref,
        note: `Amounts are what each load earns after commission, logging and haul. Each mill you use also has a setup cost. The tool can [lock loads](${readme("Which loads should go to each mill?")}), [limit how many instructions change](${readme("How many instructions must change to make the shift pay?")}) and [replan after a rejected truck](${readme("What if a mill turns a truck away?")}).`,
        body: `${host(haul.view(haul.start()))}<div class="btnrow"><button type="button" class="btn sm go" data-best>Show the best plan</button><button type="button" class="btn sm" data-reset>${icon("redo")}Start over</button></div>`,
      }),
    }),
  audit: (ref) =>
    section({
      ref,
      id: "audit",
      eyebrow: "Checking the mill’s statement",
      title: `Find the *${dollars(facts.short, 0)}* that matching totals hide.`,
      kicker:
        "The total matches your tickets. Check truck by truck and you’ll find a missing load, one priced as a cheaper product, an excess credit and a credit with no matching ticket.",
      body: figure({
        name: "audit",
        todo: "Compare the first statement with the corrected one.",
        kind: "engine",
        ref,
        note: `The same tool [finds deliveries nobody billed](${readme("Which deliveries never made it onto a bill?")}), [catches two haulers charging for one truck](${readme("Did I get charged twice for the same truck?")}) and [tracks what each buyer still owes](${readme("What is still owed on the last cut?")}).`,
        body: `${seg("statement", "Which statement", [["original", "First statement"], ["corrected", "Corrected statement"]], "original")}${host(audit.view("original"))}`,
      }),
    }),
  hold: (ref) =>
    section({
      ref,
      id: "hold",
      eyebrow: "Cut now or hold",
      title: "See the price *that changes the answer*.",
      kicker:
        "One harvest on 20 acres, sold in two lots. A higher price favors cutting and a late payment favors waiting. In the middle band the model can’t tell the two apart, and the answer it gives is “too close to call”.",
      more: ["How the plan values land and timber", "20"],
      body: figure({
        name: "hold",
        todo: "Drag the point, or use the sliders.",
        kind: "engine",
        ref,
        note: `Money is discounted at 10% a year. The map covers prices from $2.20 to $4.00 a tonne. The stand, prices and costs are invented, so read this as a method and not as advice on your trees. [Run it yourself](${readme("What if the buyer pays later?")}).`,
        body: `<div class="controls">${range("price", "Price", 220, 400, 1, hold.start.price, "$3.00 a tonne")}${range("first", "First lot paid", 1, 730, 1, hold.start.first, "day 61")}${range("second", "Second lot paid", 1, 730, 1, hold.start.second, "day 61")}</div>${host(hold.map(hold.start, 900), "drag")}<p class="answer" data-said>${hold.said(hold.start)}</p>`,
      }),
    }),
  rotation: (ref) =>
    section({
      ref,
      id: "rotation",
      eyebrow: "Fifty years of one acre",
      title: `Thinning now costs *${ft(rotation.total(left) - rotation.total(thinned))} ft³* later.`,
      kicker: `This is the stand from the top of the page. Thinning in 2026 sells ${ft(thinned[0]!.removed)} ft³ an acre early and the trees left behind grow faster. By 2075 the acre has grown ${ft(rotation.total(thinned))} ft³, against ${ft(rotation.total(left))} ft³ if left alone. Your prices decide whether the early sale is worth it.`,
      body: figure({
        name: "rotation",
        todo: "Move through the years.",
        kind: "engine",
        ref,
        note: `Planted in 2011, cut in 2041 and 2073. The growth rates are placeholders that have not been fitted to field plots, and the engine marks 12 of the 50 yearly states as outside its valid range. [See the full run](${readme("Follow the stand through two final harvests")}).`,
        body: `${host(rotation.chart(900, 2040), "drag")}<div class="controls">${range("year", "Year", 2026, 2075, 1, 2040, "2040")}</div><div class="reads" data-reads>${rotation.reads(2040)}</div>`,
      }),
    }),
  lidar: (ref) =>
    section({
      ref,
      id: "lidar",
      eyebrow: "Sabine National Forest, Texas",
      title: "One thinning, *surveyed twice*.",
      kicker: `The Forest Service recorded this thinning as complete on February 3, 2018. Laser surveys before and after that date both measured ${ft(cells)} of the area’s ${ft(centers)} three-metre cells. In those shared cells, average cover above 5 metres went from ${metres(before.cover5_pct)}% to ${metres(after.cover5_pct)}%. Mean cell P95 height went from ${metres(before.p95_m)} to ${metres(after.p95_m)} metres.`,
      body: figure({
        name: "lidar",
        todo: "Move the line. Drag the forest to turn it.",
        kind: "scene",
        className: "scene",
        ref,
        note: `Each dot is one USGS 3DEP return in a 160 m square inside FACTS activity 4872222010602. P95 is the height at or below which 95% of the cell’s first returns fall. The flights differ in season and sampling density. The start date of the work is unknown, so these surveys can’t isolate the effect of thinning. [See the survey comparison](https://github.com/Dicklesworthstone/franken_forestry/blob/main/docs/timberland/README.md#where-a-second-survey-can-help).`,
        body: `<div class="scene-view"><canvas tabindex="0" role="img" aria-label="Two laser surveys of a pine stand. The earlier survey on the left shows a denser canopy. The later survey on the right shows open rows."></canvas><p class="hud-card hud-tl"><span class="micro">Before</span>Flown between March 2016 and October 2017</p><p class="hud-card hud-tr"><span class="micro">After</span>Flown in March 2018</p></div><div class="scene-bar">${range("wipe", "Before and after", 0, 100, 1, 50, "50% before")}<ul class="legend"><li style="--k:#6b5440">Ground</li><li style="--k:#4f8a63">Mid-height</li><li style="--k:#edf299">Tree tops</li></ul></div>`,
      }),
    }),
  map: (ref) =>
    section({
      ref,
      id: "map",
      eyebrow: "499.6 million acres",
      title: "How good is the data *for your county*?",
      kicker:
        "The Forest Service estimates timberland from sample plots, so every county figure has a sampling error. Choose the error you could live with, and the counties that miss it go dark.",
      body: figure({
        name: "map",
        todo: "Pick a measure and a limit. Tap a county for its numbers.",
        kind: "public",
        ref,
        note: `Forest Inventory and Analysis estimates from EVALIDator cover private and public timberland. Volume, net growth and removals refer to growing-stock trees. Sampling error is one standard error as a share of the estimate, rounded up to a tenth of a percent. Twelve reporting areas in Connecticut and Alaska count here but lack matching outlines. [How the table was built](${readme("Where is timberland concentrated?")}).`,
        body: `<div class="controls maptop">${seg("measure", "Measure", map.MEASURES.map(([label], i) => [String(i), label] as [string, string]), "0")}${range("limit", "Largest error you accept", 5, 100, 1, 20, "20%")}<label class="county"><span>Find a county</span><input type="search" list="counties" data-county placeholder="Sabine, TX" autocomplete="off" spellcheck="false"></label><datalist id="counties"></datalist></div><div class="mapview" data-wait><canvas role="img" aria-label="Map of US counties, lit where the sampling error is within the limit"></canvas><div class="mapcard" data-card hidden></div></div><ul class="legend maplegend"><li style="--k:#b9e0f4">Small error</li><li style="--k:#3a86b4">Close to your limit</li><li style="--k:#2b3a30">Over your limit</li><li style="--k:#0f1511">No estimate</li></ul><p class="answer" data-said>${map.said(0, 20, map.AT_TWENTY[0]!)}</p>`,
      }),
    }),
  gym: (ref) =>
    section({
      ref,
      id: "gym",
      eyebrow: "Luck looks like skill",
      title: "Try enough bad ideas and *one will win*.",
      kicker:
        "None of these policies does anything. Each is scored on 40 matched worlds where only chance differs. Submit enough of them and an ordinary 5% test declares a winner. FrankenForestry’s rule makes every new attempt clear a higher bar.",
      more: ["The gym’s scoring rules", "27"],
      body: figure({
        name: "gym",
        todo: "Submit more useless policies.",
        kind: "live",
        ref,
        note: "A simulation in your browser. The i-th attempt is tested at 0.05 / (i × (i + 1)), and those shares add up to 5% in total. The rule is written into the plan; the sealed worlds it will judge are still being built.",
        body: `${host(gym.chart(gym.start, 900))}<div class="controls">${range("tries", "Policies submitted", 1, gym.MOST, 1, gym.start.tries, String(gym.start.tries))}<div class="toggles"><button type="button" class="btn sm" data-again>${icon("redo")}Draw again</button></div></div><div class="reads" data-reads>${gym.said(gym.start)}</div>`,
      }),
    }),
  refusals: (ref) =>
    section({
      ref,
      id: "refusals",
      eyebrow: "Refusals an agent can use",
      title: "A bad question gets *a useful no*.",
      kicker: `When a request makes no sense, the command line returns a numbered refusal that names the problem. The registry has ${counts.refusals} of them so far, and ${counts.fixes} come with a written fix that an agent can read and act on.`,
      more: ["Every refusal in the plan", "appendix-i"],
      body: figure({
        name: "refusals",
        todo: "Pick a request and read the answer.",
        kind: "registry",
        ref,
        note: "The code, exit status and hint are copied from the project’s refusal registry each time this site is built.",
        body: refusals(),
      }),
    }),
  authority: (ref) =>
    section({
      ref,
      id: "authority",
      eyebrow: "What an agent may do alone",
      title: "Give authority *as fast as results arrive*.",
      kicker:
        "You know within days if a truck went to the wrong mill. You may not know for decades if selling the land was a mistake. The plan lets an agent act alone only where a bad call shows up quickly and its cost is capped.",
      more: ["The full rules on authority", "28"],
      body: figure({
        name: "authority",
        todo: "How long until you know?",
        kind: "design",
        ref,
        note: "This is the design in §28 of the plan. Today every action runs in simulation, and no agent has authority over a real forest.",
        body: `<ol class="clock"><li><p class="when">Days</p><h4>Sending a load</h4><p>Once a controlled trial has backed it up, an agent may hold a standing permit with a spending cap, an expiry date and an off switch.</p></li><li><p class="when">Weeks</p><h4>Paying for a cruise</h4><p>Allowed inside a fixed budget.</p></li><li><p class="when">Months</p><h4>Awarding a sale</h4><p>Only as a line in a plan that a person has already approved.</p></li><li class="human"><p class="when">Decades</p><h4>Selling land</h4><p>A person signs each one. Land sales and conservation easements need two.</p></li></ol>`,
      }),
    }),
};

export const renderChapters = (ref: Refs) =>
  chapters.map((c) => chapterOpen(c) + c.sections.map(([id]) => sections[id]!(ref)).join("") + chapterClose).join("");
