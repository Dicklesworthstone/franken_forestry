/** The README's worked examples as a page of questions, grouped by the job they belong to. */
import { escape, repo } from "./layout";
import { icon, title } from "./parts";
import { examples, type Example } from "./readme";

/** Each group runs from its first heading to the next group's, in the README's own order. */
const GROUPS: [first: string, name: string, text: string][] = [
  ["Which timber bid leaves the most cash?", "Selling a tract", "Compare offers, and check whether a loan is worth its cost."],
  ["How much can a buyer pay for the standing cut?", "Buying standing timber", "Set a ceiling, pick tracts and know when to walk away."],
  ["Which loads should go to each mill?", "Sending loads to mills", "Match trucks to intake slots."],
  ["Did the buyer credit every load?", "Checking what you were paid", "Hold statements, invoices and contractor bills against scale tickets."],
  ["Which loads should I cut with the cash I have?", "Running a shift on the cash you have", "Late payments, rejected loads, returned checks and closed mills."],
  ["What if the buyer pays later?", "Cutting now or holding", "Payment dates, mill credit, truck capacity and price pressure around one harvest."],
  ["How much timber is on the mapped stands?", "Planning a property", "Share crews and capacity across stands, and price what more capacity is worth."],
  ["How much sawlog volume does the cruise support?", "Cruising and checking volume", "Decide whether another measurement would change what you do."],
  ["What if the earlier harvest earns cash sooner?", "Following a stand for decades", "Two rotations, the crew bills and the cash that arrives in between."],
  ["How do I pin the first copy of a publisher’s terms?", "Keeping source records", "Capture public data with its terms, and recover when a download fails."],
  ["Where is timberland concentrated?", "Reading public forest data", "Inventory plots, satellite change maps and timber price reports."],
  ["How do I check the forecast inputs against the mirror?", "Forecasts and the books", "Register a forecast before the outcome, then prove it was not changed."],
];
const same = (a: string, b: string) => a.replaceAll("’", "'") === b.replaceAll("’", "'");
const starts = GROUPS.map(([first]) => {
  const i = examples.findIndex((e) => same(e.title, first));
  if (i < 0) throw Error(`The README has no question “${first}”`);
  return i;
});
if (starts.some((s, i) => i > 0 && s <= starts[i - 1]!)) throw Error("The README's questions changed order");
export const groups = GROUPS.map(([, name, text], i) => ({
  name,
  text,
  list: examples.slice(starts[i], starts[i + 1]).filter((e) => e.title.endsWith("?")),
}));
export const count = groups.reduce((n, g) => n + g.list.length, 0);

const card = (e: Example) =>
  `<a class="card ask" href="${e.url}"><strong>${escape(e.title)}</strong><p>${escape(e.text)}</p>${e.runs ? `<span class="row"><b>${e.runs}</b></span>` : ""}</a>`;

export function questions() {
  return `<section class="lib-head"><div class="lattice" aria-hidden="true"></div><span class="glow" style="width:40rem;height:40rem;left:-12rem;top:-14rem;background:#3f5a22" aria-hidden="true"></span><div class="wrap"><p class="kick"><span class="joint on" aria-hidden="true"></span>${count} worked examples</p><h1 class="d2">${title("What do you *need to know*?")}</h1><p class="lede">Each question opens a worked example in the README, with the command to run and the answer it gives. The examples use invented tracts and prices. Replace the CSV files with your own to work on a real one.</p><div class="cta"><a class="btn go" href="${repo}">${icon("star")}Get the code</a><a class="btn" href="/#try">How to run it${icon("right")}</a></div></div></section>
<div class="wrap" data-pagefind-body><label class="filter" data-filter hidden>${icon("search")}<span class="sr">Filter questions</span><input type="search" placeholder="Try loan, truck, cruise or invoice" autocomplete="off" spellcheck="false"><output aria-live="polite">${count}</output></label>${groups
    .map(
      (g, i) =>
        `<section class="shelf" id="group-${i + 1}"><header><h2>${escape(g.name)}</h2><span>${escape(g.text)}</span></header><div class="cards">${g.list.map(card).join("")}</div></section>`,
    )
    .join("")}</div>`;
}
