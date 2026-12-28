/**
 * Plot 55 grown twice by the engine, from the crew's 2020 visit: thinned from below in 2026 and left alone, both cut in
 * 2041. The build draws the first year shown; the page grows both acres again in the worker and draws from that.
 */
import { run } from "../engine/client";
import { grow, sum, type Growth } from "../engine/jobs";
import { AGE, START, THIN, trees } from "../model/acre";
import { $, $$, clamp, loop, range, reduced, rng, room, stored } from "./lib";
import { patch } from "./patch";

export { START };
/** The final harvest, at 31. */
export const CUT = 2041;
export const END = CUT;
export const OPEN = 2036;
/** Square feet of trunk an acre the thinning leaves, as the hero's acre opens with. */
export const LEAVE = 80;
export const PICKS: [year: number, label: string][] = [
  [START, "Measured"],
  [THIN, "Thin"],
  [2029, `Age ${AGE + 9}`],
  [2032, `Age ${AGE + 12}`],
  [2035, `Age ${AGE + 15}`],
  [2038, `Age ${AGE + 18}`],
  [CUT, "Cut"],
];

export type Arm = "thinned" | "left";
export type Runs = Record<Arm, Growth>;
export const ask = (arm: Arm) =>
  grow(START, END - START + 1, trees, arm === "thinned" ? [{ year: THIN, leave: LEAVE }, { year: CUT, leave: 0 }] : [{ year: CUT, leave: 0 }]);

/* ---------- Each year, after that year's cut ---------- */
const field = (g: Growth, year: number, tree: number, k: 0 | 1 | 2 | 3) => g.each[((year - START) * g.count + tree) * 4 + k]!;
export interface Year {
  /** Trees an acre standing once the year's cut is out, and their quadratic mean diameter. */
  trees: number;
  dbh: number;
  /** Tons an acre standing, and of those, sawtimber. */
  tons: number;
  saw: number;
  /** Tons an acre cut this year, trees with them, and tons cut since the first visit. */
  cut: number;
  felled: number;
  removed: number;
}
export function year(g: Growth, y: number): Year {
  const b = g.years[y - START]!;
  let n = 0;
  let d2 = 0;
  for (let i = 0; i < g.count; i++) {
    const left = field(g, y, i, 2) - field(g, y, i, 3);
    n += left;
    d2 += left * field(g, y, i, 0) ** 2;
  }
  let removed = 0;
  for (let k = START; k <= y; k++) removed += sum(g.years[k - START]!.cut);
  return { trees: n, dbh: n > 1e-9 ? Math.sqrt(d2 / n) : 0, tons: sum(b.tons) - sum(b.cut), saw: b.tons[2] - b.cut[2], cut: sum(b.cut), felled: b.felled, removed };
}
/** Wood cut plus wood still standing, in the year given. */
export const yielded = (g: Growth, y = CUT) => year(g, y).removed + year(g, y).tons;
/** Sawtimber cut and standing, in the year given. */
export function sawn(g: Growth, y = CUT) {
  let s = 0;
  for (let k = START; k <= y; k++) s += g.years[k - START]!.cut[2];
  return s + year(g, y).saw;
}

const ft = (v: number) => Math.round(v).toLocaleString("en-US");
const inches = (v: number) => (v ? `${v.toFixed(1)} in` : "—");

/* ---------- Standing wood, year by year ---------- */
const TOP = 200;
const at = (y: number) => `${((y - START) / (END - START)) * 100}%`;
const level = (tons: number) => `${(1 - tons / TOP) * 100}%`;
const chartTitle = (y: number) => `Standing wood per acre, in tons. Both acres are cut in ${CUT}. The marker is at ${y}.`;

export function chart(runs: Runs, y: number) {
  // A cut drops straight down from the wood standing before it.
  const path = (g: Growth) => {
    const points: string[] = [];
    // The engine also answers for the bare January after the harvest, which the chart leaves out.
    g.years.slice(0, END - START + 1).forEach((b, i) => {
      points.push(`${i} ${(TOP - sum(b.tons)).toFixed(2)}`);
      if (sum(b.cut) > 0) points.push(`${i} ${(TOP - sum(b.tons) + sum(b.cut)).toFixed(2)}`);
    });
    return `M${points.join("L")}`;
  };
  const thin = path(runs.thinned);
  const left = path(runs.left);
  const ground = `L${END - START} ${TOP}L0 ${TOP}Z`;
  const marks = [START, 2023, THIN, 2031, 2036, END].map(
    (v) => `<text${[2023, 2031].includes(v) ? ' class="extra-year"' : ""} x="${at(v)}" y="100%" dy="21" text-anchor="${v === START ? "start" : v === END ? "end" : "middle"}">${v}</text>`,
  );
  const grid = [0, 50, 100, 150].map(
    (v) => `<line class="grid" x2="100%" y1="${level(v)}" y2="${level(v)}"/><text x="-8" y="${level(v)}" dy="4" text-anchor="end">${v}</text>`,
  );
  const spot = (g: Growth, kind: string) => `<circle class="spot ${kind}" cx="${at(y)}" cy="${level(year(g, y).tons)}" r="5"/>`;
  return `<svg class="chart rotmap" role="img" aria-label="${chartTitle(y)}">
<text class="label" x="-40" y="-17">Standing wood (tons/acre)</text>${grid.join("")}${marks.join("")}
<svg viewBox="0 0 ${END - START} ${TOP}" width="100%" height="100%" preserveAspectRatio="none" overflow="visible">
<path class="fill-left" d="${left}${ground}"/><path class="fill-thin" d="${thin}${ground}"/>
<path class="line-left" vector-effect="non-scaling-stroke" d="${left}"/><path class="line-thin" vector-effect="non-scaling-stroke" d="${thin}"/>
</svg>
<line class="cross" x1="${at(y)}" x2="${at(y)}" y1="-7" y2="100%"/>${spot(runs.left, "left")}${spot(runs.thinned, "thin")}</svg>`;
}

/* ---------- The acre from above ---------- */
interface Spot {
  x: number;
  y: number;
}
/** Trees stand in planted rows, a little out of line, in no order of size. A square acre is 208.7 feet on a side. */
function plant(n: number): Spot[] {
  const u = rng(3);
  const cols = Math.round(Math.sqrt(n * 0.72));
  const lines = Math.ceil(n / cols);
  const all = Array.from({ length: cols * lines }, (_, i) => ({
    x: ((i % cols) + 0.5 + (u() - 0.5) * 0.24) / cols,
    y: (Math.floor(i / cols) + 0.5 + (u() - 0.5) * 0.5) / lines,
    luck: u(),
  }));
  return all.sort((a, b) => a.luck - b.luck).slice(0, n);
}
/** Each measured tree stands for several an acre. It takes a run of spots, as many as it stood for at the first visit. */
function claims(g: Growth) {
  const starts: number[] = [];
  let c = 0;
  for (let i = 0; i < g.count; i++) {
    starts.push(Math.round(c));
    c += field(g, START, i, 2);
  }
  return { starts, spots: plant(Math.round(c)) };
}
const plots = new WeakMap<Growth, ReturnType<typeof claims>>();
const claimed = (g: Growth) => plots.get(g) ?? plots.set(g, claims(g)).get(g)!;

/** One path a size keeps dragging cheap with four hundred trees on the acre. */
function dots(spots: [Spot, number][], kind: string) {
  const sizes = new Map<number, string>();
  for (const [s, r] of spots) sizes.set(r, (sizes.get(r) ?? "") + `M${(8 + s.x * 224).toFixed(1)} ${(8 + s.y * 224).toFixed(1)}h0.01`);
  return [...sizes].map(([r, d]) => `<path class="${kind}" stroke-width="${(2 * r).toFixed(2)}" d="${d}"/>`).join("");
}

/** The acre in a year, each tree drawn to its trunk's width, with a stump for each tree cut so far. */
export function acre(g: Growth, arm: Arm, y: number) {
  const { starts, spots } = claimed(g);
  const live: [Spot, number][] = [];
  const stumps: [Spot, number][] = [];
  for (let i = 0; i < g.count; i++) {
    const from = starts[i]!;
    const end = starts[i + 1] ?? spots.length;
    // Rounding never lets a tree take another's spots.
    const upTo = (n: number) => Math.min(end, from + Math.max(0, Math.round(n)));
    // The thinning's stumps are the trees it took; mortality since leaves no mark.
    if (arm === "thinned" && y >= THIN) {
      for (let k = upTo(field(g, THIN, i, 2) - field(g, THIN, i, 3)); k < upTo(field(g, THIN, i, 2)); k++) stumps.push([spots[k]!, 1.6]);
    }
    if (y === CUT) for (let k = from; k < upTo(field(g, CUT, i, 2)); k++) stumps.push([spots[k]!, 1.6]);
    const r = Math.round(Math.max(1.1, field(g, y, i, 0) * 0.46) * 4) / 4;
    for (let k = from; k < upTo(field(g, y, i, 2) - field(g, y, i, 3)); k++) live.push([spots[k]!, r]);
  }
  const marks = dots(stumps, "stump") + dots(live, "crown") + dots(live.map(([s, r]) => [s, Math.max(0.6, Math.round(r * 0.22 * 4) / 4)]), "heart");
  const now = year(g, y);
  const what = now.trees > 0.5 ? `${ft(now.trees)} trees an acre` : `${ft(now.felled)} trees cut`;
  return `<svg class="acre" viewBox="0 0 240 240" role="img" aria-label="${arm === "thinned" ? "Thinned" : "Not thinned"} in ${y}, ${what}"><rect width="240" height="240" rx="14"/>${marks}</svg>`;
}

export function acres(runs: Runs, y: number) {
  const one = (arm: Arm, label: string) => {
    const r = year(runs[arm], y);
    const facts: [string, string][] = [
      [ft(r.trees), "trees an acre"],
      [inches(r.dbh), "trunk diameter"],
      [`${ft(r.saw)} t`, "sawtimber standing"],
      [`${ft(r.removed)} t`, "cut so far"],
    ];
    return `<div class="plot ${arm}"><p class="plot-name"><b>${label}</b><span>${ft(r.tons)} t standing</span></p>${acre(runs[arm], arm, y)}<dl>${facts.map(([v, k]) => `<div><dt>${k}</dt><dd>${v}</dd></div>`).join("")}</dl></div>`;
  };
  return one("thinned", `Thinned in ${THIN}`) + one("left", "Left alone");
}

export const caption = (runs: Runs, y: number) => `${y} · ${describe(runs, y)}`;
/** The caption, in one span so that its card can hold it in the middle of the room it keeps. */
export const said = (runs: Runs, y: number) => `<span>${caption(runs, y)}</span>`;
/** The caption of every year. */
export const answers = (runs: Runs) => Array.from({ length: END - START + 1 }, (_, i) => said(runs, START + i));
function describe(runs: Runs, y: number) {
  const a = year(runs.thinned, y);
  const b = year(runs.left, y);
  if (y === START) return `The crew’s first visit: ${ft(b.trees)} pines an acre, ${inches(b.dbh)} across, ${AGE} years old.`;
  if (y < THIN) return `One stand so far: ${ft(b.trees)} pines an acre, ${inches(b.dbh)} across and ${ft(b.tons)} tons of wood.`;
  if (y === THIN) {
    const before = year(runs.left, y);
    return `The thinning takes ${ft(a.felled)} of ${ft(before.trees)} pines, the smallest first: ${ft(a.cut)} tons. The trees left average ${inches(a.dbh)} across, against ${inches(before.dbh)}.`;
  }
  if (y === CUT) {
    return `Harvest at ${AGE + CUT - START}. The thinned acre has given ${ft(yielded(runs.thinned))} tons, ${ft(sawn(runs.thinned))} of them sawtimber; the acre left alone ${ft(yielded(runs.left))}, ${ft(sawn(runs.left))} of them sawtimber.`;
  }
  const share = ft(a.saw) === ft(a.tons) ? `All ${ft(a.tons)} tons on the thinned acre are sawtimber` : `${ft(a.saw)} of the thinned acre’s ${ft(a.tons)} tons are sawtimber`;
  return `The thinned pines are ${inches(a.dbh)} across, against ${inches(b.dbh)} left alone. ${share}, against ${ft(b.saw)} of ${ft(b.tons)}.`;
}

export default async function (root: HTMLElement) {
  const host = $(root, "[data-host]");
  const panels = $(root, "[data-acres]");
  const play = $<HTMLButtonElement>(root, "[data-play]");
  const jumps = $$(root, "[data-year]");
  const graph = $<SVGSVGElement>(host, ".rotmap");
  const marker = $<SVGLineElement>(graph, ".cross");
  const left = $<SVGCircleElement>(graph, ".spot.left");
  const thin = $<SVGCircleElement>(graph, ".spot.thin");
  // The caption keeps the room of the tallest it gives, so that the years going by do not move the page under it.
  room($(root, "[data-said]"), stored($(root, "[data-said]")));
  // Both acres are grown again here, by the engine in its worker, and everything below is drawn from that.
  const [a, b] = await Promise.all([run(ask("thinned")), run(ask("left"))]);
  const runs: Runs = { thinned: a.value, left: b.value };
  let elapsed = 0;
  const draw = (y: number) => {
    graph.setAttribute("aria-label", chartTitle(y));
    marker.setAttribute("x1", at(y));
    marker.setAttribute("x2", at(y));
    left.setAttribute("cx", at(y));
    thin.setAttribute("cx", at(y));
    left.setAttribute("cy", level(year(runs.left, y).tons));
    thin.setAttribute("cy", level(year(runs.thinned, y).tons));
    patch(panels, acres(runs, y));
    patch($(root, "[data-said]"), said(runs, y));
    for (const btn of jumps) btn.setAttribute("aria-pressed", String(Number(btn.dataset.year) === y));
  };
  const clock = range(root, "year", String, (y) => {
    stop();
    draw(y);
  });
  const seek = (y: number) => {
    clock.set(y);
    draw(y);
  };
  const animation = loop(root, (dt) => {
    elapsed += dt;
    if (elapsed < (reduced ? 0.7 : 0.32)) return;
    elapsed = 0;
    seek(clock.value + 1);
    if (clock.value === END) stop();
  }, false);
  function stop() {
    animation.running = false;
    play.setAttribute("aria-pressed", "false");
  }
  play.addEventListener("click", () => {
    if (animation.running) return stop();
    if (clock.value === END) seek(START);
    play.setAttribute("aria-pressed", "true");
    elapsed = 0;
    animation.running = true;
  });
  for (const btn of jumps) btn.addEventListener("click", () => {
    stop();
    seek(Number(btn.dataset.year));
  });
  const move = (event: PointerEvent) => {
    stop();
    const box = graph.getBoundingClientRect();
    const fraction = clamp((event.clientX - box.left) / box.width, 0, 1);
    seek(Math.round(START + fraction * (END - START)));
  };
  host.addEventListener("pointerdown", (e) => {
    if (e.button !== 0) return;
    host.setPointerCapture(e.pointerId);
    move(e);
  });
  host.addEventListener("pointermove", (e) => {
    if (host.hasPointerCapture(e.pointerId)) move(e);
  });
}
