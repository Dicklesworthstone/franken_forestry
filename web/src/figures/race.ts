/**
 * Four thousand and ninety-six ways to manage one real stand, grown and raced by the engine. The left picture draws
 * the 256 thinning schedules as they grow; the grid has a cell for each plan, and the cells go out round by round.
 */
import growth from "../../wasm/data/growth.json";
import { latest, run } from "../engine/client";
import {
  planOf,
  PLAN_YEARS,
  PLANS,
  plansOpen,
  plansYear,
  race,
  sum,
  type Prices,
  type Race,
  type Tree,
} from "../engine/jobs";
import { $, clamp, fit, fmt, loop, onWidth, range, reduced, room, seen, spent, stored } from "./lib";
import { patch } from "./patch";

const plot = growth.plots[0]!;
export const stand = { trees: plot.now as unknown as Tree[], year: 2025, age: 16 };
/** Thin once at 18 to 70 square feet an acre, clear-cut at 30: the plan every other is measured against. */
export const usual = [13, 0, 0] as const;
/** Opens at the average Texas stumpage for November and December 2025, to the nearest dollar. */
export const start = { pulp: 6, chip: 15, saw: 29, rate: 0.05 } satisfies Prices;
/** How far growth ran from the model on the 45 intervals from 25 plots held out of the fit, as a standard deviation of logarithms. */
export const miss = (() => {
  const logs = growth.score.rows.filter((r) => !r.shown).map((r) => Math.log(r.seen / r.model));
  const mean = logs.reduce((a, b) => a + b, 0) / logs.length;
  return Math.sqrt(logs.reduce((a, b) => a + (b - mean) ** 2, 0) / (logs.length - 1));
})();
export const ask = (p: Prices, seed = 1) => race(p, seed, usual, { swing: 0.2, miss, land: 1200 });
export const ROUNDS = [
  [4096, 16, "futures each"],
  [1024, 32, "futures each"],
  [512, 64, "futures each"],
  [8, 64, "new futures each"],
] as const;

const usd = (v: number) => `$${fmt(Math.abs(v))}`;
const when = (at: number) => stand.year + at;

/** A plan in words. */
export function words(index: number) {
  const p = planOf(index);
  const thin = [p.first, p.second].flatMap((c) => (c ? [`${when(c.at)} to ${c.leave} ft²`] : []));
  const cuts = thin.length ? `Thin in ${thin.join(" and ")}. ` : "No thinning. ";
  return `${cuts}Harvest in ${when(p.harvest)}, at age ${stand.age + p.harvest}.`;
}

/* ---------- Colour ---------- */
type Rgb = [number, number, number];
const STOPS: [number, Rgb][] = [
  [-1, [58, 30, 22]],
  [-0.35, [92, 58, 34]],
  [0, [44, 62, 44]],
  [0.35, [72, 132, 78]],
  [0.75, [176, 212, 92]],
  [1, [240, 250, 160]],
];
/** From −1, the worst plans, through 0, the usual plan, to 1, the best. */
export function tint(t: number): Rgb {
  const v = clamp(t, -1, 1);
  const i = Math.max(1, STOPS.findIndex(([at]) => v <= at));
  const [a, from] = STOPS[i - 1]!;
  const [b, to] = STOPS[i]!;
  const k = (v - a) / (b - a);
  return [0, 1, 2].map((c) => Math.round(from[c]! + (to[c]! - from[c]!) * k)) as Rgb;
}
/** Each plan's place between the worst twentieth and the best. */
export function places(r: Race): Float32Array {
  const sorted = Float64Array.from(r.gains).sort();
  const low = Math.min(-1, sorted[Math.floor(PLANS * 0.05)]!);
  const high = Math.max(1, sorted[PLANS - 1]!);
  return Float32Array.from(r.gains, (g) => (g < 0 ? -g / low : g / high));
}
/**
 * Where a plan sits in the 64 × 64 grid. Across: no second thinning, then one after 9, 11 or 13 years, sixteen harvest
 * years in each. Down: no first thinning, then seven years of nine targets.
 */
export const cell = (index: number): [x: number, y: number] => {
  const harvest = index % 16;
  const schedule = Math.floor(index / 16);
  return [(schedule % 4) * 16 + harvest, Math.floor(schedule / 4)];
};
const at = (x: number, y: number) => (y * 4 + Math.floor(x / 16)) * 16 + (x % 16);
/**
 * Each cell's colour once the grid shows a race's own colours, as the start of the string a frame sets for it (the
 * fade and a bracket finish it), the whole string for a cell at full strength, and the cell's place in the grid.
 */
export function fills(past: Float32Array, place: Float32Array) {
  const head: string[] = [];
  const xy = new Uint8Array(PLANS * 2);
  for (let i = 0; i < PLANS; i++) {
    const [cr, cg, cb] = tint(past[i]! + (place[i]! - past[i]!) * 1);
    head.push(`rgba(${cr},${cg},${cb},`);
    [xy[i * 2], xy[i * 2 + 1]] = cell(i);
  }
  return { past, place, head, whole: head.map((h) => `${h}${1})`), xy };
}

/* ---------- The words and the winner ---------- */
/** The winner's sales in order, with the tons of each product. */
export function sales(r: Pick<Race, "sales">, prices: Prices, w: number) {
  const h = 212;
  const l = 4;
  const most = Math.max(...r.sales.map((s) => sum(s.tons)));
  const base = h - 44;
  const price = [prices.pulp, prices.chip, prices.saw];
  const bars = r.sales.map((s, i) => {
    let y = base;
    const cx = l + ((i + 0.5) / r.sales.length) * (w - 2 * l);
    const parts = s.tons.map((t, k) => {
      const tall = (t / most) * (base - 34);
      y -= tall;
      return tall > 0.3 ? `<rect class="p${k}" x="${(cx - 26).toFixed(1)}" y="${y.toFixed(1)}" width="52" height="${tall.toFixed(1)}" rx="3"/>` : "";
    });
    const cash = s.tons.reduce((a, t, k) => a + t * price[k]!, 0);
    const line = (cls: string, at: number, text: string) => `<text class="${cls}" x="${cx.toFixed(1)}" y="${at.toFixed(1)}" text-anchor="middle">${text}</text>`;
    return `${parts.join("")}${line("tw", y - 9, usd(cash))}${line("t", base + 17, String(when(s.at)))}${line("t", base + 32, `${fmt(sum(s.tons))} tons`)}`;
  });
  return `<svg class="chart salesmap" viewBox="0 0 ${w} ${h}" height="${h}" role="img" aria-label="${r.sales.map((s) => `${fmt(sum(s.tons))} tons an acre in ${when(s.at)}`).join(", ")}"><path class="axis" d="M${l} ${base}H${w - 4}"/>${bars.join("")}</svg>`;
}
/** How much of the winner's lead was luck: its gain in the race against its gain on futures it had never met. */
export function retest(r: Pick<Race, "raceGain" | "freshGain">) {
  const most = Math.max(r.raceGain, r.freshGain, 1);
  const row = (name: string, v: number, kind: string) =>
    `<p class="${kind}"><span>${name}</span><i style="width:${Math.max(1, (Math.max(0, v) / most) * 100).toFixed(1)}%"></i><b>${v < 0 ? "−" : "+"}${usd(v)}</b></p>`;
  return `<div class="retest">${row("In the race", r.raceGain, "raced")}${row("On 64 new futures", r.freshGain, "fresh")}</div>`;
}
/** A finalist's plan, in short. */
export function short(index: number) {
  const p = planOf(index);
  const thin = p.first ? [`thin ${when(p.first.at)} to ${p.first.leave} ft²`] : [];
  if (p.second) thin.push(`${p.first ? "again" : "thin"} ${when(p.second.at)}`);
  return [...thin, `cut ${when(p.harvest)}`].join(", ");
}
/** The eight finalists in the order the race left them, each with its gain on futures none of them had met. */
export function field(r: Race) {
  const most = Math.max(...r.finalistGains, 1);
  return `<ol class="field">${r.finalists
    .map((i, k) => {
      const v = r.finalistGains[k]!;
      return `<li${k ? "" : ' class="first"'} style="--v:${(Math.max(0.02, v / most) * 100).toFixed(1)}%"><b>${v < 0 ? "−" : "+"}${usd(v)}</b><span>${short(i)}</span></li>`;
    })
    .join("")}</ol>`;
}
/** What the winner's card draws. */
type Brief = Pick<Race, "finalists" | "sales" | "raceGain" | "freshGain">;
/** The card's race, for the page to carry beside the card drawn at build time. */
export const brief = (r: Race) =>
  JSON.stringify({ finalists: r.finalists.slice(0, 1), sales: r.sales, raceGain: r.raceGain, freshGain: r.freshGain } satisfies Brief);
export function winner(r: Brief, prices: Prices, w = 380) {
  const best = r.finalists[0]!;
  return `<p class="micro">The winner</p><p class="race-plan">${words(best)}</p>${sales(r, prices, w)}<ul class="swatches products"><li class="p0">Pulpwood</li><li class="p1">Chip-n-saw</li><li class="p2">Sawtimber</li></ul><p class="micro race-vs">Gain an acre over the usual plan</p>${retest(r)}`;
}
type Verdict = Pick<Race, "freshGain" | "raceGain" | "tied">;
/** The answer, in one span so that its card can hold it in the middle of the room it keeps. */
export const said = (r: Verdict) => `<span>${verdict(r)}</span>`;
const verdict = (r: Verdict) => {
  const lost = 1 - r.freshGain / r.raceGain;
  const ties = r.tied.filter(Boolean).length;
  const luck =
    r.raceGain > 0 && lost > 0.02
      ? `${Math.round(lost * 100)}% of its lead in the race was luck, and the retest took it off.`
      : "Its lead held on futures it had never met.";
  return `<b>${usd(r.freshGain)} an acre ${r.freshGain < 0 ? "less" : "more"} than the usual plan, in today’s money.</b> ${luck}${ties > 1 ? ` ${ties} finalists are too close to call, so you can pick the one that suits your cash.` : ""}`;
};
/**
 * Texts as long as any each part can show, for the room it keeps: every plan, in full and in short, and answers with
 * four-figure gains either way, a lead that was all luck or none of it, and every finalist tied or none.
 */
export function rooms() {
  const all = (f: (i: number) => string) => Array.from({ length: PLANS }, (_, i) => f(i));
  const tied = (n: number) => Array.from({ length: 8 }, (_, k) => k < n);
  const answers = [9_999, -9_999].flatMap((freshGain) =>
    [9_999, freshGain].flatMap((raceGain) => [0, 8].map((n) => said({ freshGain, raceGain, tied: tied(n) }))),
  );
  return { plans: all(words), shorts: all(short), said: answers };
}
export const rounds = (on: number) =>
  ROUNDS.map(([plans, futures, text], i) => `<li class="${i === on ? "on" : i < on ? "past" : ""}"><b>${fmt(plans)}</b><span>${futures} ${text}</span></li>`).join("") +
  `<li class="last${on > 3 ? " on" : ""}"><b>1</b><span>winner</span></li>`;

/* ---------- In the browser ---------- */
export default async function (root: HTMLElement) {
  const grid = $<HTMLCanvasElement>(root, "[data-grid]");
  const lines = $<HTMLCanvasElement>(root, "[data-lines]");
  const steps = $(root, "[data-rounds]");
  const card = $(root, "[data-winner]");
  const answer = $(root, "[data-said]");
  const rest = $(root, "[data-field]");
  const counter = $(root, "[data-count]");
  const took = $(root, "[data-took]");
  const tip = $(root, "[data-tip]");
  // The card comes drawn 380 px wide at build time, scaled to fit. Drawn again at the width it has, now and whenever
  // that changes, its chart keeps its height when the first race comes in (on a phone it grew by 58 px).
  let drawn = { r: JSON.parse(card.dataset.brief!) as Brief, prices: { ...start } };
  onWidth(card, (w) => patch(card, winner(drawn.r, drawn.prices, w - 2)));
  // The winner, the finalists and the answer each keep the room of the tallest they can show, so that a new race does
  // not move the page under them.
  room($(card, ".race-plan"), stored(card, "plans"), (px) => card.style.setProperty("--plan", `${px}px`));
  room($(rest, "li span"), stored(rest, "shorts"), (px) => rest.style.setProperty("--short", `${px}px`));
  room(answer, stored(answer));
  const prices: Prices = { ...start };
  let seed = 1;
  let shown: Race | undefined;
  let place: Float32Array = new Float32Array(PLANS);
  let past: Float32Array = new Float32Array(PLANS);
  /** Seconds into the showing of the current race. */
  let clock = 0;
  let quick = false;
  let cursor = -1;

  /* The 256 schedules, a line each. */
  const seriesOf: Float64Array[] = [];
  let size = { w: 0, h: 0, r: 1 };
  const drawLines = () => {
    const g = lines.getContext("2d")!;
    const { w, h, r } = size;
    g.setTransform(r, 0, 0, r, 0, 0);
    g.clearRect(0, 0, w, h);
    const l = 30;
    const x = (i: number) => l + (i / PLAN_YEARS) * (w - l - 6);
    const y = (v: number) => h - 20 - (v / 210) * (h - 30);
    g.font = "500 10.5px 'JetBrains Mono', monospace";
    g.fillStyle = "#a0ad98";
    g.strokeStyle = "rgba(221,236,205,.09)";
    g.lineWidth = 1;
    for (const v of [0, 100, 200]) {
      g.beginPath();
      g.moveTo(l, y(v));
      g.lineTo(w, y(v));
      g.stroke();
      g.fillText(String(v), 2, y(v) + 4);
    }
    for (const k of [0, 10, 20, 30]) g.fillText(String(stand.year + k), Math.min(w - 26, x(k) - (k ? 13 : 0)), h - 4);
    if (!seriesOf.length) return;
    const best = shown ? Math.floor(shown.finalists[0]! / 16) : -1;
    for (let s = 0; s < 256; s++) {
      if (s === best) continue;
      g.strokeStyle = `hsla(${88 + ((s >> 2) / 64) * 70},45%,58%,${best < 0 ? 0.34 : 0.13})`;
      g.beginPath();
      seriesOf.forEach((row, i) => (i ? g.lineTo(x(i), y(row[s]!)) : g.moveTo(x(i), y(row[s]!))));
      g.stroke();
    }
    if (best >= 0) {
      const end = planOf(shown!.finalists[0]!).harvest;
      g.strokeStyle = "#e9f28f";
      g.lineWidth = 2.4;
      g.beginPath();
      seriesOf.slice(0, end + 1).forEach((row, i) => (i ? g.lineTo(x(i), y(row[best]!)) : g.moveTo(x(i), y(row[best]!))));
      g.lineTo(x(end), y(0));
      g.stroke();
    }
  };
  fit(lines, (w, h, r) => {
    size = { w, h, r };
    drawLines();
  });

  /* The grid. */
  let box = { side: 0, r: 1 };
  /** Room around the cells for the rings, in pixels. The still picture behind has the same. */
  const edge = 10;
  const order = Float32Array.from({ length: PLANS }, (_, i) => ((i * 2654435761) >>> 0) / 4294967296);
  // Once the cells stop changing, a copy of them is kept and each frame draws only the rings over it. Drawing all 4,096
  // again took 18 ms a frame at phone size with the processor slowed four times, as long as the winner's ring pulsed.
  const still = document.createElement("canvas");
  let kept = false;
  // Worked out once a race for the frames that show the race's own colours: working them out again took about a third
  // of each frame of a race's first three seconds.
  let made: ReturnType<typeof fills> | undefined;
  const colours = () => (made?.place === place && made.past === past ? made : (made = fills(past, place)));
  const draw = () => {
    if (!shown || !box.side) return;
    const g = grid.getContext("2d")!;
    const { r } = box;
    const side = box.side - 2 * edge;
    const c = side / 64;
    const t = quick ? 9 : clock;
    const blend = quick ? clamp(clock / 0.4, 0, 1) : 1;
    // By then every cell has come in and every plan that goes out has gone, the last of them 0.65 s after round 3.
    const settled = quick ? blend === 1 : t >= 3.35;
    if (settled && kept) {
      g.setTransform(1, 0, 0, 1, 0, 0);
      g.clearRect(0, 0, grid.width, grid.height);
      g.drawImage(still, 0, 0);
      g.setTransform(r, 0, 0, r, edge * r, edge * r);
    } else {
      g.setTransform(r, 0, 0, r, edge * r, edge * r);
      g.clearRect(-edge, -edge, box.side, box.side);
      // The moment the plans of each round go out.
      const out = [0, 1.15, 1.95, 2.7];
      const fixed = blend === 1 ? colours() : undefined;
      for (let i = 0; i < PLANS; i++) {
        const born = clamp((t - order[i]! * 0.7) / 0.18, 0, 1);
        if (!born) continue;
        const reached = shown.rounds[i]!;
        const gone = reached > 3 ? 0 : clamp((t - out[reached]! - order[i]! * 0.35) / 0.3, 0, 1);
        const s = c * (0.86 - 0.3 * gone * (reached === 1 ? 1 : 0.45)) * born;
        const fade = 1 - gone * (reached === 1 ? 0.62 : reached === 2 ? 0.34 : 0.12);
        if (fixed) {
          g.fillStyle = gone ? `${fixed.head[i]}${fade})` : fixed.whole[i]!;
          g.fillRect((fixed.xy[i * 2]! + 0.5) * c - s / 2, (fixed.xy[i * 2 + 1]! + 0.5) * c - s / 2, s, s);
          continue;
        }
        const [x, y] = cell(i);
        const [cr, cg, cb] = tint(past[i]! + (place[i]! - past[i]!) * blend);
        g.fillStyle = `rgba(${cr},${cg},${cb},${fade})`;
        g.fillRect((x + 0.5) * c - s / 2, (y + 0.5) * c - s / 2, s, s);
      }
      g.fillStyle = "rgba(6,9,7,.95)";
      for (const k of [1, 2, 3]) g.fillRect(k * 16 * c - 1, 0, 2, side);
      if (settled) {
        // Setting the size clears the copy.
        [still.width, still.height] = [grid.width, grid.height];
        still.getContext("2d")!.drawImage(grid, 0, 0);
        kept = true;
      }
    }
    const ring = (i: number, radius: number, colour: string, width: number) => {
      const [x, y] = cell(i);
      g.strokeStyle = colour;
      g.lineWidth = width;
      g.beginPath();
      g.arc((x + 0.5) * c, (y + 0.5) * c, radius, 0, 7);
      g.stroke();
    };
    if (t > 2.7) {
      for (const i of shown.finalists.slice(1)) ring(i, c * 0.95, "rgba(255,255,255,.85)", 1.4);
      const pulse = reduced ? 0 : (clock * 0.6) % 1;
      ring(shown.finalists[0]!, c * 1.5, "#fff", 2.4);
      if (pulse) ring(shown.finalists[0]!, c * (1.5 + pulse * 3.2), `rgba(233,242,143,${1 - pulse})`, 1.6);
      ring(shown.usual, c * 0.95, "#fbbf24", 2);
    }
    if (cursor >= 0) ring(cursor, c * 1.05, "#6cc8f7", 2);
  };
  fit(grid, (w, _, r) => {
    box = { side: w, r };
    kept = false;
    draw();
  });
  let stage = -1;
  const anim = loop(root, (dt) => {
    clock += dt;
    const now = quick ? 4 : clock < 1.15 ? 0 : clock < 1.95 ? 1 : clock < 2.7 ? 2 : clock < 3.4 ? 3 : 4;
    if (shown && now !== stage) {
      stage = now;
      patch(steps, rounds(stage));
    }
    draw();
  }, false);

  const describe = (index: number) => {
    if (!shown) return;
    cursor = index;
    tip.hidden = index < 0;
    if (index >= 0) {
      const gain = shown.gains[index]!;
      const reached = shown.rounds[index]!;
      const fate = index === shown.finalists[0] ? "Winner" : index === shown.usual ? "The usual plan" : reached > 3 ? "Finalist" : `Out in round ${reached}`;
      patch(tip, `<b>${fate}: ${gain < 0 ? "−" : "+"}${usd(gain)} an acre</b><span>${words(index)}</span>`);
      const [x, y] = cell(index);
      // Its left edge at the cell's share of the grid, less that share of its own width, so that it stays inside the grid
      // wherever the cell is. At most 58% across, it ran up to 120 px off the right edge of a phone's grid, cut mid-word.
      const share = `${(((x + 0.5) / 64) * 100).toFixed(1)}%`;
      tip.style.left = share;
      tip.style.translate = `-${share} 0`;
      tip.style.top = y > 40 ? "auto" : `${((y + 2.5) / 64) * 100}%`;
      tip.style.bottom = y > 40 ? `${((65 - y) / 64) * 100}%` : "auto";
    }
    draw();
  };
  const under = (event: PointerEvent) => {
    const b = grid.getBoundingClientRect();
    const x = Math.floor(((event.clientX - b.left - edge) / (b.width - 2 * edge)) * 64);
    const y = Math.floor(((event.clientY - b.top - edge) / (b.height - 2 * edge)) * 64);
    return x < 0 || y < 0 || x > 63 || y > 63 ? -1 : at(x, y);
  };
  grid.addEventListener("pointermove", (e) => e.pointerType === "mouse" && describe(under(e)));
  grid.addEventListener("pointerdown", (e) => describe(under(e)));
  grid.addEventListener("pointerleave", (e) => e.pointerType === "mouse" && describe(-1));
  grid.addEventListener("blur", () => describe(-1));
  grid.addEventListener("keydown", (e) => {
    const step = { ArrowRight: [1, 0], ArrowLeft: [-1, 0], ArrowDown: [0, 1], ArrowUp: [0, -1] }[e.key];
    if (!step || !shown) return;
    e.preventDefault();
    const [x, y] = cell(cursor < 0 ? shown.finalists[0]! : cursor);
    describe(at(clamp(x + step[0]!, 0, 63), clamp(y + step[1]!, 0, 63)));
  });

  const go = latest(
    (o: { prices: Prices; seed: number; replay: boolean }) => run(ask(o.prices, o.seed), "plans"),
    ({ value, took: ms }, o) => {
      past = shown ? place : new Float32Array(PLANS);
      place = places(value);
      shown = value;
      kept = false;
      quick = !o.replay || reduced;
      clock = quick && reduced ? 9 : 0;
      stage = -1;
      if (reduced) patch(steps, rounds(4));
      drawn = { r: value, prices: o.prices };
      patch(card, winner(value, o.prices, Math.max(280, Math.round(card.clientWidth)) - 2));
      patch(answer, said(value));
      patch(rest, field(value));
      took.textContent = `${fmt(value.draws)} prices worked out in ${spent(ms)}`;
      root.dataset.raced = String(value.finalists[0]);
      drawLines();
      if (reduced) anim.poke();
      else anim.running = true;
    },
  );
  const again = (replay = false) => go({ prices: { ...prices }, seed, replay });
  const money = (v: number) => `$${v}`;
  range(root, "pulp", money, (v) => ((prices.pulp = v), again()));
  range(root, "chip", money, (v) => ((prices.chip = v), again()));
  range(root, "saw", money, (v) => ((prices.saw = v), again()));
  range(root, "rate", (v) => `${v}%`, (v) => ((prices.rate = v / 100), again()));
  $(root, "[data-again]").addEventListener("click", () => {
    seed++;
    again(true);
  });

  /* Grow every schedule first, a year at a time, so the lines draw as the engine works. */
  await run(plansOpen(stand.year, stand.age, stand.trees), "plans");
  const opening = growth.plots[0]!.now.reduce((a, t) => a + 0.005454154 * t[0]! ** 2 * t[3]!, 0);
  seriesOf.push(new Float64Array(256).fill(opening));
  let grown = 0;
  for (let k = 0; k < PLAN_YEARS; k++) {
    const { value, took: ms } = await run(plansYear(stand.trees.length), "plans");
    seriesOf.push(value);
    grown += ms;
    counter.textContent = `${fmt((k + 1) * 256)} acre-years grown in ${spent(grown)}`;
    drawLines();
  }
  root.dataset.grown = "";
  if (reduced) again(true);
  else seen(grid, () => again(true));
}
