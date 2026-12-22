/** The Rust that moves things in the 3D scenes. Fetched once, when a scene first asks. */
import init, * as api from "../../wasm/machines/ff_machines.js";

export type Machines = typeof api & { memory: WebAssembly.Memory };
let ready: Promise<Machines> | undefined;
export const machines = () =>
  (ready ??= init({ module_or_path: document.querySelector<HTMLMetaElement>('meta[name="ff-machines"]')!.content }).then(({ memory }) => ({ ...api, memory })));
