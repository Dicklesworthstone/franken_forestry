import { expect, test } from "bun:test";
import { finish } from "../figures/lib";
import { grow, myrtle, oak, sweetgum } from "./gum";

test("two broadleaves grown a round at a time, turn about, come out as each one grown at once", () => {
  // The tree stand lets the page draw between rounds, and two figures can be growing their trees at the same time.
  const [a, b] = [grow(oak, 43), grow(sweetgum(true), 42)];
  let [ra, rb] = [a.next(), b.next()];
  let turns = 1;
  while (!ra.done || !rb.done) {
    if (!ra.done) ra = a.next();
    if (!rb.done) rb = b.next();
    turns++;
  }
  expect(turns).toBeGreaterThan(10);
  expect(JSON.stringify(ra.value)).toBe(JSON.stringify(finish(grow(oak, 43))));
  expect(JSON.stringify(rb.value)).toBe(JSON.stringify(finish(grow(sweetgum(true), 42))));
  // Another seed grows another tree, so the comparison above can fail.
  expect(JSON.stringify(finish(grow(myrtle, 51)))).not.toBe(JSON.stringify(finish(grow(myrtle, 52))));
});
