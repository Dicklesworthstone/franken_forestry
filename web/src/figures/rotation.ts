/** Fifty years of one synthetic acre, thinned or left alone: standing wood, year by year. */
import { END, project, START, type Year } from "../model/stand";
import { $, clamp, onWidth } from "./lib";
import { patch } from "./patch";

const runs = { thinned: project(true), left: project(false) };
const TOP = 5500;
const ft = (v: number) => Math.round(v).toLocaleString("en-US");
export const total = (rows: Year[]) => rows.at(-1)!.removed + rows.at(-1)!.volume;

export function chart(width: number, year: number) {
  const w = width;
  const h = w < 560 ? 270 : 340;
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
  const grid = [0, 1000, 2000, 3000, 4000, 5000].map(
    (v) => `<path class="grid" d="M${l} ${y(v).toFixed(1)}H${w - 6}"/><text x="${l - 8}" y="${(y(v) + 4).toFixed(1)}" text-anchor="end">${v ? ft(v) : "0"}</text>`,
  );
  const at = (rows: Year[]) => rows[year - START]!;
  const spot = (rows: Year[], kind: string) => `<circle class="spot ${kind}" cx="${x(year).toFixed(1)}" cy="${y(at(rows).volume).toFixed(1)}" r="5"/>`;
  return `<svg class="chart rotmap" viewBox="0 0 ${w} ${h}" height="${h}" role="img" aria-label="Standing wood per acre from 2026 to 2075, thinned and not thinned"><path class="fill-left" d="M${left.join("L")}L${ground}Z"/><path class="fill-thin" d="M${thin.join("L")}L${ground}Z"/>${grid.join("")}${marks.join("")}<path class="line-left" d="M${left.join("L")}"/><path class="line-thin" d="M${thin.join("L")}"/><path class="cross" d="M${x(year).toFixed(1)} 14V${b}"/>${spot(runs.left, "left")}${spot(runs.thinned, "thin")}</svg>`;
}

export function reads(year: number) {
  const a = runs.thinned[year - START]!;
  const b = runs.left[year - START]!;
  const event = { thin: "Thinning", cut: "Final cut", plant: "Replanting", "": "" }[a.event];
  const cell = (label: string, r: Year, kind: string) =>
    `<div class="read ${kind}"><small>${label}</small><b>${ft(r.volume)} ft³ standing</b><span>${ft(r.removed)} ft³ cut so far</span><span>${r.trees ? `${ft(r.trees)} trees an acre${r.age ? `, ${r.age} years old` : ""}` : "Bare ground"}</span></div>`;
  return `<div class="read when"><small>Year</small><b>${year}</b><span>${event || (a.age === null ? "Waiting to replant" : "Growing")}</span></div>${cell("Thinned in 2026", a, "thin")}${cell("Left alone", b, "left")}`;
}

export default function (root: HTMLElement) {
  const host = $(root, "[data-host]");
  const out = $(root, "[data-reads]");
  const input = $<HTMLInputElement>(root, "input");
  let width = 900;
  const draw = () => {
    const year = Number(input.value);
    input.style.setProperty("--p", `${((year - START) / (END - START)) * 100}%`);
    input.setAttribute("aria-valuetext", String(year));
    $(root, "output").textContent = String(year);
    patch(host, chart(width, year));
    patch(out, reads(year));
  };
  input.addEventListener("input", draw);
  const move = (event: PointerEvent) => {
    const box = host.getBoundingClientRect();
    input.value = String(Math.round(START + clamp((event.clientX - box.left - 48) / (box.width - 54), 0, 1) * (END - START)));
    draw();
  };
  host.addEventListener("pointermove", (event) => {
    if (event.pointerType === "mouse") move(event);
  });
  host.addEventListener("pointerdown", move);
  onWidth(host, (w) => {
    width = w;
    draw();
  });
}
