import { chapters, facts, renderChapters } from "./chapters";
import { AT_TWENTY, AREAS } from "./figures/map";
import { repo } from "./layout";
import { dollars } from "./model/money";
import { icon, range, seg, title, type Refs } from "./parts";
import { count } from "./questions";
import { readme } from "./readme";
import { counts } from "./refusals";

export { chapters };

export const homeNav = chapters
  .map(
    (c) =>
      `<a href="#${c.id}" data-spy="${c.id}" style="--chapter:${c.colour}"><span class="joint" aria-hidden="true"></span>${c.short}</a>`,
  )
  .join("");

const stats: [n: string, label: string, note: string, to: string][] = [
  [dollars(facts.haul, 0), "more from the same 12 trucks", "After moving eight of them to other mills.", "#dispatch"],
  [dollars(facts.short, 0), "missing from a statement that adds up", "Found by checking it truck by truck.", "#audit"],
  [dollars(facts.check, 0), "is the most a volume check is worth", "On this tract, with these three bids.", "#cruise"],
  [String(AT_TWENTY[3]), `of ${AREAS.toLocaleString("en-US")} reporting areas have a removals estimate within the 20% limit`, "The limit applies to relative sampling error.", "#map"],
  [String(counts.fixes), "errors that say how to fix them", "Each has its own number, for people and for AI agents.", "#refusals"],
];

const hero = () => `
<section class="hero stand-hero" aria-labelledby="hero-title" id="fig-hero" data-fig="hero">
<div class="lineup"><picture><source media="(max-width: 999px)" srcset="/media/lineup-tall.webp" width="1080" height="1180"><img src="/media/lineup.webp" width="1920" height="1056" alt="" fetchpriority="high"></picture><canvas role="img" aria-label="A pine plantation at dawn. As the years pass the stand is thinned, grows, is cut and is planted again."></canvas></div>
<div class="wrap hero-copy"><p class="pill"><span class="joint on" aria-hidden="true"></span>Free<i></i>Source on GitHub<i></i>Works offline</p>
<h1 class="d1" id="hero-title"><span>Run the</span> <span>numbers <em class="g">before</em></span> <span><em class="g">you cut</em>.</span></h1>
<p class="lede">FrankenForestry is for people who own, manage, buy or haul timber. It compares bids, routes trucks, checks what the mill paid you, and works out whether to cut this year or wait. Each answer comes with the price or date that would change it.</p>
<div class="cta"><a class="btn go" href="#sell">Try it on a sample tract${icon("down")}</a><a class="btn" href="${repo}">${icon("star")}GitHub</a></div></div>
<div class="wrap console-wrap"><div class="console"><div class="console-place"><p class="micro">In 2026</p>${seg("thin", "What to do in 2026", [["yes", "Thin the stand"], ["no", "Leave it alone"]], "yes")}</div><div class="console-dials one">${range("clock", "Year", 2026, 2075, 0.05, 2026, "2026")}</div><div class="console-out"><p class="tally"><b data-n="volume">2,923</b> ft³ standing per acre</p><div class="tallybar" aria-hidden="true"><i data-bar="standing" style="flex-grow:1"></i><i data-bar="removed" style="flex-grow:0"></i></div><p class="tallykeys"><span class="standing"><b data-n="trees">220</b> trees an acre</span><span class="removed"><b data-n="removed">0</b> ft³ cut so far</span></p></div><button type="button" class="console-pause" data-pause aria-label="Pause" aria-pressed="false"><span class="on">${icon("pause")}</span><span class="off">${icon("play")}</span></button></div>
<p class="console-note">Fifty years of a made-up loblolly pine stand, following the project’s own growth example: planted in 2011, cut in 2041 and 2073. Growth rates are placeholders until they are fitted to field plots.</p></div></section>
<div class="wrap"><ul class="stats">${stats
  .map(([n, label, note, to]) => `<li><a href="${to}"><b>${n}</b><strong>${label}</strong><span>${note}</span></a></li>`)
  .join("")}</ul></div>
<section class="wrap field-review" aria-labelledby="review-title">
  <div><h2 id="review-title" class="d3">${title("What are you *trying to decide*?")}</h2>
  <p>A timber sale runs on other people’s numbers. The logger, the mill and the lender each bring a sheet, and it is easy to sign before anyone has added them together.</p>
  <p>These tools put the sheets together first. They read plain CSV files on your own computer, need no account, and keep every amount in whole cents.</p>
  <p><a class="more" href="/questions/">All ${count} worked examples${icon("right")}</a></p></div>
  <nav aria-label="Common questions">${(
    [
      ["Landowner", "Which bid leaves me the most cash?", "#bids"],
      ["Landowner", "Should I cut now or wait?", "#hold"],
      ["Timber buyer", "What is the most I can pay for this tract?", readme("How much can a buyer pay for the standing cut?")],
      ["Logger", "Which loads go to which mill?", "#dispatch"],
      ["Logger", "Will the mill pay before the loan is due?", readme("Will the mills pay in time to repay the draw?")],
      ["Bookkeeper", "Did the mill pay for every truck?", "#audit"],
      ["Forester", "Is another volume check worth the fee?", "#cruise"],
      ["AI developer", "How do I stop an agent gaming the score?", "#gym"],
    ] as const
  )
    .map(([who, what, to]) => `<a href="${to}"><span>${who}</span><b>${what}</b>${icon(to.startsWith("#") ? "right" : "out")}</a>`)
    .join("")}</nav>
</section>`;

/** Errors that cost money and look fine on paper, with what these tools do about each. */
const mistakes: [mistake: string, caught: string, to: string][] = [
  ["Adding up two log rules", "Doyle and Scribner give the same log different volumes. The engine won’t add them without a registered conversion.", "#refusals"],
  ["Trusting totals that match", "The audit goes ticket by ticket, so a missing load can’t hide behind a truck that was never yours.", "#audit"],
  ["Picking a winner in a near tie", "When the ranges overlap, the answer is “too close to call”, with the prices that would settle it.", "#hold"],
  ["Reading a blank as zero", "Land nobody has surveyed stays unknown. It never counts as land without timber.", "#refusals"],
  ["Improving an old forecast", "Forecasts go into a chained file before the outcome. Change an earlier one and the check fails.", readme("How do I register a forecast and its baselines?")],
];
const catches = () => `
<section class="catches" aria-labelledby="catches-title"><div class="wrap"><h2 class="d2" id="catches-title">${title("Five mistakes *it catches*.")}</h2><p class="lede">All five can sit in a spreadsheet without raising an error.</p><ul>${mistakes
  .map(([what, caught, to]) => `<li><a href="${to}"><b>${what}</b><span>${caught}</span>${icon(to.startsWith("#") ? "right" : "out")}</a></li>`)
  .join("")}</ul></div></section>`;

const running: [string, string][] = [
  ["Timber sale tools", "Bids, loans, purchases, dispatch, settlements, contractor bills and late payments. Python, with nothing to install."],
  ["Stand and harvest engine", "Projects a simulated stand, prices a harvest against holding, and fits cuts to crews, mills and cash. Rust."],
  ["Exact arithmetic", "Money and quantities are kept as integers. Green tons, dry tons and log rules can’t be mixed by accident."],
  ["Public forest field guide", "Maps, treatment records, county estimates and laser surveys that you can open offline."],
  ["Tamper-evident records", "Forecasts are registered in a chained file before the outcome, so changing an earlier one breaks the chain."],
];
const planned: [string, string][] = [
  ["Growth you can rely on", "The growth model has to be fitted to Forest Service plots and tested on plots it has never seen."],
  ["Sealed scoring for agents", "Hidden worlds, matched comparisons and a bar that rises with each attempt."],
  ["A first full forest", "A simulated 10,000 to 25,000 acres of East Texas and Louisiana pine, start to finish."],
  ["Hazards, carbon and steep ground", "Fire, wind, beetles, carbon projects and Pacific Northwest logging."],
  ["Company books", "Simulated harvests posted to FrankenAccounting."],
];

const commands: [label: string, code: string][] = [
  ["Get the code", "git clone https://github.com/Dicklesworthstone/franken_forestry.git\ncd franken_forestry"],
  ["Compare the three bids", "python3 -BI tools/timber_sale tools/timber_sale/example --cash 150000"],
  ["Check the mill’s statement", "python3 -BI tools/timber_sale tools/timber_sale/example --audit Ridge"],
];

const close = (ref: Refs, sections: number, words: string) => `
<section class="libcta" id="try" aria-labelledby="try-title"><div class="lattice" aria-hidden="true"></div><div class="wrap"><div class="try reveal"><div><p class="kick"><span class="joint on" aria-hidden="true"></span>Free under an MIT-based license</p><h2 class="d2" id="try-title">${title("Try it on *your own tract*.")}</h2><p class="lede">The timber sale tools need Python 3.9 or later and nothing else. Copy the example folder, put your own bids and volumes in the CSV files, and run the same command. Your files stay on your computer.</p><div class="cta"><a class="btn go" href="${repo}">${icon("star")}Open on GitHub</a><a class="btn" href="/questions/">Find your question${icon("right")}</a></div></div>
<ol class="shell">${commands
  .map(([label, code]) => `<li><p>${label}</p><div class="code"><button type="button" class="copy" data-copy hidden>Copy</button><pre tabindex="0"><code>${code}</code></pre></div></li>`)
  .join("")}</ol></div>
<div class="status reveal"><div><h3 class="micro"><span class="dot run" aria-hidden="true"></span>Works today</h3><ul>${running.map(([h, p]) => `<li><b>${h}</b><span>${p}</span></li>`).join("")}</ul></div><div><h3 class="micro"><span class="dot design" aria-hidden="true"></span>Still to come</h3><ul>${planned.map(([h, p]) => `<li><b>${h}</b><span>${p}</span></li>`).join("")}</ul></div></div>
<div class="plan-note reveal"><h2 class="d3">${title("Read *the whole plan*.")}</h2><p>The design is public: ${sections} sections and appendices, about ${words} words, covering growth, mills, markets, risk, regulation and the tests each part has to pass. The first milestone is in progress.</p><div class="cta"><a class="btn" href="/plan/">Open the plan${icon("right")}</a><a class="btn" href="${ref("40")}">Milestones</a><a class="btn" href="/search/" data-palette>${icon("search")}Search it</a></div></div></div></section>`;

export function home(o: { ref: Refs; sections: number; words: string }) {
  return hero() + renderChapters(o.ref) + catches() + close(o.ref, o.sections, o.words);
}
