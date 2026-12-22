/** The Rust that moves things in the 3D scenes. Fetched once, when a scene first asks. */
import type { Cutter, Point } from "../machines/parts";
import init, * as api from "../../wasm/machines/ff_machines.js";

export type Machines = typeof api & { memory: WebAssembly.Memory };
let ready: Promise<Machines> | undefined;
export const machines = async () =>
  await (ready ??= init({ module_or_path: document.querySelector<HTMLMetaElement>('meta[name="ff-machines"]')!.content }).then(({ memory }) => ({ ...api, memory })));
/** Gear teeth from the shapes Rust checks. Coarse teeth have fewer points along each flank. */
export const cutter = (m: Machines, coarse: boolean): Cutter => (teeth, module, shift, o = {}) => {
  const steps = coarse ? Math.min(3, o.steps ?? 3) : (o.steps ?? 6);
  const f = m.tooth(teeth, module, o.pressure ?? 20, shift, o.internal ? 0 : 5e-5, o.internal ?? false, steps);
  return Array.from({ length: f.length / 2 }, (_, i) => [f[i * 2]!, f[i * 2 + 1]!] as Point);
};
