/** Fifty years of one synthetic acre, thinned or left alone: every tree from above, and the standing wood year by year. */
import { END, project, START, type Year } from "../model/stand";
import { $, clamp, onWidth, reduced, rng } from "./lib";
import { patch } from "./patch";

export const runs = { thinned: project(true), left: project(false) };
const TOP = 5500;
const ft = (v: number) => Math.round(v).toLocaleString("en-US");
export const total = (rows: Year[]) => rows.at(-1)!.removed + rows.at(-1)!.volume;
const tall = (w: number) => (w < 560 ? 220 : 250);

export function chart(width: number, year: number) {
  const w = width;
  const h = tall(w);
  const l = 48;
  const b = h - 30;
  const x = (y: number) => l + ((y - START) / (END - START)) * (w - l - 6);
  const y = (v: number) => 14 + (1 - v / TOP) * (b - 14);
  // Each cut drops straight down to what is left after it.
  const path = (rows: Year[], opening: number) => {
    const pts: string[] = [`${x(START).toFixed(1)} ${y(opening).toFixed(1)}`];
    rows.forEach((r, i) => {
      const before = rows[i - 1];
      if (r.event === "cut" && before) pts.push(`${x(r.year).toFixed(1)} ${y(r.removed - before.removed).toFixed(1)}`);
      pts.push(`${x(r.year).toFixed(1)} ${y(r.volume).toFixed(1)}`);
    });
    return pts;
  };
  const opening = runs.left[0]!.volume;
  const thin = path(runs.thinned, opening);
  const left = path(runs.left, opening);
  const ground = `${x(END).toFixed(1)} ${b}L${x(START).toFixed(1)} ${b}`;
  const marks = (w < 560 ? [2026, 2041, 2057, 2073] : [2026, 2034, 2041, 2050, 2058, 2066, 2073]).map(
    (v) => `<text x="${x(v).toFixed(1)}" y="${h - 9}" text-anchor="${v === START ? "start" : "middle"}">${v}</text>`,
  );
  const grid = [0, 2000, 4000].map(
    (v) => `<path class="grid" d="M${l} ${y(v).toFixed(1)}H${w - 6}"/><text x="${l - 8}" y="${(y(v) + 4).toFixed(1)}" text-anchor="end">${v ? ft(v) : "0"}</text>`,
  );
  const at = (rows: Year[]) => rows[year - START]!;
  const spot = (rows: Year[], kind: string) => `<circle class="spot ${kind}" cx="${x(year).toFixed(1)}" cy="${y(at(rows).volume).toFixed(1)}" r="5"/>`;
  return `<svg class="chart rotmap" viewBox="0 0 ${w} ${h}" height="${h}" role="img" aria-label="Standing wood per acre from 2026 to 2075, thinned and not thinned"><path class="fill-left" d="M${left.join("L")}L${ground}Z"/><path class="fill-thin" d="M${thin.join("L")}L${ground}Z"/>${grid.join("")}${marks.join("")}<text class="t" x="${l + 6}" y="24">ft³ standing per acre</text><path class="line-left" d="M${left.join("L")}"/><path class="line-thin" d="M${thin.join("L")}"/><path class="cross" d="M${x(year).toFixed(1)} 14V${b}"/>${spot(runs.left, "left")}${spot(runs.thinned, "thin")}</svg>`;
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
  [2026, plant(3, 220)],
  [2042, plant(5, 500)],
  [2074, plant(8, 600)],
];
export function acre(run: keyof typeof runs, year: number) {
  const y = runs[run][year - START]!;
  const spots = crops.findLast(([from]) => year >= from)![1];
  const size = 240;
  const r = Math.max(1.3, y.dbh * 0.46);
  const n = Math.round(y.trees);
  const n1 = (v: number) => v.toFixed(1);
  const before = runs[run][Math.max(0, year - START - 1)]!;
  const bare = y.event === "cut";
  // On the year of a cut the stumps show where the trees stood.
  const shown = bare ? spots.slice(0, Math.round(before.trees)) : spots.slice(0, n);
  const gone = run === "thinned" && year >= 2026 && year < 2041 ? spots.slice(n, 220) : [];
  const dot = (t: Spot, k: number, kind: string) => `<circle class="${kind}" cx="${n1(8 + t.x * (size - 16))}" cy="${n1(8 + t.y * (size - 16))}" r="${n1(k)}"/>`;
  return `<svg class="acre ${run}" viewBox="0 0 ${size} ${size}" role="img" aria-label="${run === "thinned" ? "Thinned" : "Left alone"} in ${year}: ${bare ? "cut to stumps" : `${ft(y.trees)} trees an acre`}"><rect width="${size}" height="${size}" rx="14"/>${gone.map((t) => dot(t, 1.5, "stump")).join("")}${shown.map((t) => (bare ? dot(t, 1.7, "stump") : dot(t, r, "crown") + dot(t, Math.max(0.6, r * 0.22), "heart"))).join("")}</svg>`;
}
export function acres(year: number) {
  const one = (run: keyof typeof runs, label: string) => {
    const y = runs[run][year - START]!;
    const facts: [string, string][] = [
      [ft(y.trees), "trees an acre"],
      [y.dbh ? `${y.dbh.toFixed(1)} in` : "0", "mean trunk width"],
      [y.height ? `${y.height.toFixed(0)} ft` : "0", "mean height"],
      [ft(y.removed), "ft³ cut so far"],
    ];
    return `<div class="plot ${run}"><p class="plot-name"><b>${label}</b><span>${ft(y.volume)} ft³ standing</span></p>${acre(run, year)}<dl>${facts.map(([v, k]) => `<div><dd>${v}</dd><dt>${k}</dt></div>`).join("")}</dl></div>`;
  };
  return `${one("thinned", "Thinned in 2026")}${one("left", "Left alone")}`;
}

export default function (root: HTMLElement) {
  const host = $(root, "[data-host]");
  const plots = $(root, "[data-acres]");
  const input = $<HTMLInputElement>(root, "input");
  const play = $<HTMLButtonElement>(root, "[data-play]");
  let width = 900;
  let timer = 0;
  const draw = () => {
    const year = Number(input.value);
    input.style.setProperty("--p", `${((year - START) / (END - START)) * 100}%`);
    input.setAttribute("aria-valuetext", String(year));
    $(root, "output").textContent = String(year);
    patch(host, chart(width, year));
    patch(plots, acres(year));
  };
  const stop = () => {
    clearInterval(timer);
    timer = 0;
    play.setAttribute("aria-pressed", "false");
  };
  play.addEventListener("click", () => {
    if (timer) return stop();
    play.setAttribute("aria-pressed", "true");
    if (Number(input.value) >= END) input.value = String(START);
    timer = window.setInterval(() => {
      input.value = String(Number(input.value) + 1);
      draw();
      if (Number(input.value) >= END) stop();
    }, reduced ? 700 : 260);
  });
  input.addEventListener("input", () => {
    stop();
    draw();
  });
  const move = (event: PointerEvent) => {
    stop();
    const box = host.getBoundingClientRect();
    input.value = String(Math.round(START + clamp((event.clientX - box.left - 48) / (box.width - 54), 0, 1) * (END - START)));
    draw();
  };
  host.addEventListener("pointermove", (event) => {
    if (event.pointerType === "mouse" && event.buttons) move(event);
  });
  host.addEventListener("pointerdown", move);
  onWidth(host, (w) => {
    width = w;
    draw();
  });
}
