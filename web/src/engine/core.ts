/**
 * FrankenForestry's own Rust, in the browser: the bridge (see src/wasm.ts) compiled to wasm32 with no wasm-bindgen and no imports.
 * This file is the calling convention and nothing else; what each call means is in jobs.ts. It runs the same in a
 * worker, in the page, in the build and in the tests.
 */
import growth from "../../wasm/data/growth.json";

export interface Out {
  f64: Float64Array;
  i32: Int32Array;
  u8: Uint8Array;
}
/** One call: the export's name, the numbers it reads, and its argument if it takes one. */
export interface Call {
  fn: string;
  input?: ArrayLike<number>;
  arg?: number;
}
/** What a kernel said when it would not answer. */
export class Refused extends Error {
  override name = "Refused";
}

interface Exports extends Record<string, unknown> {
  memory: WebAssembly.Memory;
}
type Fn = (arg?: number) => number;
const decoder = new TextDecoder();

export class Engine {
  readonly #e: Exports;
  constructor(instance: WebAssembly.Instance) {
    this.#e = instance.exports as Exports;
    const { bark, growth: g, hazard, height } = growth.fit;
    this.call({ fn: "fw_model", input: [bark, ...g, ...hazard, ...height] });
  }
  static async open(module: WebAssembly.Module) {
    return new Engine(await WebAssembly.instantiate(module, {}));
  }
  #n(name: string, arg?: number) {
    return (this.#e[name] as Fn)(arg) >>> 0;
  }
  call({ fn, input, arg }: Call): Out {
    if (input) {
      const at = this.#n("fw_in", input.length);
      new Float64Array(this.#e.memory.buffer, at, input.length).set(input);
    }
    const status = (this.#e[fn] as Fn)(arg);
    const { buffer } = this.#e.memory;
    if (status < 0) throw new Refused(decoder.decode(new Uint8Array(buffer, this.#n("fw_err_ptr"), this.#n("fw_err_len")).slice()));
    return {
      f64: new Float64Array(buffer, this.#n("fw_out_f64_ptr"), this.#n("fw_out_f64_len")).slice(),
      i32: new Int32Array(buffer, this.#n("fw_out_i32_ptr"), this.#n("fw_out_i32_len")).slice(),
      u8: new Uint8Array(buffer, this.#n("fw_out_u8_ptr"), this.#n("fw_out_u8_len")).slice(),
    };
  }
}
