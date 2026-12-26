import { expect, test } from "bun:test";
import type { BufferGeometry } from "three";
import { growPine, pine } from "./pine";

const bytes = (g: BufferGeometry) =>
  [...Object.keys(g.attributes).sort().map((name) => g.getAttribute(name)!.array), g.index!.array].map((a) => new Uint8Array(a.buffer, a.byteOffset, a.byteLength));
const same = (a: BufferGeometry, b: BufferGeometry) => {
  const [x, y] = [bytes(a), bytes(b)];
  return x.length === y.length && x.every((part, i) => Buffer.from(part).equals(Buffer.from(y[i]!)));
};

test("two fine pines grown a ring at a time, turn about, come out as each one grown at once", () => {
  // The tree stand lets the page draw between rings, and two figures can be growing their trees at the same time.
  const [a, b] = [growPine(11, 2), growPine(12, 2)];
  let [ra, rb] = [a.next(), b.next()];
  let turns = 1;
  while (!ra.done || !rb.done) {
    if (!ra.done) ra = a.next();
    if (!rb.done) rb = b.next();
    turns++;
  }
  expect(turns).toBeGreaterThan(10);
  for (const [got, seed] of [[ra.value, 11], [rb.value, 12]] as const) {
    const want = pine(seed, 2);
    expect(got.branches).toBe(want.branches);
    expect(got.shoots).toBe(want.shoots);
    expect(same(got.wood, want.wood)).toBe(true);
    expect(same(got.leaf, want.leaf)).toBe(true);
  }
  // Different seeds make different trees, so the comparison above can fail.
  expect(same(pine(11, 2).leaf, pine(12, 2).leaf)).toBe(false);
});
