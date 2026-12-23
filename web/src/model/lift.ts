/**
 * Whole trucks loaded ahead of time, so the words around the figure quote the same physics as the picture.
 *
 * A truckload takes the simulation a minute or two, so the results are kept in lift.json under a key made from the Rust
 * program and the order. When either changes, the build loads the truck again. `bun src/model/lift.ts` keeps new results.
 */
import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { initSync, Landing } from "../../wasm/machines/ff_machines.js";
import { order, start, type Dials, type Readout } from "../figures/loader";

export type Shift = Pick<Readout, "load" | "grabs" | "time">;
const rust = readFileSync(join(import.meta.dir, "../../wasm/machines/ff_machines_bg.wasm"));
const file = join(import.meta.dir, "lift.json");
const SEED = 5;
const key = (d: Dials) => Bun.hash(Buffer.concat([rust, Buffer.from(JSON.stringify([order(d), SEED]))])).toString(16);

/** Loads one truck from empty, and gives the numbers at the end. */
export function shift(d: Dials): Shift {
  if (!import.meta.main) console.warn(`Loading ${d.tons} tons of ${d.inches}-inch logs, which takes minutes. Run bun src/model/lift.ts to keep the result.`);
  const { memory } = initSync({ module: rust });
  const o = order(d);
  const job = new Landing(o.length, o.butt, o.top, o.tons, 0, o.out, SEED);
  const names = job.names().split(",");
  for (let t = 0; t < 2400; t += 0.1) {
    const at = job.step(0.1);
    const now = new Float32Array(memory.buffer, at, names.length);
    const read = (n: string) => now[names.indexOf(n)]!;
    if (read("job") !== 9) continue;
    const done = { load: read("load"), grabs: read("grabs"), time: read("time") };
    job.free();
    if (done.load < 0.9 * o.tons * 907.185) throw Error(`The truck left with ${(done.load / 907.185).toFixed(1)} of ${o.tons} tons`);
    return done;
  }
  throw Error(`The loader never filled the truck with ${d.inches}-inch logs`);
}

const told = [start, { ...start, inches: 11 }];
if (import.meta.main) writeFileSync(file, `${JSON.stringify(Object.fromEntries(told.map((d) => [key(d), shift(d)])), null, 1)}\n`);
const kept: Record<string, Shift> = JSON.parse(readFileSync(file, "utf8"));
export const [sawlogs, pulpwood] = told.map((d) => kept[key(d)] ?? shift(d)) as [Shift, Shift];
