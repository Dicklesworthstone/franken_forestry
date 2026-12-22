/** The engine's worker: opens the module it is given, then answers one call at a time. */
import type { Answer, Ask } from "./client";
import { Engine } from "./core";

const scope = self as unknown as { onmessage: (e: MessageEvent<Ask>) => void; postMessage(m: Answer, transfer?: Transferable[]): void };
let engine: Promise<Engine> | undefined;
scope.onmessage = async ({ data }) => {
  if (data.type === "open") {
    engine = Engine.open(data.module);
    await engine;
    scope.postMessage({ type: "open" });
    return;
  }
  try {
    const kernel = await engine!;
    const from = performance.now();
    const out = kernel.call(data);
    scope.postMessage({ type: "out", id: data.id, out, ms: performance.now() - from }, [out.f64.buffer, out.i32.buffer, out.u8.buffer] as Transferable[]);
  } catch (error) {
    scope.postMessage({ type: "refused", id: data.id, message: (error as Error).message });
  }
};
