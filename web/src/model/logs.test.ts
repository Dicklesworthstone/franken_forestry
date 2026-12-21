import { expect, test } from "bun:test";
import { chain, digest, EDITED, REGISTERED } from "./chain";
import { greedy, plans, RULES } from "./logs";

test("the chain file verifies, and an edited price breaks the next link", () => {
  const clean = chain(REGISTERED, false);
  expect(clean).toHaveLength(6);
  expect(clean.every((l) => l.ok)).toBe(true);
  // The first two digests as the file itself records them.
  expect(clean[0]!.digest).toBe("c4c7249b11ae1b3c6354c725fa409e020545628c48a856f3502d7704bd5cbf1b");
  expect(clean[1]!.digest).toBe("977475087ca4f38f2ea9b6b2b5cac2fdc18204a7a252e2c71ab1ab1ea4f55210");
  const edited = chain(31, false);
  expect(edited.map((l) => l.ok)).toEqual([true, true, false, true, true, true]);
  expect(edited[EDITED]!.digest).not.toBe(clean[EDITED]!.digest);
  // Rewriting every later link moves the break to the receipt, which somebody else holds.
  expect(chain(31, true).map((l) => l.ok)).toEqual([true, true, true, true, true, false]);
  expect(digest("")).toHaveLength(64);
});

test("cutting for the whole stem beats taking the dearest log first", () => {
  expect(plans.map((p) => p.total)).toEqual([29, 26, 23]);
  expect(greedy().total).toBe(23);
});

test("a 12-inch log scales three ways", () => {
  expect(Math.round(RULES.Doyle(12))).toBe(64);
  expect(Math.round(RULES.Scribner(12))).toBe(86);
  expect(Math.round(RULES.International(12))).toBe(97);
});
