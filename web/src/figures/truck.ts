/**
 * The log truck, from its pistons to its tires. This file holds the controls and the numbers and runs without a DOM, so
 * the build can draw `shell()`. The machine and its road are in drive.ts, which loads only in the browser.
 */
import { range as slider, seg as tabs, toggle as button } from "../parts";
import type { Drive, Look } from "./drive";
import { $, fmt, range, seg, toggle } from "./lib";
import { patch } from "./patch";

export const MPH = 0.44704;
/** Kilograms in a US gallon of diesel. */
export const DIESEL = 3.21;
export const kilos = (tons: number) => tons * 907.185;

export interface Dials {
  /** Short tons of logs, feet of climb in a hundred, and the speed the driver holds. */
  tons: number;
  grade: number;
  mph: number;
}
export interface Readout {
  mph: number;
  gear: number;
  rpm: number;
  hp: number;
  /** Rise over run under the truck. */
  slope: number;
  mpg: number;
  /** Pounds on the steer axle, the two drive axles and the trailer's two. */
  axles: number[];
}
export const start: Dials = { tons: 25, grade: 0, mph: 55 };

const LOOKS: [Look, string][] = [["truck", "Truck"], ["engine", "Engine"], ["gearbox", "Gearbox"], ["axles", "Axles"], ["load", "Load"]];
const near = (v: number, to: number) => fmt(Math.round(v / to) * to);
export const climb = (g: number) => (g ? `${Math.abs(g)}% ${g > 0 ? "up" : "down"}` : "Level");
const lie = (s: number) => Math.abs(s) < 5e-4 ? "Level" : `${(Math.abs(s) * 100).toFixed(1)}% ${s < 0 ? "down" : "up"}`;
const mileage = (r: Readout) => (r.hp < 1 ? "No fuel" : r.mph < 3 ? "–" : `${r.mpg.toFixed(1)} mpg`);
const work = (r: Readout) => (r.hp < -8 ? `${near(-r.hp, 5)} hp braking` : `${near(Math.max(0, r.hp), 5)} hp`);

/** The numbers beside the picture. */
export function dials(r: Readout) {
  const [steer, drives, trailer] = [r.axles[0]!, r.axles[1]! + r.axles[2]!, r.axles[3]! + r.axles[4]!];
  const row = (name: string, value: string, on = false) => `<dt>${name}</dt><dd${on ? ' class="hot"' : ""}>${value}</dd>`;
  return `<dl>${row("Road", lie(r.slope))}${row("Speed", `${r.mph.toFixed(0)} mph`)}${row("Gear", r.gear ? `${r.gear} of 10` : "Changing", !r.gear)}${row("Engine", `${near(r.rpm, 10)} rpm`)}${row("Work", work(r))}${row("Diesel", mileage(r))}</dl>
<dl class="weights">${row("Steer axle", `${near(steer, 100)} lb`)}${row("Drive axles", `${near(drives, 100)} lb`)}${row("Trailer axles", `${near(trailer, 100)} lb`)}${row("Gross", `${near(steer + drives + trailer, 100)} lb`)}</dl>`;
}

export const shell = (first: Readout) =>
  `<div class="rig"><div class="rig-top">${tabs("look", "Which part to look at", LOOKS, "truck")}${button("open", "See through the bodywork")}</div>
<div class="scene-view rig-view"><img class="rig-still" src="/media/truck.webp" alt="" width="1600" height="900" loading="lazy" decoding="async"><canvas tabindex="0" role="img" aria-label="A log truck on a county road through planted pine. Its engine, gearbox, axles, springs and tires all move. Drag or use the arrow keys to look around."></canvas><p class="rig-rate" data-rate hidden></p></div>
<div class="hud-card hud-tr rig-reads" data-reads>${dials(first)}</div>
<div class="scene-bar">${slider("tons", "Logs on the trailer", 0, 28, 1, start.tons, `${start.tons} tons`)}${slider("grade", "Hill", -6, 8, 1, start.grade, climb(start.grade))}${slider("mph", "Speed the driver holds", 25, 65, 5, start.mph, `${start.mph} mph`)}<button type="button" class="btn" data-again>Pull away from a stop</button></div></div>`;

export default async function (root: HTMLElement) {
  const canvas = $<HTMLCanvasElement>(root, "canvas");
  const reads = $(root, "[data-reads]");
  const pace = $(root, "[data-rate]");
  const want = { ...start };
  const asked = () => ({ logs: kilos(want.tons), grade: want.grade / 100, speed: want.mph * MPH });

  let shown = "";
  const { drive } = await import("./drive");
  const scene: Drive | undefined = await drive(root, canvas, asked(), (read, rate) => {
    patch(
      reads,
      dials({
        mph: read("speed") / MPH,
        gear: read("gear"),
        rpm: read("rpm"),
        hp: read("power") / 745.7,
        slope: read("grade"),
        mpg: read("along") / 1609.344 / Math.max(read("flow") / DIESEL, 1e-9),
        axles: [0, 1, 2, 3, 4].map((i) => (read(`load${i}`) / 9.80665) * 2.204623),
      }),
    );
    const slow = Math.round(1 / rate);
    const say = slow > 1 ? `Shown at 1/${slow} speed` : "";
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
  const ask = () => scene.ask(asked());
  range(root, "tons", (v) => (v ? `${v} ton${v === 1 ? "" : "s"}` : "Empty"), (v) => ((want.tons = v), ask()));
  range(root, "grade", climb, (v) => ((want.grade = v), ask()));
  range(root, "mph", (v) => `${v} mph`, (v) => ((want.mph = v), ask()));
  const open = toggle(root, "open", (on) => scene.open(on));
  const clear = $<HTMLButtonElement>(root, '[data-toggle="open"]');
  seg(root, "look", (v) => {
    scene.look(v as Look);
    // The three close views are always seen through.
    clear.disabled = v !== "truck" && v !== "load";
    if (clear.disabled && open.on) clear.setAttribute("aria-pressed", "true");
  });
  $(root, "[data-again]").addEventListener("click", () => scene.again());
}
