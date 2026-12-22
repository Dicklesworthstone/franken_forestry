/**
 * Compare the engine with field measurements about five years apart. Each point represents one interval.
 * A plot can contribute several intervals. The entire plot was excluded from the fit.
 */
import { run } from "../engine/client";
import { BASAL, grow, type Growth, type Tree } from "../engine/jobs";
import { $, fmt, loop, mix, onWidth, reduced, seen, smooth, spent } from "./lib";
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
  const [l, b, top] = [44, h - 48, 32];
  const hi = Math.max(170, ...rows.map((r) => Math.max(r.start, r.seen, r.model) + 6));
  const x = (v: number) => l + (v / hi) * (w - l - 14);
  const y = (v: number) => b - (v / hi) * (b - top);
  const band = `M${n(x(0))} ${n(y(0))}L${n(x(hi / 1.1))} ${n(y(hi))}H${n(x(hi))}V${n(y(hi * 0.9))}Z`;
  const grid = [0, 50, 100, 150].map(
    (v) => `<path class="grid" d="M${n(x(v))} ${top}V${n(b)}M${l} ${n(y(v))}H${w - 14}"/><text class="t" x="${n(x(v))}" y="${n(b + 17)}" text-anchor="middle">${v}</text><text class="t" x="${l - 14}" y="${n(y(v) + 4)}" text-anchor="end">${v}</text>`,
  );
  // From where each plot started to where it ended up, so the growth itself can be seen.
  const dots = rows.map((r, i) => {
    const now = [x(mix(r.start, r.seen, t)), y(after(r.path, r.years * t))] as const;
    return `<g class="plot${Math.abs(miss(r)) <= 0.1 ? " good" : ""}${i === on ? " on" : ""}" data-i="${i}"><path d="M${n(x(r.start))} ${n(y(r.start))}L${n(now[0])} ${n(now[1])}"/><circle cx="${n(now[0])}" cy="${n(now[1])}" r="${w < 520 ? 4 : 5}"/></g>`;
  });
  const key = `<text class="tm" x="${l}" y="18">${w < 300 ? "Predicted" : "Grown by the engine"}</text><rect class="band" x="${w - 98}" y="8" width="12" height="10" rx="2"/><text class="t" x="${w - 14}" y="18" text-anchor="end">within 10%</text>`;
  return `<svg class="chart proofmap" viewBox="0 0 ${w} ${n(h)}" height="${n(h)}" role="img" aria-label="Predicted and measured basal area for ${sample(rows)}. At least half the predictions are within ${within(rows)}.">${key}<path class="band" d="${band}"/>${grid.join("")}<path class="perfect" d="M${n(x(0))} ${n(y(0))}L${n(x(hi))} ${n(y(hi))}"/>${dots.join("")}<text class="tm" x="${w - 14}" y="${n(h - 8)}" text-anchor="end">Measured by a field crew, ft² an acre</text></svg>`;
}
/** One dot per interval, stacked by how far off the engine was. */
export function misses(rows: Row[], on = -1) {
  const [w, h, wide] = [340, 152, 10];
  const errors = rows.map((r) => miss(r) * 100);
  // Keep zero centred and both end ticks beyond the largest miss, including underpredictions.
  const extent = Math.max(4, 2 * Math.ceil(Math.max(...errors.map(Math.abs)) / (2 * wide)));
  const lanes = errors.map((error) => Math.round(error / wide));
  const high = new Map<number, number>();
  const levels = lanes.map((k) => {
    const level = high.get(k) ?? 0;
    high.set(k, level + 1);
    return level;
  });
  const pitch = (w / 2 - 22) / extent;
  const step = Math.min(9.4, pitch, (h - 52) / Math.max(1, ...high.values()));
  const x = (k: number) => n(w / 2 + k * pitch);
  const dots = rows.map((r, i) => {
    return `<circle class="${Math.abs(miss(r)) <= 0.1 ? "good" : ""}${i === on ? " on" : ""}" cx="${x(lanes[i]!)}" cy="${n(h - 32 - levels[i]! * step)}" r="${n(Math.min(4, step * 0.46))}"/>`;
  });
  const ticks = [-extent, -extent / 2, 0, extent / 2, extent].map(
    (k) => `<text class="t" x="${x(k)}" y="${h - 10}" text-anchor="middle">${k > 0 ? "+" : ""}${fmt(k * wide)}%</text>`,
  );
  const grouping = `Grouped to the nearest ${wide} percentage points`;
  return `<svg class="chart missmap" viewBox="0 0 ${w} ${h}" role="img" aria-label="Prediction error for each interval. ${grouping}."><text class="tm" x="${w / 2}" y="14" text-anchor="middle">${grouping}</text><path class="axis" d="M4 ${h - 25}H${w - 4}"/>${dots.join("")}${ticks.join("")}</svg>`;
}
const area = (v: number) => (v > 0 && v < 0.05 ? "under 0.1" : fmt(v, 1));
export function told(rows: Row[], i: number) {
  const r = rows[i];
  if (!r) return `<b>At least half the predictions land within ${within(rows)}.</b> Each line runs from the first visit to the second. A dot on the dashed line is a perfect call.`;
  const off = miss(r) * 100;
  const size = Math.abs(off) < 0.1 ? "less than 0.1" : fmt(Math.abs(off), 1);
  const comparison = off === 0 ? "an exact match" : `${size}% ${off < 0 ? "low" : "high"}`;
  return `<b>${r.county} County, plot ${r.plot}.</b> It had ${area(r.start)} ft² an acre in ${r.from}. ${r.years.toFixed(1)} years later the crew measured ${area(r.seen)} and the engine predicted ${area(r.model)}, ${comparison}.`;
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
  host.setAttribute("aria-label", "Pairs of visits. Use the arrow keys to step through them and Escape for the overview.");
  host.setAttribute("role", "group");
  text.setAttribute("aria-live", "polite");
  text.setAttribute("aria-atomic", "true");
  host.addEventListener("keydown", (event) => {
    if (event.key === "Escape") return show(-1);
    const step = { ArrowRight: 1, ArrowDown: 1, ArrowLeft: -1, ArrowUp: -1 }[event.key];
    if (!step) return;
    event.preventDefault();
    const start = on === -1 && step < 0 ? 0 : on;
    show((start + step + plots.length) % plots.length);
  });
  $(root, "[data-again]").addEventListener("click", () => void all());
  onWidth(host, (v) => {
    w = v;
    draw();
  });
  if (reduced) await all();
  else seen(host, () => void all());
}
