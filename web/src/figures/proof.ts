/**
 * Compare the engine with field measurements about five years apart. Each point represents one interval.
 * A plot can contribute several intervals. The entire plot was excluded from the fit.
 */
import { run } from "../engine/client";
import { BASAL, grow, type Growth, type Tree } from "../engine/jobs";
import { $, clamp, fmt, loop, mix, onWidth, reduced, seen, smooth, spent } from "./lib";
import { patch } from "./patch";

/** Its first `pines` trees were measured on both visits and are the ones compared. The others only take up light. */
export interface Plot {
  county: string;
  plot: string;
  from: number;
  years: number;
  pines: number;
  /** Square feet of trunk an acre at the second visit. */
  seen: number;
  trees: Tree[];
}
export interface Row extends Omit<Plot, "trees" | "pines"> {
  start: number;
  model: number;
  /** Square feet an acre at the first visit and each year after it. */
  path: number[];
}
const n = (v: number) => v.toFixed(1);

/** The engine grows whole years, so it goes to the one past the second visit. */
export const ask = (p: Plot) => grow(p.from, Math.ceil(p.years), p.trees);
/** Between two whole years, trunks thicken evenly. */
const after = (path: number[], years: number) => {
  const i = Math.min(Math.floor(years), path.length - 1);
  return mix(path[i]!, path[i + 1] ?? path[i]!, years - i);
};
export function row({ trees: _, pines, ...p }: Plot, g: Growth): Row {
  const path = g.years.map((_, year) => {
    let basal = 0;
    for (let i = year * g.count * 4, end = i + pines * 4; i < end; i += 4) basal += BASAL * g.each[i]! ** 2 * g.each[i + 2]!;
    return basal;
  });
  return { ...p, path, start: path[0]!, model: after(path, p.years) };
}

const miss = (r: Row) => r.model / r.seen - 1;
export function score(rows: Row[]) {
  const off = rows.map((r) => Math.abs(miss(r))).sort((a, b) => a - b);
  const mean = rows.reduce((s, r) => s + r.seen, 0) / rows.length;
  const left = rows.reduce((s, r) => s + (r.model - r.seen) ** 2, 0);
  const all = rows.reduce((s, r) => s + (r.seen - mean) ** 2, 0);
  const half = off.length / 2;
  return { median: ((off[Math.floor(half)]! + off[Math.ceil(half) - 1]!) / 2) * 100, explained: (1 - left / all) * 100 };
}
/** Round the bound up so that at least half of the comparisons really are inside it. */
export const within = (rows: Row[]) => `${(Math.ceil(score(rows).median * 10) / 10).toFixed(1)}%`;
export const plotCount = (rows: readonly Pick<Plot, "county" | "plot">[]) =>
  new Set(rows.map((r) => `${r.county}/${r.plot}`)).size;
const sample = (rows: Row[]) => `${rows.length} comparisons on ${plotCount(rows)} plots`;

/** `t` runs from the first visit, 0, to the second, 1. */
export function chart(rows: Row[], w: number, on = -1, t = 1) {
  const h = Math.min(520, Math.max(330, w * 0.72));
  const [l, b] = [44, h - 40];
  const hi = Math.max(170, ...rows.map((r) => r.model + 6));
  const x = (v: number) => l + (v / hi) * (w - l - 14);
  const y = (v: number) => b - (v / hi) * (b - 14);
  const band = `M${n(x(0))} ${n(y(0))}L${n(x(hi / 1.1))} ${n(y(hi))}H${n(x(hi))}V${n(y(hi * 0.9))}Z`;
  const grid = [0, 50, 100, 150].map(
    (v) => `<path class="grid" d="M${n(x(v))} 14V${n(b)}M${l} ${n(y(v))}H${w - 14}"/><text class="t" x="${n(x(v))}" y="${n(b + 17)}" text-anchor="middle">${v}</text><text class="t" x="${l - 8}" y="${n(y(v) + 4)}" text-anchor="end">${v}</text>`,
  );
  // From where each plot started to where it ended up, so the growth itself can be seen.
  const dots = rows.map((r, i) => {
    const now = [x(mix(r.start, r.seen, t)), y(after(r.path, r.years * t))] as const;
    return `<g class="plot${Math.abs(miss(r)) <= 0.1 ? " good" : ""}${i === on ? " on" : ""}" data-i="${i}"><path d="M${n(x(r.start))} ${n(y(r.start))}L${n(now[0])} ${n(now[1])}"/><circle cx="${n(now[0])}" cy="${n(now[1])}" r="${w < 520 ? 4 : 5}"/></g>`;
  });
  return `<svg class="chart proofmap" viewBox="0 0 ${w} ${n(h)}" height="${n(h)}" role="img" aria-label="Predicted and measured basal area for ${sample(rows)}. At least half the predictions are within ${within(rows)}."><path class="band" d="${band}"/>${grid.join("")}<path class="perfect" d="M${n(x(0))} ${n(y(0))}L${n(x(hi))} ${n(y(hi))}"/>${dots.join("")}<text class="tm" x="${w - 14}" y="${n(h - 6)}" text-anchor="end">Measured by a field crew, ft² an acre</text><text class="tm" x="${l + 8}" y="26">Grown by the engine</text><text class="t" x="${n(x(141))}" y="${n(y(162))}" text-anchor="end">within 10%</text></svg>`;
}
/** One dot per interval, stacked by how far off the engine was. */
export function misses(rows: Row[], on = -1) {
  const [w, h, wide] = [340, 152, 10];
  const lane = (r: Row) => clamp(Math.round((miss(r) * 100) / wide), -5, 5);
  const high = new Map<number, number>();
  const lanes = rows.map(lane);
  const tallest = Math.max(1, ...lanes.map((k) => lanes.filter((v) => v === k).length));
  const step = Math.min(9.4, (h - 38) / tallest);
  const x = (k: number) => w / 2 + k * 30;
  const dots = rows.map((r, i) => {
    const k = lane(r);
    const up = high.get(k) ?? 0;
    high.set(k, up + 1);
    return `<circle class="${Math.abs(miss(r)) <= 0.1 ? "good" : ""}${i === on ? " on" : ""}" cx="${x(k)}" cy="${n(h - 32 - up * step)}" r="${n(Math.min(4, step * 0.46))}"/>`;
  });
  const ticks = [-4, -2, 0, 2, 4].map((k) => `<text class="t" x="${x(k)}" y="${h - 10}" text-anchor="middle">${k ? `${k < 0 ? "−" : "+"}${Math.abs(k) * wide}%` : "exact"}</text>`);
  return `<svg class="chart missmap" viewBox="0 0 ${w} ${h}" role="img" aria-label="Prediction error for each interval"><path class="axis" d="M4 ${h - 25}H${w - 4}"/>${dots.join("")}${ticks.join("")}</svg>`;
}
export function told(rows: Row[], i: number) {
  const r = rows[i];
  if (!r) return `<b>At least half the predictions land within ${within(rows)}.</b> Each line runs from the first visit to the second. A dot on the dashed line is a perfect call.`;
  const off = miss(r) * 100;
  return `<b>${r.county} County, plot ${r.plot}.</b> It had ${fmt(r.start)} ft² an acre in ${r.from}. ${r.years.toFixed(1)} years later the crew measured ${fmt(r.seen)} and the engine had ${fmt(r.model)}, ${Math.abs(off).toFixed(0)}% ${off < 0 ? "low" : "high"}.`;
}

export default async function (root: HTMLElement) {
  const host = $(root, "[data-host]");
  const text = $(root, "[data-said]");
  const stack = $(root, "[data-misses]");
  const took = $(root, "[data-took]");
  const plots = (await (await fetch("/data/held-plots.json")).json()) as Plot[];
  let rows: Row[] = [];
  let w = 0;
  let on = -1;
  /** Seconds since the plots set off from their first visit. */
  let clock = 9;
  const draw = () => rows.length && w && patch(host, chart(rows, w, on, smooth(clock / 1.8)));
  const anim = loop(root, (dt) => {
    clock += dt;
    draw();
    if (clock > 1.8) anim.running = false;
  }, false);

  const all = async () => {
    const done = await Promise.all(plots.map((p) => run(ask(p))));
    rows = done.map(({ value }, i) => row(plots[i]!, value));
    const ms = done.reduce((s, d) => s + d.took, 0);
    const years = plots.reduce((s, p) => s + p.trees.length * Math.ceil(p.years), 0);
    took.textContent = `${sample(rows)}, ${fmt(years)} tree-years, grown in ${spent(ms)}`;
    root.dataset.grown = within(rows);
    patch(stack, misses(rows, on));
    patch(text, told(rows, on));
    if (reduced) return void draw();
    clock = 0;
    anim.running = true;
  };
  const show = (i: number) => {
    if (i === on || !rows.length) return;
    on = i;
    draw();
    patch(stack, misses(rows, on));
    patch(text, told(rows, on));
  };
  const near = (event: PointerEvent) => {
    let best = -1;
    let least = 900;
    for (const c of host.querySelectorAll("circle")) {
      const b = c.getBoundingClientRect();
      const d = (b.x + b.width / 2 - event.clientX) ** 2 + (b.y + b.height / 2 - event.clientY) ** 2;
      if (d < least) [least, best] = [d, Number((c.parentNode as SVGElement).dataset.i)];
    }
    if (best >= 0) show(best);
  };
  host.addEventListener("pointermove", near);
  host.addEventListener("pointerdown", near);
  host.tabIndex = 0;
  host.setAttribute("aria-label", "Pairs of visits. Use the arrow keys to step through them.");
  host.setAttribute("role", "group");
  host.addEventListener("keydown", (event) => {
    const step = { ArrowRight: 1, ArrowDown: 1, ArrowLeft: -1, ArrowUp: -1 }[event.key];
    if (!step) return;
    event.preventDefault();
    show((on + step + plots.length) % plots.length);
  });
  $(root, "[data-again]").addEventListener("click", () => void all());
  onWidth(host, (v) => {
    w = v;
    draw();
  });
  if (reduced) await all();
  else seen(host, () => void all());
}
