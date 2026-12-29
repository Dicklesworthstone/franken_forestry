import { calculator } from "./calculator";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { art } from "./art";
import { bento } from "./bento";
import { chapters, renderChapters } from "./chapters";
import * as bake from "./engine/bake";
import { facts } from "./facts";
import { escape } from "./html";
import { repo } from "./layout";
import { AGE, END, now, plot, read, ROLES, START, tally } from "./model/acre";
import { dollars } from "./model/money";
import { icon, range, seg, title, type Refs } from "./parts";
import { count } from "./questions";

export { chapters };

export const homeNav = chapters
  .map(
    (c) =>
      `<a href="#${c.id}" data-spy="${c.id}" style="--chapter:${c.colour}"><span class="joint" aria-hidden="true"></span>${c.short}</a>`,
  )
  .join("");

const opening = now(bake.thinned, START);
/** A copy of a hero still under a kilobyte, which home.css blurs where the still will be until it has loaded. */
const tiny = (name: string) => `url(data:image/webp;base64,${readFileSync(join(import.meta.dir, "../media", `${name}-tiny.webp`)).toString("base64")})`;
const pin =(name: string, text: string, value: string) => `<span class="label3d stem off" data-pin="${name}"><span class="t">${text}</span><b>${value}</b></span>`;

const hero = (asset: (file: string) => string) => `
<section class="hero stand-hero" aria-labelledby="hero-title" id="fig-hero" data-fig="hero" data-opening="${bake.thinned.years[0]!.trees}">
<div class="lineup" style="--tiny:${tiny("lineup-tall")};--tiny-wide:${tiny("lineup")}"><picture><source media="(max-width: 999px)" type="image/avif" srcset="${asset("/media/lineup-tall.avif")}" width="1122" height="1100"><source media="(max-width: 999px)" srcset="${asset("/media/lineup-tall.webp")}" width="1122" height="1100"><source type="image/avif" srcset="${asset("/media/lineup.avif")}" width="1920" height="1056"><img src="${asset("/media/lineup.webp")}" width="1920" height="1056" alt="" fetchpriority="high" onload="this.dataset.loaded=''"></picture><canvas role="img" aria-label="A pine plantation at dawn, grown from a real plot in Texas. As the years pass the stand is thinned, grows on and is harvested."></canvas><div class="scene-labels pins" aria-hidden="true">${pin("top", "This pine", "50 ft")}${pin("trunk", "This trunk", "9.6 in")}${pin("floor", "Trees an acre", "475")}</div></div>
<div class="wrap hero-copy"><p class="pill"><span class="joint on" aria-hidden="true"></span>Free<i></i>Source on GitHub<i></i><span class="wide-only">Rust, </span>running in this page</p>
<h1 class="d1" id="hero-title"><span>Cut the forest</span> <span><em class="g">here first</em>.</span></h1>
<p class="lede">FrankenForestry grows every tree, prices every log, routes every truck and checks every payment. Try a plan on the screen before you pay for it in the woods.</p>
<div class="cta"><a class="btn go" href="#labs">Try the live labs${icon("down")}</a><a class="btn" href="#try">Run it yourself</a></div></div>
<div class="hud-card stand-read"><p class="micro">Read this acre as a</p><div class="roles" role="group" aria-label="Read this acre as a" data-seg="role">${ROLES.map(([id, name], i) => `<button type="button" data-v="${id}" aria-pressed="${!i}">${name}</button>`).join("")}</div><dl data-read>${read("owner", opening, bake.thinned)
  .map(([k, v]) => `<dt>${k}</dt><dd>${v}</dd>`)
  .join("")}</dl></div>
<div class="wrap console-wrap"><div class="console"><div class="console-place"><p class="micro">In 2026</p>${seg("thin", "What to do in 2026", [["yes", "Thin the stand"], ["no", "Leave it alone"]], "yes")}</div><div class="console-dials two">${range("leave", "Trunk area to leave, an acre", 50, 130, 5, 80, "80 ft²")}${range("clock", "Year", START, END + 0.95, 0.05, START, String(START))}</div><div class="console-out" data-tally>${tally(opening, bake.thinned)}</div><button type="button" class="console-pause" data-pause aria-label="Pause" aria-pressed="false"><span class="on">${icon("pause")}</span><span class="off">${icon("play")}</span></button></div>
<p class="console-note"><span>Forest Service plot ${plot.plot}, ${plot.county} County, Texas: ${plot.trees.length} measured pines, ${AGE} years old in ${START}.</span><span class="meter"><i class="joint on" aria-hidden="true"></i><b data-speed>Growing them now</b></span></p></div></section>`;

/* ---------- What changes ---------- */
const VERSUS: [job: string, usual: string, ours: string, to: string][] = [
  ["Pick the harvest year", "A yield table and a rule of thumb", "4,096 plans raced through the same futures, and the winner tested again", "#race"],
  ["Stress-test site hazards", "Flat yield curves and static weather", "30 species on sloped terrain, leaning to the light, through ocean cycles, storms, fire, floods and pests", "#biophysical"],
  ["Compare bids", "Price per ton", "Cash you keep at three volumes, and the cash you need up front", "#bids"],
  ["Cut a stem", "By eye, the dearest log first", "Every way to cut it priced, and the best one proved", "#stem"],
  ["Route the trucks", "Last week’s list", "The best use of today’s slots, and what a closed mill would cost", "#dispatch"],
  ["Check the mill", "Compare the totals", "Every ticket matched, and the scale watched after each load", "#audit"],
  ["Trust the number", "Ask whoever built the spreadsheet", "Run it again and get the same bits, or a written reason why not", "#same"],
];
const versus = () => `
<section class="versus" aria-labelledby="versus-title"><div class="wrap"><div class="bento-head reveal"><h2 class="d2" id="versus-title">${title("Seven decisions, *worked out*.")}</h2><p>Each of these is a live figure above. Pick one to go back and try it.</p></div><div class="versus-table reveal" role="table" aria-label="How seven decisions are usually made and how FrankenForestry makes them"><div role="row" class="versus-head"><span role="columnheader">The job</span><span role="columnheader">The usual way</span><span role="columnheader">With FrankenForestry</span></div>${VERSUS.map(([job, usual, ours, to]) => `<div role="row"><b role="rowheader"><a href="${to}">${job}</a></b><span role="cell">${usual}</span><span role="cell" class="ours">${icon("check")}${ours}</span></div>`).join("")}</div></div></section>`;

/* ---------- Running it ---------- */
const saved = (name: string) => readFileSync(join(import.meta.dir, "model/output", `${name}.txt`), "utf8").trimEnd();
/** The tool's own output, with its amounts picked out. */
const paint = (text: string) =>
  escape(text)
    .split("\n")
    .map((l, i) => {
      const line = l.replace(/-\$[\d,.]+/g, '<span class="tk-bad">$&</span>').replace(/(?<![-\d>])\$[\d,.]+\d/g, '<span class="tk-n">$&</span>');
      return i === 0 ? `<b>${line}</b>` : line;
    })
    .join("\n");
export const runs: [id: string, tab: string, args: string, say: string][] = [
  ["compare", "Compare bids", "timber_sale/example --cash 150000", "Every bid, every volume case, and the price that would change the winner."],
  ["dispatch", "Send the trucks", "timber_sale/dispatch_example --dispatch", "Where each load goes, and what closing a mill would cost."],
  ["audit", "Check the mill", "timber_sale/example --audit Ridge", "Each line that disagrees, split into quantity, product, rate and arithmetic."],
];
const stepCommand = (cmd: string) =>
  `<div class="code"><button type="button" class="copy" data-copy hidden>Copy</button><pre tabindex="0"><code>${cmd}</code></pre></div>`;
const close = (sections: number, words: string) => `
<section class="libcta" id="try" aria-labelledby="try-title"><div class="lattice" aria-hidden="true"></div><div class="wrap"><div class="try reveal"><div class="try-copy"><p class="kick"><span class="joint on" aria-hidden="true"></span>Free under an MIT-based license</p><h2 class="d2" id="try-title">${title("Try it on *your own tract*.")}</h2>
<ol class="trysteps">
<li><b>Download the calculator</b><span>Unzip it, then open a terminal in the folder that now holds <code>timber_sale</code>.</span><a class="btn go" href="${calculator.url}" download>${icon("down")}timber-sale.zip, ${Math.round(calculator.bytes.length / 1000)} KB</a></li>
<li><b>Compare your offers</b><span>With <a href="https://www.python.org/downloads/">Python 3.9 or later</a>, answer a few questions about your timber and the bids. On Windows, type <code>py</code> in place of <code>python3</code>.</span>${stepCommand("python3 timber_sale --new my-sale")}</li>
<li><b>Explore the examples</b><span>Run <code>python3 timber_sale</code> for the menu. You can also copy the example folder and edit the CSV files yourself.</span></li></ol>
<div class="cta"><a class="btn" href="${repo}">${icon("star")}Open on GitHub</a><a class="btn" href="/questions/">${count} worked examples${icon("right")}</a></div></div>
<div class="term" data-tabs><div class="term-tabs" role="group" aria-label="Sample commands">${runs.map(([id, tab], i) => `<button type="button" data-tab="${id}" aria-pressed="${!i}" aria-controls="run-${id}">${tab}</button>`).join("")}</div>${runs
  .map(
    ([id, , args, say], i) =>
      `<div class="term-run${i ? "" : " on"}" id="run-${id}"><div class="code"><button type="button" class="copy" data-copy hidden>Copy</button><pre class="ask" tabindex="0"><code>python3 timber_sale ${args}</code></pre></div><p>${say}</p><pre class="told" tabindex="0"><code>${paint(saved(id))}</code></pre></div>`,
  )
  .join("")}</div></div>
<div class="plan-note reveal"><div class="plan-art">${art("introduction", { colour: "#c3e069" })}</div><div><h2 class="d3">${title("Read *the whole plan*.")}</h2><p>The design is public: ${sections} sections and appendices, about ${words} words, on growth, mills, markets, risk, regulation and the tests each part has to pass.</p><div class="cta"><a class="btn" href="/plan/">Open the plan${icon("right")}</a><a class="btn" href="/search/" data-palette>${icon("search")}Search it</a><a class="btn" href="/downloads/fforest-web-source.zip" download>Browser client source (.zip)</a><a class="btn" href="/downloads/ff-machines-source.zip" download>Physics source (.zip)</a></div></div></div></div></section>`;

/** Amounts for the page's title, its description and its share card. */
export const headline = {
  race: `$${Math.round(bake.race.freshGain).toLocaleString("en-US")}`,
  haul: dollars(facts.haul, 0),
  short: dollars(facts.short, 0),
};

export function home(o: { ref: Refs; sections: number; words: string; asset: (file: string) => string }) {
  return hero(o.asset) + bento() + renderChapters(o.ref) + versus() + close(o.sections, o.words);
}
