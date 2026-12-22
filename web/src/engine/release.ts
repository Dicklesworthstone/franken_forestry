/** Build only. Check the shipped module, client download and both copies of the field inputs together. */
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import release from "../../wasm/release.json";

const web = resolve(import.meta.dir, "../..");
export function checkHash(name: string, bytes: Uint8Array, expected: string) {
  const actual = createHash("sha256").update(bytes).digest("hex");
  if (actual !== expected) throw Error(`${name} differs from wasm/release.json (SHA-256 ${actual}, expected ${expected})`);
}

export function checkModule(module: WebAssembly.Module) {
  if (WebAssembly.Module.imports(module).length) throw Error("The browser engine must import nothing");
  const exports = new Map(WebAssembly.Module.exports(module).map(({ name, kind }) => [name, kind]));
  if (exports.get("memory") !== "memory") throw Error("The browser engine needs exported memory");
  const calls = [
    "attempt", "cut", "err_len", "err_ptr", "grow", "in", "land", "model",
    "out_f64_len", "out_f64_ptr", "out_i32_len", "out_i32_ptr", "out_u8_len", "out_u8_ptr",
    "plans_open", "plans_race", "plans_year", "roads_open", "route", "watch_open", "watch_see",
  ];
  for (const call of calls) {
    if (exports.get("fw_" + call) !== "function") throw Error(`Missing browser engine function fw_${call}`);
  }
}

export function loadRelease() {
  const engine = "wasm/engine.wasm";
  const bytes = new Uint8Array(readFileSync(join(web, engine)));
  checkHash(engine, bytes, release.sha256[engine]);
  for (const [name, expected] of Object.entries(release.sha256)) {
    if (name !== engine) checkHash(name, readFileSync(join(web, name)), expected);
  }
  checkHash("wasm/SOURCE.md", readFileSync(join(web, "wasm/SOURCE.md")), release.sourceSha256["README.md"]);
  const module = new WebAssembly.Module(bytes);
  checkModule(module);
  return { bytes, module };
}
