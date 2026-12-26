/** A synthetic acre from forest_stand --rotations. Replay saved Rust balances under two prescriptions. */
import saved from "../model/rotation.json";
import { $, $$, clamp, loop, range, reduced, rng, room, stored } from "./lib";
import { patch } from "./patch";

export const START = 2026;
export const END = 2075;
export const OPEN = 2036;
export const runs = { thinned: saved.thinned.years, left: saved.left.years };
type Year = (typeof runs.left)[number];

const TOP = 5500;
const ft = (v: number) => Math.round(v).toLocaleString("en-US");
// The two age-one stocks differ by less than one cubic foot.
const standing = (v: number) => v > 0 && v < 10 ? v.toFixed(2) : ft(v);
export const total = (rows: Year[]) => rows.at(-1)!.removed + rows.at(-1)!.volume;

// Only the paths scale. The text and markers keep their size even when scripts are off.
const at = (year: number) => `${((year - START) / (END - START)) * 100}%`;
const level = (volume: number) => `${(1 - volume / TOP) * 100}%`;
const chartTitle = (year: number) =>
  `Standing wood per acre. Both stands are harvested in 2041 and 2073. The marker is at ${year}.`;

export function chart(year: number) {
  // Each cut drops straight down from the volume just before harvest.
  const opening = runs.left[0]!.volume;
  const path = (rows: Year[]) => {
    const points = [`0 ${(TOP - opening).toFixed(2)}`];
    rows.forEach((r, i) => {
      const before = rows[i - 1];
      if (before && r.removed > before.removed) points.push(`${i} ${(TOP - (r.volume + r.removed - before.removed)).toFixed(2)}`);
      points.push(`${i} ${(TOP - r.volume).toFixed(2)}`);
    });
    return `M${points.join("L")}`;
  };
  const thin = path(runs.thinned);
  const left = path(runs.left);
  const ground = `L${END - START} ${TOP}L0 ${TOP}Z`;
  const marks = [START, 2034, 2041, 2050, 2057, 2066, END].map(
    (v) => `<text${[2034, 2050, 2066].includes(v) ? ' class="extra-year"' : ""} x="${at(v)}" y="100%" dy="21" text-anchor="${v === START ? "start" : v === END ? "end" : "middle"}">${v}</text>`,
  );
  const grid = [0, 2000, 4000].map(
    (v) => `<line class="grid" x2="100%" y1="${level(v)}" y2="${level(v)}"/><text x="-8" y="${level(v)}" dy="4" text-anchor="end">${ft(v)}</text>`,
  );
  const spot = (rows: Year[], kind: string) =>
    `<circle class="spot ${kind}" cx="${at(year)}" cy="${level(rows[year - START]!.volume)}" r="5"/>`;
  return `<svg class="chart rotmap" role="img" aria-label="${chartTitle(year)}">
<text class="label" x="-40" y="-17">Standing wood (ft³/acre)</text>${grid.join("")}${marks.join("")}
<svg viewBox="0 0 ${END - START} ${TOP}" width="100%" height="100%" preserveAspectRatio="none" overflow="visible">
<path class="fill-left" d="${left}${ground}"/><path class="fill-thin" d="${thin}${ground}"/>
<path class="line-left" vector-effect="non-scaling-stroke" d="${left}"/><path class="line-thin" vector-effect="non-scaling-stroke" d="${thin}"/>
</svg>
<line class="cross" x1="${at(year)}" x2="${at(year)}" y1="-7" y2="100%"/>${spot(runs.left, "left")}${spot(runs.thinned, "thin")}</svg>`;
}

/* ---------- The acre from above ---------- */
interface Spot {
  x: number;
  y: number;
  /** Where the tree comes in the order of deaths, and the 2026 thinning takes the ones that come last. */
  luck: number;
}
/** Trees stand in planted rows, a little out of line. A square acre is 208.7 feet on a side. */
function plant(seed: number, n: number): Spot[] {
  const u = rng(seed);
  const cols = Math.round(Math.sqrt(n * 0.72));
  const lines = Math.ceil(n / cols);
  const all = Array.from({ length: cols * lines }, (_, i) => ({
    x: ((i % cols) + 0.5 + (u() - 0.5) * 0.24) / cols,
    y: (Math.floor(i / cols) + 0.5 + (u() - 0.5) * 0.5) / lines,
    luck: u(),
  }));
  return all.sort((a, b) => a.luck - b.luck).slice(0, n);
}
const crops: [from: number, spots: Spot[]][] = [
  [START, plant(3, runs.left[0]!.trees)],
  [2042, plant(5, runs.left[2042 - START]!.planted)],
  [2074, plant(8, runs.left[2074 - START]!.planted)],
];

/** One path per layer keeps dragging cheap even just after planting 600 seedlings per acre. */
function dots(group: Spot[], kind: string, r: number) {
  const d = group.map((t) => `M${(8 + t.x * 224).toFixed(1)} ${(8 + t.y * 224).toFixed(1)}h0.01`).join("");
  return d ? `<path class="${kind}" stroke-width="${(2 * r).toFixed(1)}" d="${d}"/>` : "";
}

export function acre(run: keyof typeof runs, year: number) {
  const y = runs[run][year - START]!;
  const spots = crops.findLast(([from]) => year >= from)![1];
  const r = Math.max(1.3, y.dbh * 0.46);
  const bare = !y.trees && !y.planted;
  const n = Math.round(bare ? saved[run].felled.find((cut) => cut.year === year)!.trees : y.trees + y.planted);
  const shown = spots.slice(0, n);
  const gone = run === "thinned" && year < 2041 ? spots.slice(Math.round(runs.thinned[0]!.trees)) : [];
  const marks = bare ? dots(shown, "stump", 1.7)
    : dots(gone, "stump", 1.5) + dots(shown, "crown", r) + dots(shown, "heart", Math.max(0.6, r * 0.22));
  const what = bare ? `${n} trees harvested` : y.planted ? `${n} newly planted seedlings` : `${n} trees per acre`;
  return `<svg class="acre" viewBox="0 0 240 240" role="img" aria-label="${run === "thinned" ? "Thinned" : "Unthinned"} in ${year}, ${what}"><rect width="240" height="240" rx="14"/>${marks}</svg>`;
}

export function acres(year: number) {
  const one = (run: keyof typeof runs, label: string) => {
    const y = runs[run][year - START]!;
    const facts: [string, string][] = [
      y.planted ? [ft(y.planted), "seedlings planted"] : [ft(y.trees), "trees an acre"],
      [y.dbh ? `${y.dbh.toFixed(1)} in` : "—", "trunk diameter"],
      [y.height ? `${y.height.toFixed(1)} ft` : "—", "tree height"],
      [ft(y.removed), "ft³ cut so far"],
    ];
    return `<div class="plot ${run}"><p class="plot-name"><b>${label}</b><span>${standing(y.volume)} ft³ standing</span></p>${acre(run, year)}<dl>${facts.map(([v, k]) => `<div><dt>${k}</dt><dd>${v}</dd></div>`).join("")}</dl></div>`;
  };
  return one("thinned", "Thinned in 2026") + one("left", "No thinning");
}

export const caption = (year: number) => `${year} · ${describe(year)}`;
/** The caption, in one span so that its card can hold it in the middle of the room it keeps. */
export const said = (year: number) => `<span>${caption(year)}</span>`;
/** The caption of every year. */
export const answers = () => Array.from({ length: END - START + 1 }, (_, i) => said(START + i));
function describe(year: number) {
  const i = year - START;
  const a = runs.thinned[i]!;
  const b = runs.left[i]!;
  if (year === START) return `The thinning takes ${ft(a.removed)} ft³ from the first acre. Both started with ${ft(b.volume)} ft³.`;
  if (a.planted) return `Each acre gets ${ft(a.planted)} seedlings. The trees enter the inventory after their first year.`;
  const prior = runs.thinned[i - 1]!;
  if (prior.planted) return `${ft(a.trees)} of the ${ft(prior.planted)} seedlings on each acre made it to age one.`;
  if (!a.trees) return `Final harvest. The crew takes ${ft(a.removed - prior.removed)} ft³ from the first acre and ${ft(b.removed - runs.left[i - 1]!.removed)} ft³ from the second.`;
  if (a.volume === b.volume) return "Both acres now carry the same stand. The difference in total wood comes from the first rotation.";
  return `The unthinned acre has ${ft(b.volume - a.volume)} ft³ more wood standing. The early sale is counted separately.`;
}

export default function (root: HTMLElement) {
  const host = $(root, "[data-host]");
  const plots = $(root, "[data-acres]");
  const play = $<HTMLButtonElement>(root, "[data-play]");
  const jumps = $$(root, "[data-year]");
  const graph = $<SVGSVGElement>(host, ".rotmap");
  const marker = $<SVGLineElement>(graph, ".cross");
  const left = $<SVGCircleElement>(graph, ".spot.left");
  const thin = $<SVGCircleElement>(graph, ".spot.thin");
  // The caption keeps the room of the tallest it gives, so that the years going by do not move the page under it.
  room($(root, "[data-said]"), stored($(root, "[data-said]")));
  let elapsed = 0;
  const draw = (year: number) => {
    graph.setAttribute("aria-label", chartTitle(year));
    marker.setAttribute("x1", at(year));
    marker.setAttribute("x2", at(year));
    left.setAttribute("cx", at(year));
    thin.setAttribute("cx", at(year));
    left.setAttribute("cy", level(runs.left[year - START]!.volume));
    thin.setAttribute("cy", level(runs.thinned[year - START]!.volume));
    patch(plots, acres(year));
    patch($(root, "[data-said]"), said(year));
    for (const btn of jumps) btn.setAttribute("aria-pressed", String(Number(btn.dataset.year) === year));
  };
  const clock = range(root, "year", String, (year) => {
    stop();
    draw(year);
  });
  const seek = (year: number) => {
    clock.set(year);
    draw(year);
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
