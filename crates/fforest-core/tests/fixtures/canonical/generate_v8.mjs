// Regenerate the independent ECMAScript number oracle with Node.js/V8:
// node crates/fforest-core/tests/fixtures/canonical/generate_v8.mjs
import { writeFileSync } from "node:fs";

let state = 0x50385f5645385f31n;
const mask = (1n << 64n) - 1n;
function next() {
  state = (state + 0x9e3779b97f4a7c15n) & mask;
  let z = state;
  z = ((z ^ (z >> 30n)) * 0xbf58476d1ce4e5b9n) & mask;
  z = ((z ^ (z >> 27n)) * 0x94d049bb133111ebn) & mask;
  return z ^ (z >> 31n);
}

const view = new DataView(new ArrayBuffer(8));
const rows = [
  "# V8 JSON.stringify oracle; SplitMix64 seed 0x50385f5645385f31; nonfinite draws skipped.",
  "# IEEE754 bits (hex), tab, canonical ES2015 decimal; generated 2026-11-30.",
];
while (rows.length < 4098) {
  const bits = next();
  view.setBigUint64(0, bits);
  const value = view.getFloat64(0);
  if (Number.isFinite(value)) {
    rows.push(bits.toString(16).padStart(16, "0") + "\t" + JSON.stringify(value));
  }
}
writeFileSync(new URL("f64_v8.tsv", import.meta.url), rows.join("\n") + "\n");

