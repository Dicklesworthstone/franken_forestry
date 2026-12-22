/**
 * The page's side of the engine. Each lane is a worker with its own copy of the engine, so the long plan race never
 * holds up the hero. Where a worker cannot start, the lane runs in the page instead.
 */
import { Engine, Refused, type Out } from "./core";
import type { Job, Tally } from "./jobs";

interface Request {
  fn: string;
  input?: Float64Array;
  arg?: number;
}
interface Done {
  out: Out;
  ms: number;
}
export type Ask = { type: "open"; module: WebAssembly.Module } | ({ type: "call"; id: number } & Request);
export type Answer = { type: "open" } | ({ type: "out"; id: number } & Done) | { type: "refused"; id: number; message: string };
type Runner = (call: Request) => Promise<Done>;

const meta = () => document.querySelector<HTMLMetaElement>('meta[name="ff-engine"]')!;
let module: Promise<WebAssembly.Module> | undefined;
/** Compiled once and shared by every lane. */
const compiled = () =>
  (module ??= (async () => {
    const response = await fetch(meta().content);
    if (!response.ok) throw new Error(`The forest engine returned HTTP ${response.status}`);
    // Keep the response available for static hosts that serve generic binary
    // files. Starting a new fetch here also retries a cancelled navigation.
    try {
      return await WebAssembly.compileStreaming(response.clone());
    } catch {
      return WebAssembly.compile(await response.arrayBuffer());
    }
  })());

function inWorker(name: string, code: WebAssembly.Module): Promise<Runner> {
  return new Promise((ready, fail) => {
    const worker = new Worker(meta().dataset.worker!, { type: "module", name });
    const waiting = new Map<number, { ok: (v: Done) => void; no: (e: Error) => void }>();
    const stop = (error: Error) => {
      clearTimeout(late);
      worker.terminate();
      for (const w of waiting.values()) w.no(error);
      fail(error);
    };
    const late = setTimeout(() => stop(new Error("The engine's worker did not start")), 15_000);
    let next = 0;
    worker.onerror = (e) => stop(new Error(e.message));
    worker.onmessage = ({ data }: MessageEvent<Answer>) => {
      if (data.type === "open") {
        clearTimeout(late);
        ready(
          (call) =>
            new Promise((ok, no) => {
              const id = next++;
              waiting.set(id, { ok, no });
              worker.postMessage({ type: "call", id, ...call } satisfies Ask);
            }),
        );
        return;
      }
      const job = waiting.get(data.id);
      waiting.delete(data.id);
      if (data.type === "out") job?.ok(data);
      else job?.no(new Refused(data.message));
    };
    worker.postMessage({ type: "open", module: code } satisfies Ask);
  });
}
async function inPage(code: WebAssembly.Module): Promise<Runner> {
  const engine = await Engine.open(code);
  return async (call) => {
    const from = performance.now();
    const out = engine.call(call);
    return { out, ms: performance.now() - from };
  };
}

/* ---------- What the engine has done since the page opened ---------- */
export const work: Tally & { ms: number } = { treeYears: 0, plans: 0, logs: 0, routes: 0, loads: 0, refusals: 0, ms: 0 };
const watchers = new Set<() => void>();
export function onWork(draw: () => void) {
  watchers.add(draw);
  draw();
}

const lanes = new Map<string, Promise<Runner>>();
/** Runs one job. `took` is the engine's own time in milliseconds, without the trip to the worker. */
export async function run<T>(job: Job<T>, lane = "main"): Promise<{ value: T; took: number }> {
  let runner = lanes.get(lane);
  if (!runner) {
    runner = compiled().then((code) => inWorker(`forest-${lane}`, code).catch(() => inPage(code)));
    lanes.set(lane, runner);
  }
  const { out, ms } = await (await runner)({
    fn: job.fn,
    ...(job.input && { input: Float64Array.from(job.input) }),
    ...(job.arg !== undefined && { arg: job.arg }),
  });
  for (const [k, v] of Object.entries(job.counts?.(out) ?? {})) work[k as keyof Tally] += v;
  work.ms += ms;
  for (const draw of watchers) draw();
  return { value: job.read(out), took: ms };
}

/**
 * Keeps only the newest request of a control that changes faster than the engine answers: while one runs, later ones
 * replace each other.
 */
export function latest<A, T>(ask: (arg: A) => Promise<T>, show: (value: T, arg: A) => void) {
  let busy = false;
  let next: { arg: A } | undefined;
  const turn = async () => {
    busy = true;
    while (next) {
      const { arg } = next;
      next = undefined;
      try {
        show(await ask(arg), arg);
      } catch (error) {
        if (!(error instanceof Refused)) console.error(error);
        else console.warn(`The engine refused: ${error.message}`);
      }
    }
    busy = false;
  };
  return (arg: A) => {
    next = { arg };
    if (!busy) void turn();
  };
}
