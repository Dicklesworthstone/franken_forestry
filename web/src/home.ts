import { readFileSync } from "node:fs";
import { join } from "node:path";
import { art } from "./art";
import { chapters, facts, renderChapters } from "./chapters";
import { escape } from "./html";
import { repo } from "./layout";
import { dollars } from "./model/money";
import { read, ROLES } from "./model/roles";
import { project } from "./model/stand";
import { icon, range, seg, title, type Refs } from "./parts";
import { count } from "./questions";

export { chapters };

export const homeNav = chapters
  .map(
    (c) =>
      `<a href="#${c.id}" data-spy="${c.id}" style="--chapter:${c.colour}"><span class="joint" aria-hidden="true"></span>${c.short}</a>`,
  )
  .join("");

const opening = project(false)[0]!;
const pin = (name: string, text: string, value: string) => `<span class="label3d stem off" data-pin="${name}"><span class="t">${text}</span><b>${value}</b></span>`;

const hero = () => `
<section class="hero stand-hero" aria-labelledby="hero-title" id="fig-hero" data-fig="hero">
<div class="lineup"><picture><source media="(max-width: 999px)" srcset="/media/lineup-tall.webp" width="1080" height="1180"><img src="/media/lineup.webp" width="1920" height="1056" alt="" fetchpriority="high"></picture><canvas role="img" aria-label="A pine plantation at dawn. As the years pass the stand is thinned, grows, is cut and is planted again."></canvas><div class="scene-labels pins" aria-hidden="true">${pin("top", "Mean height", "58 ft")}${pin("trunk", "Trunk", "10.0 in")}${pin("floor", "Trees an acre", "220")}</div></div>
<div class="wrap hero-copy"><p class="pill"><span class="joint on" aria-hidden="true"></span>Free<i></i>Source on GitHub<i></i>Works offline</p>
<h1 class="d1" id="hero-title"><span>Run the</span> <span>numbers <em class="g">before</em></span> <span><em class="g">you cut</em>.</span></h1>
<p class="lede">Tools for people who own, manage, buy or haul timber. Compare bids, route trucks, check what the mill paid you, and see the price at which cutting beats waiting.</p>
<div class="cta"><a class="btn go" href="#steps">See what it does${icon("down")}</a><a class="btn" href="#try">Run it yourself</a></div></div>
<div class="hud-card stand-read"><p class="micro">Read this acre as a</p><div class="roles" role="group" aria-label="Read this acre as a" data-seg="role">${ROLES.map(([id, name], i) => `<button type="button" data-v="${id}" aria-pressed="${!i}">${name}</button>`).join("")}</div><dl data-read>${read("owner", opening, opening)
  .map(([k, v]) => `<dt>${k}</dt><dd>${v}</dd>`)
  .join("")}</dl><p class="stand-basis"><span class="ev estimated">Modelled</span><span class="ev assumed">Assumed growth rates</span></p></div>
<div class="wrap console-wrap"><div class="console"><div class="console-place"><p class="micro">In 2026</p>${seg("thin", "What to do in 2026", [["yes", "Thin the stand"], ["no", "Leave it alone"]], "yes")}</div><div class="console-dials one">${range("clock", "Year", 2026, 2075, 0.05, 2026, "2026")}</div><div class="console-out"><p class="tally"><b data-n="volume">2,923</b> ft³ standing per acre</p><div class="tallybar" aria-hidden="true"><i data-bar="standing" style="flex-grow:1"></i><i data-bar="removed" style="flex-grow:0"></i></div><p class="tallykeys"><span class="standing"><b data-n="trees">220</b> trees an acre</span><span class="removed"><b data-n="removed">0</b> ft³ cut so far</span></p></div><button type="button" class="console-pause" data-pause aria-label="Pause" aria-pressed="false"><span class="on">${icon("pause")}</span><span class="off">${icon("play")}</span></button></div>
<p class="console-note">Fifty years of a made-up loblolly pine stand, from the project’s own growth example. Planted in 2011, cut in 2041 and 2073.</p></div></section>`;

/** One timber sale from start to finish, with the question at each step and what the sample tract answers. */
const steps: { art: string; colour: string; who: string; ask: string; risk: string; value: string; label: string; to: string }[] = [
  { art: "14", colour: "#6fd6a0", who: "Forester", ask: "Is another volume check worth the fee?", risk: "A light stand can turn the best bid into the worst one.", value: dollars(facts.check, 0), label: "the most to pay for a check", to: "#cruise" },
  { art: "19", colour: "#c3e069", who: "Landowner", ask: "Which bid leaves me the most cash?", risk: "The top price can need $140,000 from you up front.", value: dollars(facts.lead, 0), label: "between first and second place", to: "#bids" },
  { art: "17", colour: "#e4b45c", who: "Logger", ask: "Where do I cut the stem?", risk: "Taking the best log first can leave a top nobody buys.", value: `+${dollars(facts.stem * 100, 0)}`, label: "on a thousand stems", to: "#cut" },
  { art: "24", colour: "#ee9f5f", who: "Dispatcher", ask: "Which loads go to which mill?", risk: "The mill that pays best runs out of slots.", value: `+${dollars(facts.haul, 0)}`, label: "from the same twelve trucks", to: "#dispatch" },
  { art: "25", colour: "#fb7185", who: "Bookkeeper", ask: "Did the mill pay for every truck?", risk: "A missing load can hide behind one that was never yours.", value: dollars(facts.short, 0), label: "short, though the totals match", to: "#audit" },
  { art: "15", colour: "#6cc8f7", who: "Landowner", ask: "Cut the rest now, or wait?", risk: "A near tie looks like a winner until you see the range.", value: dollars(facts.flip), label: "a tonne tips it toward cutting", to: "#hold" },
];
const journey = () => `
<section class="journey" id="steps" aria-labelledby="steps-title"><div class="wrap"><div class="journey-head reveal"><h2 class="d2" id="steps-title">${title("Six places a timber sale *leaks money*.")}</h2><p>One made-up tract, followed from the first cruise to the last payment. Each step is a figure you can play with below, and a command you can run on your own CSV files.</p></div>
<ol class="steps">${steps
  .map(
    (s, i) =>
      `<li class="reveal"><a class="step" href="${s.to}" style="--k:${s.colour}"><span class="step-n">${i + 1}</span><span class="step-art">${art(s.art, { colour: s.colour, detail: "thumb" }).replace("<svg ", '<svg preserveAspectRatio="xMidYMid slice" ')}</span><span class="step-body"><span class="micro">${s.who}</span><strong>${s.ask}</strong><span class="step-risk">${s.risk}</span><span class="step-pay"><b>${s.value}</b>${s.label}</span></span></a></li>`,
  )
  .join("")}</ol><p class="journey-more"><a class="more" href="/questions/">All ${count} worked examples${icon("right")}</a></p></div></section>`;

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
  ["compare", "Compare bids", "tools/timber_sale/example --cash 150000", "Every bid, every volume case, and the price that would change the winner."],
  ["dispatch", "Send the trucks", "tools/timber_sale/dispatch_example --dispatch", "Where each load goes, and what closing a mill would cost."],
  ["audit", "Check the mill", "tools/timber_sale/example --audit Ridge", "Each line that disagrees, split into quantity, product, rate and arithmetic."],
];
const close = (ref: Refs, sections: number, words: string) => `
<section class="libcta" id="try" aria-labelledby="try-title"><div class="lattice" aria-hidden="true"></div><div class="wrap"><div class="try reveal"><div class="try-copy"><p class="kick"><span class="joint on" aria-hidden="true"></span>Free under an MIT-based license</p><h2 class="d2" id="try-title">${title("Try it on *your own tract*.")}</h2>
<ol class="trysteps"><li><b>Get the code</b><div class="code"><button type="button" class="copy" data-copy hidden>Copy</button><pre tabindex="0"><code>git clone ${repo}.git
cd franken_forestry</code></pre></div></li><li><b>Copy the example folder</b><span>Put your own bids and volumes in the CSV files. They stay on your computer.</span></li><li><b>Run the same command</b><span>It needs Python 3.9 or later and nothing else.</span></li></ol>
<div class="cta"><a class="btn go" href="${repo}">${icon("star")}Open on GitHub</a><a class="btn" href="/questions/">Find your question${icon("right")}</a></div></div>
<div class="term" data-tabs><div class="term-tabs" role="group" aria-label="Sample commands">${runs.map(([id, tab], i) => `<button type="button" data-tab="${id}" aria-pressed="${!i}" aria-controls="run-${id}">${tab}</button>`).join("")}</div>${runs
  .map(
    ([id, , args, say], i) =>
      `<div class="term-run${i ? "" : " on"}" id="run-${id}"><div class="code"><button type="button" class="copy" data-copy hidden>Copy</button><pre class="ask" tabindex="0"><code>python3 -BI tools/timber_sale ${args}</code></pre></div><p>${say}</p><pre class="told" tabindex="0"><code>${paint(saved(id))}</code></pre></div>`,
  )
  .join("")}</div></div>
<div class="plan-note reveal"><div class="plan-art">${art("introduction", { colour: "#c3e069" })}</div><div><h2 class="d3">${title("Read *the whole plan*.")}</h2><p>The design is public: ${sections} sections and appendices, about ${words} words, on growth, mills, markets, risk, regulation and the tests each part has to pass.</p><div class="cta"><a class="btn" href="/plan/">Open the plan${icon("right")}</a><a class="btn" href="${ref("40")}">Milestones</a><a class="btn" href="/search/" data-palette>${icon("search")}Search it</a></div></div></div></div></section>`;

export function home(o: { ref: Refs; sections: number; words: string }) {
  return hero() + journey() + renderChapters(o.ref) + close(o.ref, o.sections, o.words);
}
