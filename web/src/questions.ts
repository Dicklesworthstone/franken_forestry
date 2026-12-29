/** The guide's worked examples as a page of questions, grouped by the job they belong to. */
import { escape, repo } from "./layout";
import { icon, title } from "./parts";
import { picture } from "./pictures";
import { examples, type Example } from "./readme";

/** Each group runs from its first heading to the next group's, in the order readme.ts reads the guide. */
const GROUPS: [first: string, name: string, text: string, art: string, colour: string][] = [
  ["Which timber bid leaves the most cash?", "Selling a tract", "Compare offers, and check whether a loan is worth its cost.", "19", "#c3e069"],
  ["How much can a buyer pay for the standing cut?", "Buying standing timber", "Set a ceiling, pick tracts and know when to walk away.", "17", "#e4b45c"],
  ["Which loads should go to each mill?", "Sending loads to mills", "Match trucks to intake slots.", "24", "#ee9f5f"],
  ["Did the buyer credit every load?", "Checking what you were paid", "Hold statements, invoices and contractor bills against scale tickets.", "25", "#fb7185"],
  ["Which loads should I cut with the cash I have?", "Running a shift on the cash you have", "Late payments, rejected loads, returned checks and closed mills.", "12", "#6cc8f7"],
  ["What if the buyer pays later?", "Cutting now or holding", "Payment dates, mill credit, truck capacity and price pressure around one harvest.", "15", "#6fd6a0"],
  ["How much timber is on the mapped stands?", "Planning a property", "Share crews and capacity across stands, and price what more capacity is worth.", "16", "#b7a2fb"],
  ["How much sawlog volume does the cruise support?", "Cruising and checking volume", "Decide whether another measurement would change what you do.", "14", "#6fd6a0"],
  ["What if the earlier harvest earns cash sooner?", "Following a stand for decades", "Two rotations, the crew bills and the cash that arrives in between.", "1", "#e6cf6c"],
  ["How do I pin the first copy of a publisher’s terms?", "Keeping source records", "Capture public data with its terms, and recover when a download fails.", "appendix-h", "#e4b45c"],
  ["Where is timberland concentrated?", "Reading public forest data", "Inventory plots, satellite change maps and timber price reports.", "13", "#6cc8f7"],
  ["How do I check the forecast inputs against the mirror?", "Forecasts and the books", "Register a forecast before the outcome, then prove it was not changed.", "10", "#8fd0c4"],
];
const same = (a: string, b: string) => a.replaceAll("’", "'") === b.replaceAll("’", "'");
const starts = GROUPS.map(([first]) => {
  const i = examples.findIndex((e) => same(e.title, first));
  if (i < 0) throw Error(`The guide has no question “${first}”`);
  return i;
});
if (starts.some((s, i) => i > 0 && s <= starts[i - 1]!)) throw Error("The guide's questions changed order");
export const groups = GROUPS.map(([, name, text, art, colour], i) => ({
  name,
  text,
  art,
  colour,
  list: examples.slice(starts[i], starts[i + 1]).filter((e) => e.title.endsWith("?")),
}));
export const count = groups.reduce((n, g) => n + g.list.length, 0);

/** A card whose guide answer opens with "No" leads instead with what Forestry does, from the same answer. */
export const LEADS: Record<string, string> = {
  "Does a simulated harvest reach the company books?":
    "Forestry prices the cash itself, checked against FrankenAccounting's rounding and currency tables, and can follow each simulated delivery into a disposable accounting book. It never opens a live company book.",
};
for (const title of Object.keys(LEADS))
  if (!groups.some((g) => g.list.some((e) => same(e.title, title)))) throw Error(`The questions page has no card “${title}”`);

/** Each question and job heading carries an id, so that search can point at the question that matched rather than at
 *  the page, which holds them all. */
const slug = (t: string) =>
  t
    .toLowerCase()
    .replace(/[’']/g, "")
    .replace(/[^a-z0-9]+/g, "-")
    .replace(/^-|-$/g, "");
export const ids = new Map(groups.flatMap((g) => g.list).map((e) => [e.title, `q-${slug(e.title)}`]));
if (new Set(ids.values()).size !== count) throw Error("Two questions on the questions page share an id");

const lead = (e: Example) => LEADS[e.title] ?? e.text.replace("In this synthetic sale, the", "The");
const row = (e: Example) => {
  const text = lead(e);
  return `<a class="card ask" href="${e.url}"><h3 id="${ids.get(e.title)}">${escape(e.title)}</h3>${text ? `<p>${escape(text)}</p>` : ""}</a>`;
};

export function questions() {
  return `<section class="lib-head"><div class="lattice" aria-hidden="true"></div><span class="glow" style="width:40rem;height:40rem;left:-12rem;top:-14rem;background:#3f5a22" aria-hidden="true"></span><div class="wrap lib-grid"><div><p class="kick"><span class="joint on" aria-hidden="true"></span>${count} worked examples</p><h1 class="d2">${title("What do you *need to know*?")}</h1><p class="lede">Each question opens a worked example, with the command to run and the answer it gives. Swap in your own CSV files to work on your own tract.</p><div class="cta"><a class="btn go" href="${repo}">${icon("star")}Get the code</a><a class="btn" href="/#try">How to run it${icon("right")}</a></div></div><nav class="jobs" aria-label="Jobs">${groups
    .map((g, i) => `<a href="#group-${i + 1}" style="--part:${g.colour}">${picture(g.art, g.colour, false)}<b>${escape(g.name)}</b><span>${g.list.length}</span></a>`)
    .join("")}</nav></div></section>
<div class="wrap" data-pagefind-body><label class="filter" data-filter data-pagefind-ignore hidden>${icon("search")}<span class="sr">Filter questions</span><input type="search" placeholder="Try loan, truck, cruise or invoice" autocomplete="off" spellcheck="false"><output aria-live="polite">${count}</output></label>${groups
    .map(
      (g, i) =>
        `<section class="shelf job" id="group-${i + 1}" style="--part:${g.colour}"><header><span class="job-art">${picture(g.art, g.colour)}</span><h2 id="${slug(g.name)}">${escape(g.name)}</h2><p>${escape(g.text)}</p></header><div class="cards">${g.list.map(row).join("")}</div></section>`,
    )
    .join("")}</div>`;
}
