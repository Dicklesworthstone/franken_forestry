/**
 * The log loader, from its cylinders to its grapple. This file holds the controls and the numbers and runs without a DOM,
 * so the build can draw `shell()`. The machine and the landing are in lift.ts, which loads only in the browser.
 */
import { range as slider, seg as tabs, toggle as button } from "../parts";
import type { Look, Yard } from "./lift";
import { $, fmt, range, seg, toggle } from "./lib";
import { patch } from "./patch";

export interface Dials {
  /** Inches across the thick end, short tons to load, and feet from the loader's middle to the truck's. */
  inches: number;
  tons: number;
  feet: number;
}
export interface Readout {
  /** Kilograms on the truck and in the grapple, grabs so far, and seconds since the first. */
  load: number;
  held: number;
  grabs: number;
  time: number;
  /** Pascals under the hoist, stick and grapple pistons, cubic metres a second, and watts. */
  hoist: number;
  crowd: number;
  grab: number;
  flow: number;
  power: number;
}
export const start: Dials = { inches: 16, tons: 25, feet: 24 };
/** Forty-foot logs that taper to six tenths of their thick end. */
export const order = (d: Dials) => ({ length: 12.2, butt: d.inches * 0.0127, top: d.inches * 0.0127 * 0.6, tons: d.tons, out: d.feet * 0.3048 });

const LOOKS: [Look, string][] = [["job", "Landing"], ["rams", "Cylinders"], ["swing", "Swing gears"], ["grapple", "Grapple"]];
const near = (v: number, to: number) => fmt(Math.round(v / to) * to);
export const clock = (s: number) => `${Math.floor(s / 60)}:${String(Math.floor(s % 60)).padStart(2, "0")}`;
const psi = (v: number) => `${near(Math.max(0, v) / 6894.76, 10)} psi`;

/** The numbers beside the picture. */
export function dials(r: Readout) {
  const row = (name: string, value: string, on = false) => `<dt>${name}</dt><dd${on ? ' class="hot"' : ""}>${value}</dd>`;
  return `<dl>${row("On the truck", `${(r.load / 907.185).toFixed(1)} tons`)}${row("In the grapple", r.held ? `${near(r.held * 2.204623, 10)} lb` : "Empty", r.held > 0)}${row("Grabs", String(r.grabs))}${row("Time", clock(r.time))}</dl>
<dl class="weights">${row("Hoist oil", psi(r.hoist))}${row("Stick oil", psi(r.crowd))}${row("Grapple oil", psi(r.grab))}${row("Pump", `${near(r.flow * 15850.3, 1)} gal/min`)}${row("Engine", `${near(r.power / 745.7, 1)} hp`)}</dl>`;
}

export const shell = (first: Readout) =>
  `<div class="rig"><div class="rig-top">${tabs("look", "Which part to look at", LOOKS, "job")}<div class="toggles">${button("open", "See inside")}${button("fast", "4× speed")}</div></div>
<div class="scene-view rig-view"><img class="rig-still" src="/media/loader.webp" alt="" width="1600" height="900" loading="lazy" decoding="async"><canvas tabindex="0" role="img" aria-label="A log loader on a landing in planted pine, lifting logs off a pile and stacking them on a trailer. Drag or use the arrow keys to look around."></canvas><p class="rig-rate" data-rate hidden></p></div>
<div class="hud-card hud-tr rig-reads" data-reads>${dials(first)}</div>
<div class="scene-bar">${slider("inches", "Logs, across the thick end", 11, 20, 1, start.inches, `${start.inches} in`)}${slider("tons", "Load for the truck", 10, 28, 1, start.tons, `${start.tons} tons`)}${slider("feet", "Truck stands this far out", 22, 28, 1, start.feet, `${start.feet} ft`)}<button type="button" class="btn" data-again>Load the next truck</button></div></div>`;

export default async function (root: HTMLElement) {
  const canvas = $<HTMLCanvasElement>(root, "canvas");
  const reads = $(root, "[data-reads]");
  const pace = $(root, "[data-rate]");
  const want = { ...start };

  let shown = "";
  const { lift } = await import("./lift");
  const scene: Yard | undefined = await lift(root, canvas, order(want), (read, rate) => {
    const r = Object.fromEntries((["load", "held", "grabs", "time", "hoist", "crowd", "grab", "flow", "power"] as const).map((n) => [n, read(n)]));
    patch(reads, dials(r as unknown as Readout));
    const slow = Math.round(1 / rate);
    const say = slow > 1 ? `Shown at 1/${slow} speed` : rate > 1.5 ? `Shown at ${Math.round(rate)}× speed` : "";
    if (say !== shown) {
      shown = say;
      pace.textContent = say;
      pace.hidden = !say;
    }
  });
  if (!scene) {
    // No 3D here, so the picture and the numbers stand still and there is nothing to steer.
    for (const el of root.querySelectorAll<HTMLElement>(".rig-top, .scene-bar")) el.hidden = true;
    return;
  }
  // A new job starts once a slider has come to rest.
  let soon = 0;
  const ask = () => {
    clearTimeout(soon);
    soon = window.setTimeout(() => scene.ask(order(want)), 250);
  };
  range(root, "inches", (v) => `${v} in`, (v) => ((want.inches = v), ask()));
  range(root, "tons", (v) => `${v} tons`, (v) => ((want.tons = v), ask()));
  range(root, "feet", (v) => `${v} ft`, (v) => ((want.feet = v), ask()));
  toggle(root, "open", (on) => scene.open(on));
  toggle(root, "fast", (on) => scene.fast(on));
  seg(root, "look", (v) => scene.look(v as Look));
  $(root, "[data-again]").addEventListener("click", () => scene.ask(order(want)));
}
