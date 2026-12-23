/**
 * The loader's job, wherever it is stepped. The page hands it to a worker of its own, so that the pile settles and the
 * physics runs on another core while the page draws; if no worker starts, the same job runs on the page in short turns.
 * Either way it is asked and answers in the same few words, and the steps are the same.
 */
import type { Landing } from "../../wasm/machines/ff_machines.js";
import type { Asked } from "./lift";

/** Rust's own step, in seconds. */
export const DT = 1 / 2000;

export type Order =
  /** New logs and a new truck. `settle` lets the logs come to rest first, as they have before anyone looks. */
  | { kind: "begin"; want: Asked; seed: number; settle: boolean }
  /** On by this many of Rust's steps. */
  | { kind: "step"; steps: number }
  /** On until the truck is full, for a picture of the job done. */
  | { kind: "finish" };

export interface Report {
  /** The names of the numbers in `now`, with commas between them, when a job begins. */
  names?: string;
  /** Where the four stakes stand, x and z of each, then their height and half their thickness, when a job begins. */
  stakes?: Float32Array;
  /** Four numbers a log, when a job begins: how far its ends are from the middle of its weight, and both radii. */
  sizes?: Float32Array;
  /** The numbers Rust gives after its last step. */
  now: Float32Array;
  /** Eight numbers a log: where it is, how it is turned, and whose it is. */
  logs: Float32Array;
  /** Milliseconds a step took, when there were steps. */
  each: number;
}

interface Rust {
  Landing: typeof Landing;
  memory: WebAssembly.Memory;
}

export class Job {
  private job: Landing | undefined;
  private names = new Map<string, number>();
  private now = new Float32Array(0);

  constructor(private readonly rust: Rust) {}

  private step(dt: number) {
    const at = this.job!.step(dt);
    this.now = new Float32Array(this.rust.memory.buffer, at, this.names.size).slice();
  }

  private read(name: string) {
    return this.now[this.names.get(name)!]!;
  }

  private report(each = 0): Report {
    const job = this.job!;
    return { now: this.now.slice(), logs: new Float32Array(this.rust.memory.buffer, job.logs(), job.count() * 8).slice(), each };
  }

  /** Does what is asked, a few steps at a time; the answer is the generator's return value. */
  *work(order: Order): Generator<void, Report> {
    if (order.kind === "begin") {
      const w = order.want;
      this.job?.free();
      const job = (this.job = new this.rust.Landing(w.length, w.butt, w.top, w.tons, 0, w.out, order.seed));
      const names = job.names();
      this.names = new Map(names.split(",").map((n, i) => [n, i]));
      this.step(DT);
      if (order.settle) {
        // The logs drop into place a hundredth of a second at a time. A step is only so many ticks of the physics, so this
        // is the same pile as a quarter second at once.
        for (let i = 0; i < 20 && this.read("job") === 0; i++) {
          for (let k = 0; k < 25; k++) {
            job.step(0.01);
            yield;
          }
          this.step(0);
        }
      }
      return { ...this.report(), names, stakes: job.stakes(), sizes: job.sizes() };
    }
    if (order.kind === "step") {
      const from = performance.now();
      this.step(order.steps * DT);
      return this.report((performance.now() - from) / order.steps);
    }
    for (let i = 0; i < 90 * 4 && this.read("job") !== 9; i++) {
      this.step(0.25);
      yield;
    }
    return this.report();
  }

  /** Does what is asked all at once. */
  answer(order: Order): Report {
    const steps = this.work(order);
    for (;;) {
      const r = steps.next();
      if (r.done) return r.value;
    }
  }
}
