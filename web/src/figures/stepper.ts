/** The loader's worker: opens the Rust it is pointed at, then does what the page asks, in the order it asks. */
import init, * as api from "../../wasm/machines/ff_machines.js";
import { Job, type Order, type Report } from "./job";

export type Hire = Order | { kind: "open"; wasm: string };
export type Answer = Report | { failed: string };

const scope = self as unknown as { onmessage: (e: MessageEvent<Hire>) => void; postMessage(m: Answer, transfer?: Transferable[]): void };
let job: Job | undefined;
let queue = Promise.resolve();
scope.onmessage = ({ data }) => {
  queue = queue.then(async () => {
    try {
      if (data.kind === "open") {
        const { memory } = await init({ module_or_path: data.wasm });
        job = new Job({ ...api, memory });
        return;
      }
      const r = job!.answer(data);
      const transfer: Transferable[] = [r.now.buffer, r.logs.buffer];
      if (r.stakes) transfer.push(r.stakes.buffer);
      if (r.sizes) transfer.push(r.sizes.buffer);
      scope.postMessage(r, transfer);
    } catch (error) {
      scope.postMessage({ failed: (error as Error).message || String(error) });
    }
  });
};
