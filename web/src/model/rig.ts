/** The log truck driven while the site is built, so the words around the figure quote the same physics as the picture. */
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { initSync, Rig } from "../../wasm/machines/ff_machines.js";
import { DIESEL, kilos, MPH, start, type Dials, type Readout } from "../figures/truck";

const { memory } = initSync({ module: readFileSync(join(import.meta.dir, "../../wasm/machines/ff_machines_bg.wasm")) });

/** Drives at one setting until it has settled, then measures the next half minute. */
export function trial(d: Dials): Readout & { mpg: number } {
  const rig = new Rig(kilos(d.tons), d.mph * MPH, 0, 1);
  const names = rig.names().split(",");
  const step = (dt: number) => {
    const at = rig.step(dt);
    const now = new Float32Array(memory.buffer, at, names.length);
    return (n: string) => now[names.indexOf(n)]!;
  };
  rig.set(kilos(d.tons), d.mph * MPH, d.grade / 100);
  step(80);
  let read = step(1 / 60);
  let [fuel, far, power] = [0, 0, 0];
  const axles = [0, 0, 0, 0, 0];
  const ticks = 1800;
  for (let i = 0; i < ticks; i++) {
    read = step(1 / 60);
    fuel += read("flow") / 60;
    far += read("speed") / 60;
    power += read("power") / ticks;
    for (let a = 0; a < 5; a++) axles[a]! += ((read(`load${a}`) / 9.80665) * 2.204623) / ticks;
  }
  const out = {
    mph: far / 30 / MPH,
    gear: read("gear"),
    rpm: read("rpm"),
    hp: power / 745.7,
    slope: d.grade / 100,
    mpg: far / 1609.344 / (fuel / DIESEL),
    axles,
  };
  rig.free();
  return out;
}
export const flat = trial(start);
export const hill = trial({ ...start, grade: 5 });
